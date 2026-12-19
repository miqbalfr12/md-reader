# Changelog

All notable changes to **MD Reader** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres strictly to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-19

### Added
- Persistent **View media (images, audio, video)** toggle in Settings (enabled by default), immediately hiding or showing media files in the left folder sidebar, closing the right-side media panel when disabled, blocking inline image click-to-inspect when off, and showing an actionable **"Enable & Open"** / **"Open Externally"** prompt for local media links in Markdown documents.
- **Open in Main View** button in the right-side panel header when previewing a PDF, allowing one-click promotion of a side-panel PDF into the main reading pane.

### Changed
- Clicking a PDF hyperlink inside a Markdown document (including `#page=N` fragment links) now opens the PDF in the resizable right-side panel using WebView2's native PDF viewer instead of replacing the main Markdown reading pane; clicking a PDF in the left folder sidebar, File Open dialog, or Recent Files continues to open it in the main reading pane.
- Clicking a PDF hyperlink in a Markdown document while **Enable PDF reading** is disabled now shows the **"Enable & Open"** / **"Open Externally"** prompt instead of opening externally without prompting.

## [0.2.0] - 2026-12-19

### Added
- Right-side collapsible and resizable **Media Panel** (`#mediaPanel`, `Esc` to close, double-click resizer to reset width) for previewing images and playing audio/video files directly inside MD Reader without opening external apps or registering OS default handlers.
- Image zoom controls (zoom in/out, fit-to-panel, reset zoom) and HTML5 `<audio>` / `<video>` player controls (play/pause, seek bar with HTTP `Range` support, volume, playback speed, and video fullscreen) hidden automatically during print / PDF export.
- Folder sidebar discovery and distinct 24×24 SVG icons for WebView2-supported images (`.png`, `.jpg`, `.jpeg`, `.gif`, `.webp`, `.svg`, `.bmp`, `.ico`), audio (`.mp3`, `.wav`, `.ogg`, `.m4a`, `.aac`, `.flac`, `.opus`, green icon), and video (`.mp4`, `.webm`, `.mkv`, `.mov`, red icon).
- Click-to-inspect for inline Markdown images and in-app playback for local audio/video links (including `#t=` time fragments) in Markdown documents.

### Fixed
- Update checker (`src/update.rs`) now detects GitHub REST API rate-limit responses (`HTTP 403`/`429`) and automatically falls back to resolving the latest release tag via `https://github.com/<repo>/releases/latest` redirect instead of reporting a generic offline error.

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

[Unreleased]: https://github.com/miqbalfr12/md-reader/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/miqbalfr12/md-reader/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/miqbalfr12/md-reader/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/miqbalfr12/md-reader/releases/tag/v0.1.0
