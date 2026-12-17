# Security Policy

## Supported Versions

Security fixes are released on the latest `0.x` minor version.

| Version | Supported |
| --- | --- |
| Latest release (`0.1.x`) | Yes |
| Older releases | Upgrade to latest |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report vulnerabilities privately via GitHub Security Advisories:

- **Private Advisory**: <https://github.com/miqbalfr12/md-reader/security/advisories/new>

Include as much detail as possible:
- Steps to reproduce or a minimal `.md` / input sample
- Affected version and Windows version
- Potential impact (e.g. XSS inside WebView2, arbitrary local file access, unsafe URL scheme handling)

## Security Architecture & Verification

- **Offline rendering**: Markdown is parsed in Rust (`pulldown-cmark`) and sanitized before reaching Edge WebView2 (`<script>`, `<iframe>`, `<object>`, `<embed>`, inline `on*` handlers, and `javascript:` / `vbscript:` / `data:` links are stripped).
- **Local image allowlist**: The `http://app.localhost/__local` custom protocol only serves canonicalized image paths explicitly referenced by the currently rendered Markdown document.
- **External URLs**: Links clicked in documents or update notes are validated to allow only `http://`, `https://`, `mailto:`, or `tel:` schemes before handing off to the OS shell.
- **Release integrity**: Every GitHub Release publishes `SHA256SUMS.txt` alongside `md-reader-v*-win64-setup.exe` and `md-reader-v*-win64-portable.zip`. Because binaries are not signed with a paid commercial Authenticode certificate, always verify the SHA256 checksum after downloading.
