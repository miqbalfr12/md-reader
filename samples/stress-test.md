---
title: MD Reader Comprehensive Stress Test
author: Antigravity
date: 2026-12-15
tags: [rust, markdown, pdf, katex, mermaid]
---

# MD Reader — Layout & PDF Verification

This document tests **GFM**, **syntax highlighting**, **local images**, **KaTeX math**, **Mermaid diagrams**, **wide tables**, and **long unspaced lines** to verify that PDF export stays crisp and well-formatted.

> [!NOTE]
> Currency literals like \$100 and \$250 stay plain text, while math expressions render cleanly via offline KaTeX.

> [!WARNING]
> Long code lines and wide multi-column tables must wrap gracefully in `@media print` instead of clipping off the right margin.

## 1. Local Relative Image

![Local Architecture Diagram](./sample-diagram.svg "MD Reader Pipeline")

## 2. KaTeX Mathematical Expressions

Inline energy-mass equivalence: $E = mc^2$, and quadratic roots $x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$.

Display integral:

$$
\int_{0}^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}
$$

## 3. Mermaid Flowchart (Offline Lazy Render)

```mermaid
flowchart LR
    MD[Markdown File] --> Parser[pulldown-cmark + syntect]
    Parser --> WebView[Edge WebView2 Reader]
    WebView --> Prep[Print Prep: Light Theme + Fonts + SVG Scale]
    Prep --> PDF[ICoreWebView2_7::PrintToPdf]
```

## 4. Wide Table Stress Test

| Module | Crate / Tech | Purpose | Memory Impact | PDF Behavior | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `markdown.rs` | `pulldown-cmark` 0.13 + `syntect` | Parse GFM, Math, Alerts, Highlight | Low (zero JS parse) | Light syntax theme forced | Escapes raw scripts |
| `watcher.rs` | `notify-debouncer-mini` | Detect Antigravity / VS Code atomic saves | Negligible | N/A | Conflict banner if dirty |
| `pdf.rs` | `ICoreWebView2_7::PrintToPdf` | Async native PDF generation via `EventLoopProxy` | Shared WebView2 | Anti-clipping `@media print` | Never blocks UI thread |

## 5. Syntax Highlighting & Long Line Wrapping

```rust
pub fn render_and_measure_long_identifier_without_spaces(very_long_configuration_parameter_name_for_wrapping_test: &str) -> String {
    format!("https://example.com/very/long/unbroken/path/segment/that/must/wrap/cleanly/inside/a4/pdf/output/{}", very_long_configuration_parameter_name_for_wrapping_test)
}
```

## 6. Checklist & Footnotes

- [x] Single portable `.exe` with embedded UI and vendor assets
- [x] Toggle Read / Split / Edit modes (`Ctrl+E`)
- [x] Non-blocking Conflict Banner on external disk change[^1]

[^1]: Protects unsaved edits inside Quick Edit Mode when VS Code or Antigravity updates the same file on disk.
