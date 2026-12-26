use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{DisplayOptions, count_reader_with_buf_size};

fn format_flags(opts: DisplayOptions) -> String {
    let mut flags = String::new();
    if opts.lines {
        flags.push('l');
    }
    if opts.words {
        flags.push('w');
    }
    if opts.chars {
        flags.push('m');
    }
    if opts.bytes {
        flags.push('c');
    }
    flags
}

fn run_count(
    input: &[u8],
    lines: bool,
    words: bool,
    chars: bool,
    bytes: bool,
    buf_size: usize,
) -> String {
    let effective_buf = buf_size.max(8);
    let opts = DisplayOptions::resolve(lines, words, chars, bytes);
    let counts = count_reader_with_buf_size(Cursor::new(input), effective_buf).unwrap_or_default();
    let formatted = opts.format_values(counts, 0);
    let flags = format_flags(opts);
    let chunks = if input.is_empty() {
        0
    } else {
        input.len().div_ceil(effective_buf)
    };

    format!(
        "{{\"lines\":{},\"words\":{},\"chars\":{},\"bytes\":{},\"formatted\":\"{}\",\"flags\":\"{}\",\"buf_size\":{},\"chunks\":{}}}",
        counts.lines,
        counts.words,
        counts.chars,
        counts.bytes,
        formatted,
        flags,
        effective_buf,
        chunks,
    )
}

/// Counts lines, words, UTF-8 characters, and bytes for a UTF-8 string input.
#[wasm_bindgen]
pub fn count_text(
    input: &str,
    lines: bool,
    words: bool,
    chars: bool,
    bytes: bool,
    buf_size: usize,
) -> String {
    run_count(input.as_bytes(), lines, words, chars, bytes, buf_size)
}

/// Counts lines, words, characters, and bytes for arbitrary raw/binary byte slices.
#[wasm_bindgen]
pub fn count_bytes(
    input: &[u8],
    lines: bool,
    words: bool,
    chars: bool,
    bytes: bool,
    buf_size: usize,
) -> String {
    run_count(input, lines, words, chars, bytes, buf_size)
}
