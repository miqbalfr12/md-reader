# Contributing to MD Reader

Thank you for helping improve **MD Reader**!

## Prerequisites

- **Windows 10 / 11 (x64)**
- **Rust toolchain** (`rustup`, stable `x86_64-pc-windows-msvc` target with `rustfmt` and `clippy`)
- **Visual Studio Build Tools 2022** (Desktop development with C++ and Windows 10/11 SDK)
- **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 10/11)

## Local Development Workflow

1. Fork the repository and create a branch from `main` (`fix/...`, `feat/...`, or `docs/...`).
2. Run formatting, Clippy, and unit tests in a **Visual Studio Developer PowerShell / x64 Native Tools** prompt:

   ```powershell
   cargo fmt --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --locked

   pushd shell-ext
   cargo fmt --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --locked
   popd
   ```

3. Build and test the application locally:

   ```powershell
   cargo run -- .\samples\stress-test.md
   ```

## Semantic Versioning & Changelog Rules

This project strictly follows **Semantic Versioning 2.0.0** as documented in [AGENTS.md](AGENTS.md):

- For regular feature/fix PRs, keep version numbers unchanged and add a short bullet under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
- For release PRs, always use `scripts/bump-version.ps1 -Version X.Y.Z` so `Cargo.toml`, lockfiles, `installer/md-reader.iss`, `shell-ext/package/AppxManifest.xml`, and `assets/ui/index.html` remain synchronized.
- Verify synchronization before submitting:

  ```powershell
  powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -VerifyOnly
  ```

## Pull Request Checklist

- Changes stay focused on the reported issue or agreed feature.
- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test --locked` pass for both root and `shell-ext`.
- Any new Rust behavior includes unit tests (`#[cfg(test)]`).
- No personal paths, credentials, or build outputs (`/target/`, `/dist/`, temporary PDFs) are committed.
