---
title: File Watcher & Live Sync
module: watcher.rs
depth: level-3
tags: [watcher, atomic-save, conflict]
---

# File Watcher & Atomic Save Sync

This document sits in a **level-3 nested folder** (`samples/02-architecture/subsystems/`) to verify deep folder tree expansion and scroll-preserving reloads.

## How Atomic Saves Are Handled

Modern editors such as VS Code, Neovim, and Antigravity often save files by writing a temporary file and renaming it over the target path.

1. `notify-debouncer-mini` monitors the active file's parent directory.
2. Unrelated sibling files are filtered out before reading disk bytes.
3. Identical byte hashes/contents are ignored to avoid redundant DOM reloads.
4. Scroll ratio and cursor context are preserved across reloads.

### Conflict Resolution Matrix

| Local Editor State | External Disk Change | MD Reader Action |
| :--- | :--- | :--- |
| Clean (`is_dirty = false`) | Content modified | Auto-reload immediately & preserve scroll |
| Clean (`is_dirty = false`) | File touched (same bytes) | Ignore no-op event |
| Unsaved edits (`is_dirty = true`) | Content modified | Show non-destructive Conflict Banner |
| Unsaved edits (`is_dirty = true`) | User clicks **Reload from Disk** | Discard local buffer & load disk version |
| Unsaved edits (`is_dirty = true`) | User clicks **Keep My Edits** | Stay in editor & keep dirty flag |

Back to [Rendering Pipeline](../rendering-pipeline.md) or [Welcome](../../01-getting-started/welcome.md).
