## Summary

<!-- Describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix (`PATCH`)
- [ ] Backward-compatible feature (`MINOR`)
- [ ] Breaking change (`MAJOR`)
- [ ] Documentation / CI / Refactor (no version bump)

## Checklist

- [ ] Updated `CHANGELOG.md` under `## [Unreleased]` (or release section if bumping version)
- [ ] If bumping version, ran `scripts/bump-version.ps1 -Version X.Y.Z` and verified with `-VerifyOnly`
- [ ] `cargo fmt --check` passes (root & `shell-ext`)
- [ ] `cargo clippy --all-targets --locked -- -D warnings` passes (root & `shell-ext`)
- [ ] `cargo test --locked` passes (root & `shell-ext`)
