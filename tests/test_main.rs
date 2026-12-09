use std::fs;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_rust-file-reader");

#[test]
fn reads_existing_file() {
    let test_file = std::env::temp_dir().join("rust_file_reader_test.txt");
    fs::write(&test_file, "line 1\nline 2\n").expect("failed to create temp file");

    let output = Command::new(BIN)
        .arg(&test_file)
        .output()
        .expect("failed to execute binary");

    let _ = fs::remove_file(&test_file);

    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "line 1\nline 2\n");
}

#[test]
fn fails_on_missing_file() {
    let output = Command::new(BIN)
        .arg("non_existent_file.txt")
        .output()
        .expect("failed to execute binary");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("File not found"));
}

#[test]
fn fails_when_no_argument_provided() {
    let output = Command::new(BIN)
        .output()
        .expect("failed to execute binary");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Usage:"));
}
