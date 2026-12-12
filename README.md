# Duke University Rust Specialization

Monorepo tracking coursework, labs, and projects for the Rust Programming Specialization from Duke University, organized as a single Cargo Workspace with unified CI.

## Course Progress

| Week | Project / Lab | Topics Covered | Status |
| :--- | :--- | :--- | :--- |
| Week 1 | [rust-setup](week1/rust-setup) | Rust toolchain, Cargo, GitHub Codespaces setup | Completed |
| Week 2 | [rust-file-reader](week2/rust-file-reader) | CLI arguments, `BufReader`, `match` error handling, integration tests | Completed |
| Week 3 | [file-size-formatter](week3/file-size-formatter) | Structs, enums, `impl` blocks, `Debug` trait, string parsing, error handling | Completed |
| Week 4 | *Upcoming* | Applied Rust projects | Planned |

## Workspace Commands

Run checks and tests across all crates from the repository root:

```bash
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

Run an individual crate by package name:

```bash
cargo run -p rust-file-reader -- LICENSE
```

## Adding Future Labs

1. Generate a new crate under the appropriate week folder:
   ```bash
   mkdir -p week3
   cargo new week3/<project-name>
   ```
2. Add `"week3/<project-name>"` to the `members` list in the root `Cargo.toml`.

## License

Licensed under the MIT License. See [LICENSE](LICENSE) for details.
