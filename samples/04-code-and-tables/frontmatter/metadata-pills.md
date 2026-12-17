---
title: Frontmatter Pill Bar & Horizontal Rules
author: MD Reader Maintainer
date: 2026-12-16
license: MIT
tags:
  - frontmatter
  - yaml
  - metadata
  - nested-folder
---

# YAML Frontmatter & Thematic Breaks

This file lives at depth 3 (`samples/04-code-and-tables/frontmatter/`) and verifies that:

1. Multi-line YAML lists in frontmatter collapse cleanly into metadata pills at the top of the document.
2. Subsequent `---` horizontal rules inside the document body render as `<hr>` dividers rather than being misread as frontmatter delimiters.

---

## Blockquotes & Definition Lists

> Simplicity is prerequisite for reliability.
> — *Edsger W. Dijkstra*

---

Term A
: Single-binary portable Windows Markdown reader.

Term B
: Native WebView2 PDF pipeline with pre-print KaTeX and Mermaid synchronization.
