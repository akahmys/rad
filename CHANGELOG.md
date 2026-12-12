# Changelog

Each version, newest first, with the milestones it closed and every change that breaks a
user (TESTING.md V2, V3). A change that breaks a promise is written under
`## Unreleased`, `### Breaking`, in the commit that makes it. The phase labels in
`docs/plans-archive.md` are not releases and never were.

## Unreleased

### Changed

- The licence is GPL-3.0-or-later, in place of MIT (ADR-0014). Releases up to 0.10.0
  stay under MIT.

### Breaking

- `rad` is being rewritten as one binary (ADR-0011): the WebAssembly host, its modules
  and extensions, the configuration they read and the commands they served were deleted,
  and the binary does nothing until Phase 79 closes as 0.11.0. The last working `rad` is
  the tag `v0.10.0`.

## 0.10.0 (2026-10-20)

Closes Phase 76, Snapshot scope. Set by the commit tagged `v0.10.0`.

## 0.9.0 (2026-10-20)

Closes Phase 74, Harness Rebuild. Set by the commit tagged `v0.9.0`.

## 0.8.0 (2026-07-07)

Closes no recorded milestone. Set by `aa56b99`.
