use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use clap::Parser;
use cli_wc::{Counts, DisplayOptions, count_reader};

#[derive(Parser, Debug)]
#[command(
    name = "cli-wc",
    version,
    about = "Count lines, words, bytes, and characters from files or standard input"
)]
struct Cli {
    /// Print the byte counts
    #[arg(short = 'c', long = "bytes")]
    bytes: bool,

    /// Print the newline counts
    #[arg(short = 'l', long = "lines")]
    lines: bool,

    /// Print the word counts
    #[arg(short = 'w', long = "words")]
    words: bool,

    /// Print the character counts
    #[arg(short = 'm', long = "chars")]
    chars: bool,

    /// Input files (reads from stdin when omitted or '-')
    files: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let opts = DisplayOptions::resolve(cli.lines, cli.words, cli.chars, cli.bytes);

    if cli.files.is_empty() {
        let stdin = io::stdin();
        return match count_reader(stdin.lock()) {
            Ok(counts) => {
                println!("{}", opts.format_values(counts, 0));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("cli-wc: stdin: {err}");
                ExitCode::FAILURE
            }
        };
    }

    let mut total = Counts::default();
    let mut results: Vec<(Counts, String)> = Vec::with_capacity(cli.files.len());
    let mut had_error = false;

    for path in &cli.files {
        let count_res = if path == "-" {
            let stdin = io::stdin();
            count_reader(stdin.lock())
        } else {
            File::open(path).and_then(|f| count_reader(BufReader::new(f)))
        };

        match count_res {
            Ok(counts) => {
                total.add_assign(counts);
                results.push((counts, path.clone()));
            }
            Err(err) => {
                eprintln!("cli-wc: {path}: {err}");
                had_error = true;
            }
        }
    }

    let min_width = if cli.files.len() > 1 {
        total.bytes.max(total.chars).to_string().len().max(1)
    } else {
        0
    };

    for (counts, label) in &results {
        println!("{} {label}", opts.format_values(*counts, min_width));
    }

    if cli.files.len() > 1 {
        println!("{} total", opts.format_values(total, min_width));
    }

    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
