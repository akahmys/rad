# ADR-0003: Lints are inherited from the workspace, and the toolchain is pinned

- **Status**: Accepted
- **Date**: 2026-10-19

## Context

There was no `[workspace.lints]` table and no member declared
`[lints] workspace = true`. Lints were crate attributes:
`#![deny(clippy::pedantic)]` on 15 of the 19 members. `src/lib.rs` — the root
package's library, which is most of the code — along with `models`, `rad-abi`
and `rad-sdk` carried none, so the bulk of the tree sat outside the lint
`CODING.md` claims for it. AWU 993 to 995 brought those four up to `pedantic`,
85 findings down to 2.

A new member would have inherited nothing, and nothing would have said so. The
template's `AUDITING.md` names this as one of two traps: a crate without
`[lints] workspace = true` escapes every lint in the table, `forbid` included.

The toolchain was unpinned as well. `cargo fmt --check` and
`cargo clippy -D warnings` are version-sensitive, so the gate's answer depended
on whichever compiler happened to be active.

## Decision

`[workspace.lints.clippy]` holds the lints, each annotated with what it is for,
and every one of the 19 members declares `[lints] workspace = true`.

The table holds only what the tree satisfies today across every member and
every target: `match_wildcard_for_single_variants`, `cast_possible_wrap`,
`cast_sign_loss`, `float_cmp` and `dbg_macro`. Each of the five was shown to
fail `cargo clippy -D warnings` when violated, with no `-W` flag passed, so the
table is enforcing rather than decorative. The rest of `CODING.md`'s rules
arrive with the unit that makes the tree pass them.

**`clippy::pedantic` stays as the 15 crate attributes for now.** Moving it into
the table means denying it for the four crates that never had it and for every
test target, which reports 52 findings — 24 of them in `templates/rust`, 23 in
test code. That is a unit of its own. Until it lands there are two mechanisms
for one purpose, which `PLANNING.md` section 2 would otherwise forbid; this
record is the exception, and `ROADMAP.md` section 4 carries the work.

`disallowed_types` was left out for a different reason. Denying it without a
`disallowed-types` list in `clippy.toml` is a lint that bans nothing — the other
trap `AUDITING.md` names — and the list cannot be written until the 68
`HashMap` and `HashSet` sites are gone. There is no `clippy.toml` yet because
none of the five lints takes a threshold or a list.

`rust-toolchain.toml` pins 1.97.1, the version running when this landed, with
`rustfmt` and `clippy`, and `targets = ["wasm32-wasip2"]` because every module
and extension is built for it — without that line a fresh clone passes the
native checks and fails the component build. `rust-version = "1.97"` in the root
`[package]` states the same version.

`rustfmt.toml` sets `max_width = 100`, which is rustfmt's own default and
reformats nothing; it exists so a future change to that default cannot reformat
the tree without a commit saying so. `use_small_heuristics = "Max"`, which
`project_template_rust` sets, is not adopted: it reformats 546 files here.

## Consequences

- A new member that forgets `[lints] workspace = true` escapes the table
  silently. **Nothing checks that today**; `scripts/audit/workspace.py` will
  (ROADMAP.md section 2, AWU 998).
- The four crates that had no attribute now inherit five lints. They are still
  not under `pedantic`, which the other 15 are, so the tree is not uniform until
  the `pedantic` unit lands.
- A contributor without 1.97.1 has `rustup` fetch it on the first cargo command.
- `rust-version` sits on the root package only. The members have versions of
  their own and there is no `[workspace.package]` to inherit from, which is the
  same gap that keeps `TESTING.md`'s single-version rule out of reach
  (ROADMAP.md section 4).
