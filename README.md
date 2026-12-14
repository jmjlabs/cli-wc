# cli-wc

A POSIX-compatible Unix `wc` utility in Rust for counting lines (`-l`), words (`-w`), bytes (`-c`), and UTF-8 characters (`-m`) across files and piped standard input in constant `O(1)` memory.

---

## Architecture

```text
  files / stdin --> [ 64 KiB Chunk Reader + 4-Byte Stack Carry Buffer ]
                                        |
                                        v
                     [ count_reader_with_buf_size() ]
                       1. Raw byte b'\n' newline scan + byte count
                       2. UTF-8 boundary carry ([u8; 4]) + char count
                       3. Cross-chunk in_word state machine
                                        |
                                        v
                     [ DisplayOptions::format_values() ] -> Aligned Totals -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Core streaming engine (`count_reader`), `Counts` accumulator, `DisplayOptions` formatter, and boundary unit tests. |
| `src/main.rs` | `clap` CLI definition, stdin vs. file dispatch, multi-file column alignment, total aggregation, and `ExitCode` handling. |
| `tests/cli.rs` | Black-box integration tests spawning the compiled binary via `assert_cmd` against temporary files and piped stdin. |

---

## Design Decisions & Trade-Offs

- **Single-Pass 64 KiB Streaming (`O(1)` Memory):**
  - **Decision:** Read input in fixed 64 KiB chunks via `std::io::Read` instead of `fs::read_to_string`.
  - **Why:** Handles multi-gigabyte log files and infinite pipes without spiking RAM or failing on non-UTF-8 binary data.
- **Stack-Allocated UTF-8 Carry Buffer (`[u8; 4]`):**
  - **Decision:** When a 2–4 byte UTF-8 character (e.g., `é` or `🦀`) is sliced across two consecutive `read()` calls, copy the trailing 1–3 bytes into a stack array `[u8; 4]` and prepend them to the next chunk.
  - **Why:** Zero heap reallocation, exact character counts (`-m`), and safe fallback for genuinely invalid binary bytes (`Utf8Error::error_len() == Some(n)`).
- **Raw Byte Newline Scanning:**
  - **Decision:** Count `b'\n'` (`0x0A`) directly on the raw byte slice before UTF-8 validation.
  - **Why:** By UTF-8 design, `0x0A` can never appear as a multibyte continuation byte (`0x80..=0xBF`), so raw scanning is both exact and significantly faster than decoding.
- **Cross-Chunk Word State Machine:**
  - **Decision:** Persist a single `in_word: bool` flag across chunk boundaries instead of calling `.split_whitespace()` per chunk.
  - **Why:** Prevents double-counting any word that happens to straddle a 64 KiB buffer boundary.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Single linear pass over `N` input bytes. |
| Space Complexity | `O(1)` | Fixed 64 KiB heap buffer + 4-byte stack carry array. |
| Release Binary | LTO + stripped | Configured in `Cargo.toml` (`lto = true`, `strip = true`) for minimal binary size and sub-5ms startup. |

---

## Edge Cases Handled

- **Multibyte UTF-8 split across read boundaries:** Verified deterministically using `count_reader_with_buf_size(..., 8)` with 2-, 3-, and 4-byte Unicode characters (`é`, `日本語`, `🦀`).
- **Non-UTF-8 / Binary streams:** Invalid byte sequences are counted without panicking or aborting the stream.
- **No trailing newline:** Matches POSIX `wc` behavior (counts `\n` occurrences rather than non-empty lines).
- **Clustered & default flags:** Supports `-lwc`, `-lw`, `-cm`, and defaults to `-l -w -c` when no flag is supplied.
- **Partial failures in multi-file runs:** If one file is missing or unreadable, `cli-wc` logs the error to stderr, continues counting remaining files, prints the total row, and exits with a non-zero status code.
- **Explicit `-` argument:** Treats `-` as stdin alongside regular file paths.

---

## Usage

```bash
# Build optimized release binary
cargo build --release

# Default output: lines, words, bytes
./target/release/cli-wc path/to/file.txt

# Individual or clustered POSIX flags
./target/release/cli-wc -c file.txt      # bytes
./target/release/cli-wc -l file.txt      # newlines
./target/release/cli-wc -w file.txt      # words
./target/release/cli-wc -m file.txt      # UTF-8 characters
./target/release/cli-wc -lw file.txt     # clustered flags

# Multiple files with aligned totals
./target/release/cli-wc file1.txt file2.txt

# Pipe from standard input
cat file.txt | ./target/release/cli-wc -l
```

---

## Testing & Verification Strategy

- **Unit Tests (`src/lib.rs`):** Empty input, ASCII whitespace/tabs, forced 8-byte buffer splits across multibyte UTF-8 characters, and raw binary byte streams.
- **CLI Integration Tests (`tests/cli.rs`):** Default output, individual/clustered flags, piped stdin, multi-file total alignment, and non-zero exit codes on missing files.
- **CI Pipeline (`.github/workflows/ci.yml`):** Enforces `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets` on every push and PR.

```bash
make test    # Run unit + CLI integration tests
make lint    # Check rustfmt and clippy (-D warnings)
make release # Build stripped LTO release binary
```

---

## Key Engineering Learnings

- **Bytes (`-c`) vs. Characters (`-m`) Are Fundamentally Different:** A 4-byte UTF-8 emoji counts as 4 bytes (`-c`) but 1 Unicode scalar value (`-m`). Rust's explicit `&[u8]` vs. `&str` types force this boundary to be handled accurately at compile time.
- **UTF-8 Self-Synchronization Simplifies Streaming:** Because ASCII bytes (`0x00..=0x7F`) never collide with multibyte continuation bytes, delimiter scanning (`\n`) can safely bypass decoding.
- **Design for Testability at the Seam:** Exposing `count_reader_with_buf_size` makes rare 64 KiB boundary bugs 100% reproducible in unit tests using an 8-byte buffer.
