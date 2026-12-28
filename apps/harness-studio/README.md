# Harness Studio

Harness Studio is the native Windows desktop application for operating Harness².

## Technology

- Rust 1.89+
- CPUI 0.4.x for the native desktop UI
- GitHub Actions for formatting, linting, tests and Windows x64 release builds

## Local development

The repository is intentionally configured so contributors do not need a local
Rust toolchain. GitHub Actions performs the authoritative build and test run.
For optional local development, install Rust 1.89+ and run:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

## Current scope

The first milestone provides a minimal CPUI window and verifies the Windows
build pipeline. The next milestones add the engine process adapter, live run
state, logs, configuration and the Harness component editor.
