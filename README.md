<div align="center">

<img src="docs/media/logo.png" width="112" alt="MD Reader logo" />

<h1>MD Reader</h1>

<p><strong>A ~6 MB native Windows Markdown &amp; PDF reader, folder explorer, quick editor, and clean PDF exporter.<br />Built in pure Rust on Edge WebView2 — zero Electron, zero telemetry, 100% offline rendering.</strong></p>

[![Latest Release](https://img.shields.io/github/v/release/miqbalfr12/md-reader?style=flat-square&logo=github)](https://github.com/miqbalfr12/md-reader/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/miqbalfr12/md-reader/ci.yml?branch=main&style=flat-square&label=CI&logo=githubactions&logoColor=white)](https://github.com/miqbalfr12/md-reader/actions/workflows/ci.yml)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/miqbalfr12/md-reader/releases)
[![Rust](https://img.shields.io/badge/built%20with-Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/github/license/miqbalfr12/md-reader?style=flat-square)](LICENSE)

[**Download**](https://github.com/miqbalfr12/md-reader/releases/latest) &nbsp;&middot;&nbsp; [Features](#features) &nbsp;&middot;&nbsp; [Themes](#themes-and-reading-modes) &nbsp;&middot;&nbsp; [Install](#install) &nbsp;&middot;&nbsp; [PDF Export](#clean-pdf-export) &nbsp;&middot;&nbsp; [Shortcuts](#keyboard-shortcuts) &nbsp;&middot;&nbsp; [Build](#build-from-source)

<br />

<img src="docs/media/hero-reader.png" width="860" alt="MD Reader rendering GitHub Alerts, local images, KaTeX math, and Mermaid diagrams" />

</div>

---

Open `.md` and `.pdf` files instantly without waiting for a heavy Electron runtime to boot.
Read with live auto-reload alongside your code editor, browse nested folders offline, and export crisp white-paper PDFs with one shortcut.

## Features

| What you get | How |
| --- | --- |
| **Ultra-lightweight native shell** | Pure Rust (`tao` + `wry`) using Windows' built-in Edge WebView2 — single ~6 MB binary, no Node.js runtime, and automatic low-memory mode when unfocused. |
| **100% offline Markdown rendering** | GitHub Flavored Markdown (tables, task lists, footnotes, strikethrough, smart punctuation, GitHub Alert callouts), YAML frontmatter pills, Rust `syntect` syntax highlighting with Copy buttons, vendored **KaTeX** math, and lazy-loaded **Mermaid** diagrams. |
| **Built-in PDF reading** | Opens `.pdf` files natively inside Edge WebView2 with `#page=N` fragment navigation, live reload on external PDF changes, distinct Markdown (`M↓`) / PDF icons, and a persistent **Enable PDF reading** toggle in Settings (with **Enable & Open** / **Open Externally** fallback when disabled). |
| **Nested folder explorer** | Open or drag-and-drop any folder (`Ctrl+Shift+O`) to scan `.md` / `.markdown` / `.mdown` / `.mkd` (and `.pdf` when enabled) trees—automatically skipping `.git`, `node_modules`, `target`, and empty directories—with instant search filtering and live tree updates. |
| **Live auto-reload & Quick Edit** | Detects external atomic saves (VS Code, Antigravity, Neovim, etc.) while preserving scroll position. Switch **Read \| Split \| Edit** (`Ctrl+E`) with a non-destructive conflict banner if disk edits collide with unsaved local changes. |
| **Anti-clipping WYSIWYG PDF export** | `Ctrl+P` or headless CLI (`--export-pdf`) forces clean light paper by default, waits for local images, KaTeX fonts, and light-themed Mermaid SVGs, and prevents clipped tables or orphaned headings. |
| **Smart Windows integration** | Per-user installer & portable ZIP, in-app **Windows Integration** modal (plus portable first-run onboarding prompt) to set `.md` defaults, register `HKCU` Open-With & folder context menus, toggle the Windows 11 top-level Explorer menu (`IExplorerCommand` + Sparse MSIX), detect `UserChoice` overrides, repair paths automatically when a portable folder moves, and check GitHub Releases for updates with What's New release notes. |

---

## Themes and Reading Modes

Switch between **System**, **Light**, **Dark**, and **Sepia** themes, choose **Sans / Serif / Mono** typography, and adjust font size or reading width on the fly.

<div align="center">
  <img src="docs/media/themes-demo.gif" width="860" alt="Smooth transition between Light, Dark, and Sepia themes in MD Reader" />
  <br />
  <sub>Seamless Light, Dark, and Sepia reading themes with live typography controls.</sub>
</div>

<br />

<div align="center">
<table>
  <tr>
    <td align="center"><img src="docs/media/split-edit.png" width="420" alt="MD Reader Split Edit mode with live preview" /></td>
    <td align="center"><img src="docs/media/pdf-export.png" width="420" alt="MD Reader Export to PDF dialog" /></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Split Edit Mode (<code>Ctrl+E</code>)</b> — Live preview beside raw Markdown</sub></td>
    <td align="center"><sub><b>Clean PDF Export (<code>Ctrl+P</code>)</b> — Paper, margin, scale &amp; light-paper presets</sub></td>
  </tr>
</table>
</div>

<br />

<div align="center">
  <img src="docs/media/folder-explorer.png" width="860" alt="MD Reader nested Folder Explorer sidebar" />
  <br />
  <sub><b>Folder Explorer (<code>Ctrl+Shift+O</code>)</b> — Instant tree navigation &amp; live filename filtering across nested folders.</sub>
</div>

---

## Clean PDF Export

Export directly from the UI (`Ctrl+P`) or automate PDF generation from the command line:

```powershell
md-reader.exe --export-pdf .\samples\stress-test.md .\stress-test.pdf
```

- **Paper & Layout:** `A4`, `Letter`, `Legal` · `Portrait` / `Landscape` · `Normal` / `Narrow` / `Wide` / `Minimal` margins · `100%` / `90%` / `80%` / `Fit` scale.
- **Print Synchronization:** Waits until local images, KaTeX fonts, and light-mode Mermaid SVGs are fully laid out before invoking `ICoreWebView2_7::PrintToPdf`.
- **Clean Paper Override:** Outputs crisp white paper with `InspiredGitHub` syntax highlighting even when reading in Dark or Sepia mode (or toggle *Match current screen theme* if desired).

---

## Install

Download the latest Windows x64 build from the [**Releases**](https://github.com/miqbalfr12/md-reader/releases/latest) page:

1. **Setup Installer (`md-reader-v*-win64-setup.exe`) — Recommended**
   - Installs per-user into `%LocalAppData%\Programs\MD Reader` (no Windows SDK required).
   - Registers `.md` Open-With & folder context menu entries, optional Start Menu / Desktop shortcuts, and **Windows 11 top-level Explorer context menu** (*Open with MD Reader*, prompts once for admin certificate trust if selected).
   - Upgrading keeps your preferences and recent files in `%LocalAppData%\md-reader\state.json`.
2. **Portable ZIP (`md-reader-v*-win64-portable.zip`)**
   - Extract anywhere and run `md-reader.exe` directly, or run `scripts\install-local.ps1`.
   - On first launch, a **Windows Integration** prompt lets you configure Open-With, folder menus, default `.md` associations, or Windows 11 top-level context menu directly from the UI (also accessible anytime via **Settings → Windows Integration → Manage...**).
   - If you move the portable folder later, launching `md-reader.exe` automatically repairs `HKCU` registrations and companion Sparse MSIX registrations (when the certificate is already trusted).
3. **In-App Update Checker**
   - Checks GitHub Releases every 24 hours (toggleable in the Appearance menu) or on demand via **Check Updates**.
   - Displays a subtle toolbar badge and a **What's New** modal with rendered release notes, file sizes, and direct download links for both Setup EXE and Portable ZIP.

<details>
<summary><b>Verify release checksums (SHA256SUMS.txt)</b></summary>

<br />

Each GitHub Release includes `SHA256SUMS.txt`. Verify your downloaded file in PowerShell before running:

```powershell
Get-FileHash .\md-reader-v0.1.0-win64-setup.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

</details>

<details>
<summary><b>Windows SmartScreen notice</b></summary>

<br />

Because release binaries are not signed with a paid commercial Authenticode certificate, Windows may display *"Windows protected your PC"* on first launch. Click **More info → Run anyway** if you trust the release, or build directly from source below.

</details>

<details>
<summary><b>Windows 10 &amp; 11 Explorer context menu integration</b></summary>

<br />

- **In-App Settings (Recommended for GUI users):** Open the **Settings / Appearance** menu (sun icon in the top-right toolbar) → **Windows Integration → Manage...** to toggle `.md`/`.markdown`/`.mdown` defaults, `HKCU` Open-With & folder context menus, and the Windows 11 top-level Explorer menu, detect Windows `UserChoice` overrides (with a quick link to Windows Default Apps), or click **Unregister All** cleanly.
- **Standard Windows Open-With &amp; Folder Menu (CLI, no admin, Windows 10 &amp; 11):**
  ```powershell
  powershell -ExecutionPolicy Bypass -File scripts\register-open-with.ps1
  ```
- **Windows 11 Top-Level Context Menu (`IExplorerCommand` + Sparse MSIX):**
  - Included automatically in `setup.exe` (via the Windows 11 integration checkbox), or for Portable ZIP users (no Windows SDK required):
    ```powershell
    powershell -ExecutionPolicy Bypass -File scripts\install-win11-menu.ps1
    ```
  - When building from source without running `package-release.ps1` first (uses local Windows SDK tools):
    ```powershell
    powershell -ExecutionPolicy Bypass -File scripts\register-win11-menu.ps1
    ```

</details>

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` | Open Markdown file |
| `Ctrl+Shift+O` | Open Folder in sidebar |
| `Ctrl+W` | Close active document (return to Home) |
| `Ctrl+E` | Toggle Read / Split Edit |
| `Ctrl+S` / `Ctrl+Shift+S` | Save / Save As |
| `Ctrl+P` | Open PDF Export options |
| `Ctrl+F` | Find in document |
| `Ctrl+\` | Toggle Outline / Files sidebar |
| `Ctrl+=` / `Ctrl+-` | Increase / decrease text size |

---

## Build from Source

**Prerequisites on Windows:**
- Rust toolchain (`rustup`, target `x86_64-pc-windows-msvc`) + Visual Studio Build Tools (C++ & Windows 10/11 SDK)
- Microsoft Edge WebView2 Runtime (pre-installed on Windows 10/11)

```powershell
# 1. (Optional) Refresh vendored KaTeX & Mermaid assets
powershell -ExecutionPolicy Bypass -File scripts\fetch-vendor.ps1

# 2. Run checks & tests (from Visual Studio x64 Developer Prompt)
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked

# 3. Build & test Windows 11 shell extension DLL (optional)
cd shell-ext
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cd ..

# 4. Create Portable ZIP, SHA256SUMS.txt (and Setup EXE if Inno Setup 6 is installed)
powershell -ExecutionPolicy Bypass -File scripts\package-release.ps1
```

<details>
<summary><b>Project directory layout</b></summary>

<br />

```text
md-reader/
├── src/                # Rust reader, markdown engine, watcher, PDF exporter, updater
├── shell-ext/          # Windows 11 IExplorerCommand COM DLL & Sparse MSIX manifest
├── assets/             # Embedded UI, icons, and offline KaTeX/Mermaid vendor assets
├── samples/            # Nested sample folders & stress-test Markdown documents
├── installer/          # Inno Setup script (md-reader.iss)
├── scripts/            # Build, packaging, SemVer bump, local install & shell scripts
├── docs/media/         # Screenshots, logo, and theme demo GIF for documentation
├── AGENTS.md           # Strict SemVer & release governance rules
├── CHANGELOG.md        # Keep a Changelog release history
├── CONTRIBUTING.md     # Contributor workflow & verification guide
├── SECURITY.md         # Vulnerability reporting & security model
└── dist/               # Generated release outputs (gitignored)
```

</details>

## Contributing & Security

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before opening a pull request. Security vulnerabilities can be reported privately via [SECURITY.md](SECURITY.md).

---

## Built With

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![WebView2](https://img.shields.io/badge/Edge%20WebView2-0078D7?style=for-the-badge&logo=microsoftedge&logoColor=white)](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)
[![KaTeX](https://img.shields.io/badge/KaTeX-329894?style=for-the-badge)](https://katex.org/)
[![Mermaid](https://img.shields.io/badge/Mermaid-FF3670?style=for-the-badge&logo=mermaid&logoColor=white)](https://mermaid.js.org/)
[![Windows](https://img.shields.io/badge/Windows%2010%2F11-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://www.microsoft.com/windows)

## License

MIT License — see [LICENSE](LICENSE). Bundled third-party assets (`KaTeX`, `Mermaid`) are licensed under their respective MIT licenses.
