# Harness Studio for Windows x64

Download the harness-studio-windows-x64 artifact from a successful Desktop CI
run, extract the ZIP once and launch harness-studio.exe. No setup is needed.

## Inspect an evaluation

Choose **Open judged.json** and select the file written by harness2-judge.
You can also drop that file onto the executable in Explorer. Use **Runs** to
step through records and **Ungraded only** to inspect failures. **Overview**
counts graded records. **Harness** counts base and refined selections.
Reload reads the same file again and resets the filter.

Only the selected report (up to 32 MiB) is read. The viewer stores no history,
runs no scripts, and requires no Python, WSL or remote service. The separate
base_judged.json format and starting engine runs are not supported yet.

## Development

Desktop CI builds and checks the app on Windows. Optional local development
uses Rust 1.89+ and CPUI 0.4.x.

```powershell
cargo fmt --all -- --check
cargo clippy --release --all-targets --all-features -- -D warnings
cargo test --release --all-features
cargo build --release
```
