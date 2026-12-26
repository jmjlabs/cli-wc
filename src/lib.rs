use std::io::{self, Read};

#[cfg(feature = "wasm")]
pub mod wasm;

const DEFAULT_BUF_SIZE: usize = 64 * 1024;

/// Aggregated stream counts produced by a single pass over input.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub lines: u64,
    pub words: u64,
    pub bytes: u64,
    pub chars: u64,
}

impl Counts {
    pub fn add_assign(&mut self, other: Counts) {
        self.lines += other.lines;
        self.words += other.words;
        self.bytes += other.bytes;
        self.chars += other.chars;
    }
}

/// Which metrics to display in output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayOptions {
    pub lines: bool,
    pub words: bool,
    pub chars: bool,
    pub bytes: bool,
}

impl DisplayOptions {
    /// Returns POSIX default (`-l -w -c`) when no explicit flag is selected.
    pub fn resolve(lines: bool, words: bool, chars: bool, bytes: bool) -> Self {
        if !lines && !words && !chars && !bytes {
            Self {
                lines: true,
                words: true,
                chars: false,
                bytes: true,
            }
        } else {
            Self {
                lines,
                words,
                chars,
                bytes,
            }
        }
    }

    pub fn format_values(&self, counts: Counts, min_width: usize) -> String {
        let mut cols = Vec::with_capacity(4);
        if self.lines {
            cols.push(counts.lines);
        }
        if self.words {
            cols.push(counts.words);
        }
        if self.chars {
            cols.push(counts.chars);
        }
        if self.bytes {
            cols.push(counts.bytes);
        }

        cols.into_iter()
            .map(|n| {
                if min_width > 0 {
                    format!("{n:>min_width$}")
                } else {
                    n.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Counts lines, words, bytes, and UTF-8 characters in O(1) memory using a 64 KiB buffer.
pub fn count_reader<R: Read>(reader: R) -> io::Result<Counts> {
    count_reader_with_buf_size(reader, DEFAULT_BUF_SIZE)
}

/// Internal streaming counter with configurable buffer size (used to test UTF-8 chunk boundaries).
pub fn count_reader_with_buf_size<R: Read>(mut reader: R, buf_size: usize) -> io::Result<Counts> {
    let cap = buf_size.max(8);
    let mut buf = vec![0u8; cap];
    let mut carry = [0u8; 4];
    let mut carry_len = 0usize;

    let mut counts = Counts::default();
    let mut in_word = false;

    loop {
        if carry_len > 0 {
            buf[..carry_len].copy_from_slice(&carry[..carry_len]);
        }

        let n = reader.read(&mut buf[carry_len..])?;
        if n == 0 {
            if carry_len > 0 {
                // Truncated UTF-8 bytes at EOF: count each raw byte as a character.
                counts.chars += carry_len as u64;
                if !in_word {
                    counts.words += 1;
                }
            }
            break;
        }

        counts.bytes += n as u64;
        // 0x0A ('\n') never appears as a UTF-8 continuation byte, so raw byte scanning is exact.
        counts.lines += buf[carry_len..carry_len + n]
            .iter()
            .filter(|&&b| b == b'\n')
            .count() as u64;

        let mut slice = &buf[..carry_len + n];
        carry_len = 0;

        while !slice.is_empty() {
            match std::str::from_utf8(slice) {
                Ok(valid) => {
                    process_valid_str(valid, &mut counts, &mut in_word);
                    break;
                }
                Err(err) => {
                    let valid_up_to = err.valid_up_to();
                    if valid_up_to > 0 {
                        let valid = std::str::from_utf8(&slice[..valid_up_to])
                            .expect("prefix up to valid_up_to is guaranteed valid UTF-8");
                        process_valid_str(valid, &mut counts, &mut in_word);
                    }

                    match err.error_len() {
                        Some(invalid_len) => {
                            // Invalid UTF-8 sequence mid-stream: count raw bytes without aborting.
                            counts.chars += invalid_len as u64;
                            if !in_word {
                                counts.words += 1;
                                in_word = true;
                            }
                            slice = &slice[valid_up_to + invalid_len..];
                        }
                        None => {
                            // Incomplete multibyte sequence split across read buffer boundary.
                            let rem = &slice[valid_up_to..];
                            carry[..rem.len()].copy_from_slice(rem);
                            carry_len = rem.len();
                            break;
                        }
                    }
                }
            }
        }
    }

    Ok(counts)
}

#[inline]
fn process_valid_str(text: &str, counts: &mut Counts, in_word: &mut bool) {
    for ch in text.chars() {
        counts.chars += 1;
        if ch.is_whitespace() {
            *in_word = false;
        } else if !*in_word {
            counts.words += 1;
            *in_word = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn counts_empty_input() {
        let counts = count_reader(Cursor::new(b"")).unwrap();
        assert_eq!(counts, Counts::default());
    }

    #[test]
    fn counts_ascii_text() {
        let input = b"hello world\nsecond   line\twith tabs\n";
        let counts = count_reader(Cursor::new(input)).unwrap();
        assert_eq!(counts.lines, 2);
        assert_eq!(counts.words, 6);
        assert_eq!(counts.bytes, input.len() as u64);
        assert_eq!(counts.chars, input.len() as u64);
    }

    #[test]
    fn counts_multibyte_utf8_across_tiny_buffer_boundaries() {
        // '🦀' is 4 bytes, 'é' is 2 bytes, '日本語' is 9 bytes.
        let input = "🦀 rust café 日本語\n";
        let expected = Counts {
            lines: 1,
            words: 4,
            bytes: input.len() as u64,
            chars: input.chars().count() as u64,
        };

        // Force splits across multibyte UTF-8 characters using a tiny 8-byte buffer.
        let actual = count_reader_with_buf_size(Cursor::new(input.as_bytes()), 8).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn handles_non_utf8_binary_streams_gracefully() {
        let binary: &[u8] = &[0xFF, 0xFE, b' ', b'a', b'b', b'\n'];
        let counts = count_reader(Cursor::new(binary)).unwrap();
        assert_eq!(counts.bytes, 6);
        assert_eq!(counts.lines, 1);
        assert_eq!(counts.words, 2);
        assert_eq!(counts.chars, 6);
    }
}
