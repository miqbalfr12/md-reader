---
title: Wide Tables, Unicode & Sanitization Edge Cases
tags: [tables, unicode, security, gfm]
---

# Wide Tables, Multilingual Text & Sanitization

## 1. Multi-Column Alignment Table

| ID | Feature | Platform | Engine / Crate | Shortcut | Status | Latency | Output | Notes |
| :---: | :--- | :---: | :--- | :---: | :---: | ---: | :--- | :--- |
| `01` | GFM Parsing | Win10/11 | `pulldown-cmark` 0.13 | `Ctrl+O` | Ready | 2 ms | HTML + TOC | Zero JS parse overhead |
| `02` | Syntax Coloring | Win10/11 | `syntect` 5.2 | — | Ready | 4 ms | Scoped CSS | `InspiredGitHub` & `base16-ocean` |
| `03` | Live Auto-Reload | Win10/11 | `notify-debouncer-mini` | Auto | Ready | 80 ms | DOM Patch | Preserves scroll position |
| `04` | Quick Split Edit | Win10/11 | WebView2 IPC | `Ctrl+E` | Ready | 12 ms | Live Preview | Conflict guard on disk edit |
| `05` | WYSIWYG PDF | Win10/11 | `ICoreWebView2_7` | `Ctrl+P` | Ready | 250 ms | `.pdf` | Light-paper & anti-clipping |

## 2. Multilingual & Emoji Rendering

- **Indonesian:** Pembaca Markdown ringan berbasis Rust untuk Windows dengan ekspor PDF bersih.
- **Japanese:** 軽量な Rust 製 Markdown リーダー & PDF エクスポーター。
- **Arabic:** قارئ ماركداون خفيف وسريع لنظام ويندوز.
- **Symbols & Keys:** <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>O</kbd> · → ← ↑ ↓ · ✅ ⚠️ 📄

## 3. HTML Sanitization Safety Test

The raw HTML script block below is intentionally included to ensure `md-reader` strips unsafe tags while keeping harmless `<details>` / `<kbd>` elements working:

<script>window.__xss_should_never_execute = true;</script>

<details>
<summary>Expandable HTML details block (safe element)</summary>

If you can toggle this block cleanly and no alert popped up from the `<script>` tag above, raw HTML sanitization is working properly.

</details>
