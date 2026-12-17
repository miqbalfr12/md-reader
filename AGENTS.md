# AGENTS.md — Repository Governance & Semantic Versioning Rules

This repository (**MD Reader**, `miqbalfr12/md-reader`) uses strict **Semantic Versioning (SemVer 2.0.0)**. Both human maintainers and automated coding agents MUST follow these rules on every change and release.

---

## 1. Semantic Versioning Policy (`MAJOR.MINOR.PATCH[-prerelease]`)

All releases use `MAJOR.MINOR.PATCH` (optionally `-alpha.N`, `-beta.N`, or `-rc.N`). Git tags MUST use a lowercase `v` prefix matching the manifest version (`vX.Y.Z` or `vX.Y.Z-beta.1`).

- **`MAJOR` (`X.0.0`)** — Breaking changes:
  - Breaking CLI flags or exit codes (e.g. `--export-pdf` invocation changes).
  - Breaking `state.json` schema changes that drop or invalidate existing user preferences without migration.
  - Breaking Windows shell/URI/IPC behavior or dropping supported OS versions.
- **`MINOR` (`0.X.0`)** — Backward-compatible features:
  - New Markdown syntax or rendering capabilities, new UI modals/controls, keyboard shortcuts, PDF export options, or update checker enhancements.
  - New optional IPC commands or non-breaking settings fields (always use `#[serde(default)]`).
- **`PATCH` (`0.0.X`)** — Backward-compatible fixes:
  - Bug fixes, rendering/CSS/print-layout fixes, security hardening, dependency/packaging/CI fixes, and performance improvements.
- **Prereleases (`X.Y.Z-beta.1`)**:
  - Must follow SemVer 2.0.0 identifier rules (dot-separated ASCII alphanumerics/hyphens; numeric identifiers MUST NOT have leading zeros).
  - Note: GitHub Releases for prerelease tags are automatically marked as `prerelease: true`.

While in `0.x.y`, treat `MINOR` vs `PATCH` with the same discipline: do not bundle breaking changes silently, and do not ship new user-facing features under a `PATCH` bump.

---

## 2. Version Synchronization Checklist (Single Source of Truth)

CI and Release workflows build with `--locked`. Never edit only `Cargo.toml`—ALL version-bearing files MUST stay synchronized:

1. `Cargo.toml` — `[package] version = "X.Y.Z[-pre]"`
2. `Cargo.lock` — `[[package]] name = "md-reader"` `version = "X.Y.Z[-pre]"`
3. `shell-ext/Cargo.toml` — `[package] version = "X.Y.Z[-pre]"`
4. `shell-ext/Cargo.lock` — `[[package]] name = "md_shell_ext"` `version = "X.Y.Z[-pre]"`
5. `installer/md-reader.iss` — `#define AppVersion "X.Y.Z[-pre]"`
6. `shell-ext/package/AppxManifest.xml` — `<Identity ... Version="X.Y.Z.0" ... />`
   *(Windows MSIX requires a 4-part numeric `Major.Minor.Patch.0` version without prerelease suffixes.)*
7. `assets/ui/index.html` — `#appVersionLabel` fallback text (`vX.Y.Z[-pre]`)
8. `CHANGELOG.md` — `## [X.Y.Z[-pre]] - YYYY-MM-DD` section and bottom reference links

### Automated Bump & Verification Script

Always use `scripts/bump-version.ps1` instead of hand-editing version numbers:

```powershell
# Bump all manifests and lockfiles to 0.2.0
powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -Version 0.2.0

# Verify all files match Cargo.toml (run by CI and Release workflows)
powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -VerifyOnly
```

---

## 3. `CHANGELOG.md` Rules

- Follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) using headings: `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`.
- Record user-facing changes under `## [Unreleased]` as work progresses.
- Before tagging `vX.Y.Z`, move entries from `## [Unreleased]` into `## [X.Y.Z] - YYYY-MM-DD` and update the comparison links at the bottom of `CHANGELOG.md`.
- `.github/workflows/release.yml` extracts the matching `## [X.Y.Z]` section from `CHANGELOG.md` as the GitHub Release body (falling back to GitHub auto-generated release notes if absent).

---

## 4. Mandatory Pre-Commit & Pre-Tag Verification

Run these checks from a Visual Studio Developer shell (or environment with MSVC `link.exe` on `PATH`):

```powershell
# Formatting & linting (root crate + shell-ext)
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
pushd shell-ext; cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings; popd

# Unit tests (root crate + shell-ext)
cargo test --locked
pushd shell-ext; cargo test --locked; popd

# Version sync check
powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -VerifyOnly

# Release build & portable packaging check
cargo build --release --locked
pushd shell-ext; cargo build --release --locked; popd
powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1
```

---

## 5. GitHub Release & Branding Constraints

- **Tag-to-Manifest Validation**: `.github/workflows/release.yml` fails immediately if tag `vX.Y.Z` does not match `Cargo.toml` and all synchronized manifests.
- **Unified App Identity**: Keep all user-visible strings, registry keys, shell extension titles, and MSIX metadata branded as **MD Reader** / `MDReader` (never `MD Viewer` / `MDViewer`).
- **Taskbar Grouping**: Keep the explicit Windows `AppUserModelID` (`miqbalfr12.MDReader`) in `src/main.rs` and `installer/md-reader.iss` and `AppListEntry="none"` in `shell-ext/package/AppxManifest.xml`.
- **Repository Hygiene**: Never commit secrets, personal filesystem paths, `/target/`, `/shell-ext/target/`, `/dist/`, or temporary PDF outputs.
