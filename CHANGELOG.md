# Changelog

All notable changes to **MD Reader** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres strictly to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-17

### Added
- Native Windows Markdown reader built in Rust (`tao` + `wry`) on Edge WebView2 with automatic low-memory mode when unfocused.
- Full offline GitHub Flavored Markdown rendering (`pulldown-cmark` + `syntect` syntax highlighting, YAML frontmatter pills, GFM alerts, footnotes, task lists, KaTeX math, and lazy-loaded Mermaid diagrams).
- Built-in PDF reading support via Edge WebView2's native PDF viewer (`#page=N` fragment navigation, full-pane layout, live reload on external PDF changes, and automatic document-kind guards for save/edit/export shortcuts).
- Distinct file-type SVG icons in the sidebar folder tree, recent file lists, and active document badge (`M↓` blue icon for Markdown files, red PDF icon for `.pdf` files).
- Persistent **Enable PDF reading** toggle in Settings (enabled by default), with immediate sidebar/dialog filtering and actionable **"Enable & Open"** / **"Open Externally"** prompts when disabled.
- Nested folder explorer sidebar (`Ctrl+Shift+O`) with live filename filtering and filesystem watching, skipping `.git`, `node_modules`, and `target`.
- Live auto-reload on external editor saves with scroll preservation and Quick Edit (**Read | Split | Edit**, `Ctrl+E`) with non-destructive conflict resolution.
- Anti-clipping WYSIWYG PDF export (`Ctrl+P` and `--export-pdf <input.md> <output.pdf>` CLI) with paper, orientation, margin, scale, and clean white-paper presets.
- In-app GitHub Releases update checker with 24-hour startup background checks, persistent toolbar update badge, and What's New modal showing rendered Markdown release notes and direct Installer/Portable asset links.
- In-app **Windows Integration** settings modal and first-run onboarding prompt for portable runs, allowing users to set/unset default `.md`/`.markdown`/`.mdown` file associations, register Open-With & folder context menus (`HKCU`), manage the optional Windows 11 top-level Explorer context menu, detect Windows `UserChoice`/`UserChoiceLatest` overrides with a quick link to Windows Default Apps, and unregister all entries cleanly.
- Unified `MD Reader` Windows branding, explicit `AppUserModelID` taskbar grouping, per-user Inno Setup installer (`md-reader-v0.1.0-win64-setup.exe`), portable ZIP (`md-reader-v0.1.0-win64-portable.zip`), `SHA256SUMS.txt`, automatic portable relocation repair for both `HKCU` shell entries and companion Windows 11 Sparse MSIX registrations, and optional Windows 11 top-level Explorer context menu (`IExplorerCommand` + Sparse MSIX).

[Unreleased]: https://github.com/miqbalfr12/md-reader/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/miqbalfr12/md-reader/releases/tag/v0.1.0
