# ADR-0008: One version, raised when a milestone closes

- **Status**: Accepted
- **Date**: 2026-10-20

## Context

`TESTING.md` section 7 said how a version is written and where it is recorded,
and not when it changes. `project_template_rust`'s rule for that — one version
for the workspace, raised by closing a milestone — was set aside as V2, "does
not transfer yet", because there was no `[workspace.package]` to inherit from.

Measured on 2026-10-20, `rad` carried three unrelated numbers:

- 0.9.0 in the root package, `ext/rad-orchestrator` and `models`, set when
  Phase 74 closed;
- 0.1.0 in the other 16 members, which no change had ever moved;
- `"0.1.0"` written by hand into each of the 13 modules' `manifest()`, a copy of
  the Cargo version that nothing kept in step.

The divergence was visible from outside. `rad --version` printed `rad 0.9.0`,
while `modules/mcp` introduced itself to every MCP server as `rad` with
`env!("CARGO_PKG_VERSION")` — its own crate's 0.1.0.

V2's text was also wrong by then: it described the root as 0.8.0 and three
members as 0.1.0.

Nothing reads a module's `version` beyond checking that it is not empty.
Compatibility is the ABI's job (`ABI_VERSION`, `rad:kernel@1.0.0`), which
`ARCHITECTURE-NEXT.md` section 3.5 keeps deliberately separate from any release
number.

Three arrangements were weighed. Independent versions per module would mean
something once modules ship separately; today they are built from one workspace
by one script and shipped together, so it would be numbering with no reader.
Leaving the numbers as they were and correcting only the text would leave `rad`
announcing 0.1.0 to MCP servers.

## Decision

The template's rule, adopted whole with one exception.

- **One version**, written once as `[workspace.package] version`. Every member
  takes `version.workspace = true`, and every module's manifest reports
  `env!("CARGO_PKG_VERSION")`, so `rad --version`, the manifests and the MCP
  `clientInfo` say the same thing.
- **Closing a milestone raises MINOR**, unconditionally, whatever the milestone
  contained. A change that only fixes the last version raises PATCH.
- **The ABI and the WIT package keep their own numbers.** They version a
  contract, not a release, and move only when the contract does.
- **The exception is `templates/rust`**, the `DETACHED` member. It is copied
  out of the workspace to start a module, and `version.workspace = true` would
  not build once copied; its version is the new module's, not `rad`'s.

`scripts/audit/workspace.py` holds the first and the record: every
non-detached member inherits the version, and `ROADMAP.md` section 5's last row
states the version `Cargo.toml` does.

Phase 76, closed before this was decided, is the first milestone it applies to:
it sets 0.10.0, not 0.9.1. It contained only fixes, but the rule is
unconditional so that nobody has to judge what a milestone was.

## Consequences

- The phase labels in `docs/plans-archive.md` up to `v0.75.0`, and the `v0.0.0`
  tag on `c402bb3`, stay as they are. They were never releases, `TESTING.md` V3
  already says so, and deleting the tag would rewrite what the repository
  recorded at the time.
- 16 members jump from 0.1.0 to the workspace version in one change. Nothing
  consumes those numbers, so nothing breaks; the check that it is so is the
  gate's full test run.
- Raising MINOR on every close makes 0.MINOR grow with the milestone count. 1.0
  stays the human's decision (V5), and nothing here approaches it.
- Whether a tag is pushed stays a separate instruction each time, like any
  push.

## Amendment, 2026-10-20

How `workspace.py` holds the decision, settled while AWU 1005 and 1006
implemented it.

**V1 is reported before `cargo metadata` runs.** A workspace whose members
inherit a version the root does not declare cannot be read by `cargo metadata`
at all. The first version of the check ran after it, so removing the root's
version failed the gate with a Python traceback and no message — exit 1, and
nothing saying why. The negative control showed it: it failed, but not for the
reason it was written to catch. The check now runs first and names the missing
line.

**V1 reads the `[package]` table only.** The root manifest holds both
`[workspace.package] version`, which members inherit, and its own `[package]`,
which inherits like any other member. The first version matched the workspace
line as the root's own and failed the root.

**V3 compares the last row of `ROADMAP.md` section 5 only.** Earlier rows are
history, and history stays as it was written even where it reads oddly now —
0.8.0's row names a hash rather than a tag. A version cannot be set without a
row, nor a row added without the version, which are the two mistakes a release
can make; whether the row's date and "set by" are right is held by review.
