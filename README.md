# rust-file-reader

A lightweight, zero-dependency command-line file reader written in Rust. It accepts a file path as a CLI argument, streams file contents line by line using `BufReader`, and handles I/O and argument errors explicitly with `match`.

## Architecture & Control Flow

```mermaid
flowchart TD
    A[CLI Input: env::args] --> B{args.get 1}
    B -- None --> C[eprintln Usage & exit 1]
    B -- Some path --> D[File::open path]
    D -- Ok file --> E[BufReader::new file]
    D -- Err error --> F{error.kind}
    F -- NotFound --> G[eprintln File not found & exit 1]
    F -- PermissionDenied --> H[eprintln Permission denied & exit 1]
    F -- Other --> I[eprintln Error opening & exit 1]
    E --> J[Iterate reader.lines]
    J -- Ok line --> K[println line]
    J -- Err error --> L[eprintln Error reading line & exit 1]
```

## Features

- **Standard library only:** Built strictly with `std::env`, `std::fs`, `std::io`, and `std::process` (no external crate dependencies).
- **Buffered line-by-line streaming:** Uses `std::io::BufReader` to read files efficiently line by line.
- **Explicit `match`-based error handling:** Gracefully handles missing CLI arguments, `ErrorKind::NotFound`, `ErrorKind::PermissionDenied`, and general I/O failures via `stderr` with non-zero exit codes rather than panicking.
- **Integration test suite & CI:** Verified with automated integration tests and a GitHub Actions pipeline running `rustfmt`, `clippy`, `build`, and `test`.

## Project Structure

```text
rust-file-reader/
├── .github/workflows/main.yml   # GitHub Actions CI pipeline
├── src/main.rs                  # CLI argument parsing and file reader implementation
├── tests/test_main.rs           # Integration tests for valid and error scenarios
├── Cargo.toml                   # Package manifest
└── LICENSE                      # MIT License
```

## Usage

Run the application through Cargo, separating Cargo options from the file path argument with `--`:

```bash
cargo run -- <file_path>
```

### Examples

```bash
# Read an existing file
cargo run -- LICENSE

# Missing argument -> prints usage message and exits with status 1
cargo run

# Missing file -> handles ErrorKind::NotFound cleanly
cargo run -- non_existent_file.txt
```

## Testing & Quality Checks

Run the integration test suite (covering valid file reads, missing files, and missing arguments):

```bash
cargo test
```

Verify formatting and linting locally (matching `.github/workflows/main.yml`):

```bash
cargo fmt --check
cargo clippy -- -D warnings
```

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
Copyright (c) 2026 Hamed Payandagit status