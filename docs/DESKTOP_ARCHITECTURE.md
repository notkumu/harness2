# Harness Studio architecture

## Goals

Harness Studio is a native Rust desktop application. It must not require a
browser, WebView, WSL or a local Python development environment.

## Separation of concerns

- `apps/harness-studio`: Rust + CPUI desktop client.
- `harness2/`: upstream Python research engine; preserve its algorithms and
  public command-line behavior.
- `harness2-bridge` (planned): a narrow local process/API adapter that exposes
  engine capabilities to the desktop client.
- `.github/workflows/ci.yml`: authoritative cloud validation and Windows
  packaging.

## Runtime strategy

The desktop shell and engine are separate processes. The initial supported
engine target will be a separately provisioned Linux host reached over SSH or
a compatible remote execution adapter. Native Windows engine execution will
be investigated independently; it must not block desktop development.

No WSL dependency is introduced.

## Quality gates

Every push and pull request runs:

1. Python lint and tests for the existing engine.
2. Rust formatting and Clippy checks.
3. Rust unit tests.
4. Windows x64 release compilation.
5. Artifact upload for the compiled desktop executable.

The desktop client must not claim an engine is connected until a real health
check succeeds. Mock/demo state must be visibly identified as such.
