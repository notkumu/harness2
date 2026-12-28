# Harness Studio architecture

The Windows x64 client uses Rust and CPUI. The portable build consists of
one executable. It runs without a browser, WebView, WSL, Python or a separately
installed development toolchain.

## Data boundary

The current integration is read-only. The user opens a judged.json written
by harness2.core.judge.write. Studio accepts the legacy arm field as an alias
for mode. A missing or invalid grade is displayed separately from zero.
The desktop client never invokes the scripts or commands in an evaluation.
Opening a different file or closing the app discards the previous report.

The upstream Python engine remains independent. Execution, backend health
checks and editing harnesses are future work. No backend is reported as
connected by the offline client.

## Verification

- .github/workflows/desktop-ci.yml checks Rust formatting before fetching
  cached dependencies, runs Clippy and unit tests in the release profile,
  builds the executable and verifies a responsive window in a temporary
  directory with a system-only PATH. The upload contains just the EXE.
- .github/workflows/engine-ci.yml uses a temporary virtual environment,
  keys the uv cache on pyproject.toml and runs Ruff and pytest with two
  workers. The test log lists the ten slowest durations.

The jobs are independently triggered by changes to their own code or
workflow. Both support manual runs. A change to the judged.json contract
should include a desktop compatibility test and run both workflows.
