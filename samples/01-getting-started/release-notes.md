---
title: Sample Release Notes
version: v0.1.0
status: Stable
tags: [changelog, roadmap, milestones]
---

# Release Notes & Milestone Log

This file exercises nested lists, strikethrough formatting, inline code badges, and task completion tracking.

## v0.1.0 — Initial Windows Release

1. **Native Desktop Shell**
   - Built with pure Rust (`tao` + `wry`) on top of Windows Edge WebView2.
   - Zero Node.js or Electron bundle overhead (~6 MB executable).
2. **Offline Document Rendering**
   - Embedded `KaTeX` fonts & scripts (zero internet required).
   - Lazy-loaded `Mermaid` diagram rendering for flowcharts, sequences, and state machines.
   - ~~Legacy client-side Prism highlighter~~ replaced with pure-Rust `syntect`.
3. **Workflow & Windows Integration**
   - Folder explorer tree with instant filename filtering.
   - `HKCU` `.md` Open-With auto-repair if a portable folder moves.
   - Optional Windows 11 top-level Explorer context menu (`IExplorerCommand` + Sparse MSIX).

> [!NOTE]
> See [PDF Print Layout](../02-architecture/subsystems/pdf-print-layout.md) for how `@media print` rules prevent table clipping.
