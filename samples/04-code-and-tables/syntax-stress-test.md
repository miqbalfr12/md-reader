---
title: Multi-Language Syntax Highlighting Stress Test
module: syntect
tags: [rust, typescript, powershell, sql, json]
---

# Syntax Highlighting & Long Line Wrapping

Tests `syntect` token styling across Light, Sepia, and Dark themes, plus Copy button behavior and long unbroken line wrapping.

## Rust

```rust
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ExportJob {
    pub input: PathBuf,
    pub output: PathBuf,
    pub match_screen_theme: bool,
}

pub fn summarize_export(job: &ExportJob) -> String {
    format!("Exporting {} -> {}", job.input.display(), job.output.display())
}
```

## PowerShell

```powershell
$Target = "$env:LOCALAPPDATA\Programs\MD Reader\md-reader.exe"
if (Test-Path $Target) {
    Get-FileHash -Path $Target -Algorithm SHA256
}
```

## TypeScript

```typescript
interface ReaderPrefs {
  theme: "system" | "light" | "dark" | "sepia";
  fontFamily: "sans" | "serif" | "mono";
  fontSize: number;
}

export const defaultPrefs: ReaderPrefs = {
  theme: "system",
  fontFamily: "sans",
  fontSize: 16,
};
```

## SQL & JSON

```sql
SELECT id, title, updated_at
FROM documents
WHERE folder_path LIKE '%/samples/%'
ORDER BY updated_at DESC
LIMIT 25;
```

```json
{
  "app": "md-reader",
  "singleBinary": true,
  "offlineMath": "KaTeX",
  "offlineDiagrams": "Mermaid"
}
```

## Ultra-Long Unbroken Line (Overflow Test)

```text
https://github.com/miqbalfr12/md-reader/releases/download/v0.1.0/md-reader-v0.1.0-win64-portable.zip?checksum=e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855&very_long_query_parameter=supercalifragilisticexpialidocious_overflow_verification_token_1234567890
```
