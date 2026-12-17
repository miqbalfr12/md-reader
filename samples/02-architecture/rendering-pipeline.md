---
title: Rendering Pipeline Architecture
module: markdown.rs
tags: [mermaid, architecture, webview2, alerts]
---

# Rendering Pipeline & GFM Callouts

This stress test exercises **all five GitHub Alert types**, **relative images from nested directories**, and **multiple Mermaid diagram types** in a single document.

> [!NOTE]
> Relative image paths like `../sample-diagram.svg` are resolved canonically and served via the secure `app.localhost` custom protocol.

> [!TIP]
> Keep `mermaid` blocks concise so they scale cleanly inside both portrait A4 PDF pages and narrow reading widths.

> [!IMPORTANT]
> Before generating a PDF, MD Reader waits for fonts, local images, KaTeX, and light-themed Mermaid SVGs to finish rendering.

> [!WARNING]
> Deeply nested diagrams with many horizontal nodes should avoid fixed pixel widths where possible.

> [!CAUTION]
> Untrusted raw HTML tags such as `<script>` are sanitized during Rust-side Markdown compilation.

## Relative Image from Level-2 Subfolder

![Sample Architecture Diagram](../sample-diagram.svg "Loaded from parent samples directory")

## Mermaid Sequence Diagram

```mermaid
sequenceDiagram
    actor User
    participant Rust as Rust Core (main.rs)
    participant Parser as pulldown-cmark + syntect
    participant WV as Edge WebView2

    User->>Rust: Open file / Drag & Drop (.md)
    Rust->>Parser: Parse GFM, Frontmatter, Math, Code
    Parser-->>Rust: Sanitized HTML + TOC + Image Allowlist
    Rust->>WV: Push UiMessage::DocLoaded
    WV->>WV: Render KaTeX & Mermaid offline
    User->>WV: Press Ctrl+P (Export PDF)
    WV-->>Rust: BeginPdfPrep complete (light paper ready)
    Rust->>WV: ICoreWebView2_7::PrintToPdf
```

## Mermaid State Diagram

```mermaid
stateDiagram-v2
    [*] --> ReadMode
    ReadMode --> SplitMode: Ctrl+E
    SplitMode --> EditMode: Select Edit
    EditMode --> ReadMode: Save or Switch
    SplitMode --> ConflictBanner: External disk edit while dirty
    ConflictBanner --> ReadMode: Reload from Disk
    ConflictBanner --> SplitMode: Keep My Edits
```
