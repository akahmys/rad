# ADR-0014: `rad` is licensed GPL-3.0-or-later

- **Status**: Accepted
- **Date**: 2026-12-13

## Context

`rad` was MIT-licensed through 0.10.0. The rewrite (ADR-0011) replaced every
line of its code, and the human chose on 2026-12-13 that the new code be
GPL, and of the versions offered, GPL-3.0-or-later.

`cargo deny check licenses` holds every crate of the workspace, `rad` included,
to `deny.toml`'s allow-list, which names only permissive licences. With
`license = "GPL-3.0-or-later"` it failed on `rad` itself.

## Decision

- `LICENSE` holds the text of the GNU General Public License, version 3,
  fetched from `https://www.gnu.org/licenses/gpl-3.0.txt` on 2026-12-13: 674
  lines, SHA-256 `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986`.
  `Cargo.toml` states `GPL-3.0-or-later`.
- `deny.toml` excepts the crate `rad` alone, for `GPL-3.0-or-later`. The
  allow-list stays the policy for dependencies, which stay permissive: a
  copyleft licence for a dependency is still a rule change.
- Releases up to 0.10.0 stay under MIT, as they were published.

Shown: `cargo deny check licenses` passed with the exception, and failed with
it naming another crate.

## Consequences

- Code copied from Freehand or any other project (ADR-0012's S2) must be under
  a licence compatible with GPL-3.0-or-later; whether it is, is checked when
  the code is copied, and **nothing** checks it now.
- A dependency under a permissive licence remains usable as before.
