#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::Command;

fn binary_path() -> PathBuf {
    let exe = env!("CARGO_BIN_EXE_tenge-converter");
    PathBuf::from(exe)
}

#[test]
fn converts_fixture_rate_for_requested_kzt_amount() {
    let output = Command::new(binary_path())
        .arg("--html-file")
        .arg("tests/fixtures/product_page_sample.html")
        .arg("1000")
        .output()
        .expect("command should run");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Detected rate: 1 KZT = 0.187000 RUB"));
    assert!(stdout.contains("RUB to pay via SBP: 187.00"));
}

#[test]
fn fails_for_missing_amount() {
    let output = Command::new(binary_path())
        .arg("--html-file")
        .arg("tests/fixtures/product_page_sample.html")
        .output()
        .expect("command should run");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing required KZT amount argument"));
}
