---
title: PDF Print & Anti-Clipping Stress Test
module: pdf.rs
tags: [pdf, print, pagination, layout]
---

# PDF Print Layout & Pagination Verification

Use `Ctrl+P` (or `md-reader.exe --export-pdf`) on this file to verify pagination, heading orphan protection, and long-line wrapping across multiple pages.

## Section A — Long Paragraph Wrapping

Markdown documents often mix prose, inline `very_long_monospaced_configuration_identifiers_without_natural_break_points`, and extended URLs such as `https://github.com/miqbalfr12/md-reader/releases/download/v0.1.0/md-reader-v0.1.0-win64-portable.zip?verify=sha256&platform=windows-x86_64`. In print mode, none of these tokens should push the viewport wider than the printable paper margin.

## Section B — Blockquotes & Nested Lists

> Print typography should remain crisp even when reading on screen in **Dark** or **Sepia** mode. Unless *"Match current screen theme"* is enabled, MD Reader temporarily forces a clean white-paper surface during export.
>
> - Preserves code syntax coloring from `InspiredGitHub` light theme.
> - Re-renders Mermaid diagrams using light-mode contrast colors.
> - Restores your previous on-screen theme immediately after PDF completion.

## Section C — Multi-Row Print Table

| Preset | Margin (mm) | Header/Footer Minimum | Intended Use |
| :--- | :---: | :---: | :--- |
| `Normal` | 18 mm | 18 mm | Standard documentation & reports |
| `Narrow` | 10 mm | 12.5 mm (when header/footer enabled) | Dense technical specs & tables |
| `Wide` | 25 mm | 25 mm | Manuscript review & margin notes |
| `Minimal` | 6 mm | 12.5 mm (when header/footer enabled) | Compact cheat sheets & diagrams |
