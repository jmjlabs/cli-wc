use std::io::Write;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::NamedTempFile;

fn make_temp_file(content: &str) -> NamedTempFile {
    let mut file = NamedTempFile::new().expect("create temp file");
    file.write_all(content.as_bytes()).expect("write temp file");
    file
}

#[test]
fn default_outputs_lines_words_bytes() {
    let file = make_temp_file("alpha beta\ngamma\n");
    let path = file.path().to_str().unwrap();

    Command::cargo_bin("cli-wc")
        .unwrap()
        .arg(path)
        .assert()
        .success()
        .stdout(format!("2 3 17 {path}\n"));
}

#[test]
fn supports_individual_and_clustered_posix_flags() {
    let file = make_temp_file("hello 🦀 world\n");
    let path = file.path().to_str().unwrap();

    // Byte count (-c): 4 bytes for 🦀 + 13 ASCII bytes = 17
    Command::cargo_bin("cli-wc")
        .unwrap()
        .args(["-c", path])
        .assert()
        .success()
        .stdout(format!("17 {path}\n"));

    // Character count (-m): 14 Unicode scalar values
    Command::cargo_bin("cli-wc")
        .unwrap()
        .args(["-m", path])
        .assert()
        .success()
        .stdout(format!("14 {path}\n"));

    // Clustered flags (-lw)
    Command::cargo_bin("cli-wc")
        .unwrap()
        .args(["-lw", path])
        .assert()
        .success()
        .stdout(format!("1 3 {path}\n"));
}

#[test]
fn reads_from_stdin_without_filename() {
    Command::cargo_bin("cli-wc")
        .unwrap()
        .arg("-l")
        .write_stdin("one\ntwo\nthree\n")
        .assert()
        .success()
        .stdout("3\n");
}

#[test]
fn prints_aligned_totals_for_multiple_files() {
    let f1 = make_temp_file("a b\n");
    let f2 = make_temp_file("c d e\nf\n");
    let p1 = f1.path().to_str().unwrap();
    let p2 = f2.path().to_str().unwrap();

    Command::cargo_bin("cli-wc")
        .unwrap()
        .args(["-l", p1, p2])
        .assert()
        .success()
        .stdout(predicate::str::contains("total"));
}

#[test]
fn exits_non_zero_on_missing_file() {
    Command::cargo_bin("cli-wc")
        .unwrap()
        .arg("nonexistent_file_xyz.txt")
        .assert()
        .failure()
        .stderr(predicate::str::contains("cli-wc: nonexistent_file_xyz.txt"));
}
