# ADR-0008: One version, raised when a milestone closes

- **Status**: Amended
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

## Amendment, 2026-10-20

**V4's "Enforced by" column described a repository that no longer existed.** It
said the one tag was `v0.0.0`. `git tag -l` listed three by then: `v0.9.0` on
`ea17d60` and `v0.10.0` on `fb2be63`, each on the commit that set its version,
and `v0.0.0` on `c402bb3`. The column was restated to that measurement. V4 is
still held by nothing, and the tags are local.

The record's own Status still read `Accepted` after the first amendment, and was
corrected to `Amended`.

## Amendment, 2026-12-12

**The rewrite (ADR-0011) needed versions to mean something to a user.** The
rules above number releases and record them, but say nothing of what a version
promises, and V2 would have raised MINOR for Phase 78, which changes nothing a
user gets. brodo's rules (its `TESTING.md` §5, read 2026-12-12) hold semantic
versioning over stated promises, a format version per file it writes, a
changelog in place of a table, and `rust-version` fixed within a MINOR.

The human decided:

- **The version stays below 1.0** until the human decides otherwise (V5). The
  rewrite's first release raises MINOR from 0.10.0; tags cannot go back.
- **A milestone that changes nothing a user gets sets no version.** V2 applies
  to the others.
- **No version is set until the rewrite has its shape**: the version stays
  0.10.0 until Phase 79 closes, whatever closes or is fixed before it, and no
  release is cut in between. The first version after it is 0.11.0.
- **What a version promises** is the command line and its options, `-p`'s output
  and exit codes, the configuration file's schema, the history file's format,
  and where `AGENTS.md` and skills are looked for. The runtime prompt's text, the
  meter's wording and the model's behaviour promise nothing. Below 1.0 a MINOR
  may break a promise; from 1.0 only a MAJOR may.
- **The history file carries a format version of its own**, independent of the
  release, raised by any change to it. A release reads the format before its
  own and refuses older ones, naming them.
- **`CHANGELOG.md` replaces `ROADMAP.md` §5**: a section per version, newest
  first, its newest the version `Cargo.toml` states, and a change that breaks a
  promise written under `## Unreleased`, `### Breaking`, in the commit that
  makes it.
- **`rust-version` is raised only with MAJOR or MINOR**, never PATCH.
- **From 1.0, the last release's tests of the command line, the configuration
  and the history format run against the current code.** `cargo-semver-checks`
  is not used: `rad` has no library API to check.
- **A change to the default prices or model names is a PATCH.** Both can be
  overridden in the configuration.

Open: how a release is distributed — a binary attached to a GitHub release,
crates.io, or an install script — which decides V4's steps and whether
`git_guard.py` lets a version tag be pushed; and, after 0.11.0, whether a
release may be cut between milestones, as brodo's ADR-0040 allows.

`TESTING.md`'s V rows are restated to this in Phase 78, with their checks, as
the rest of the rules are (ADR-0012). Until then they stand as written.

## Amendment, 2026-12-12 (second)

**The history file turned out not to be `rad`'s format.** ADR-0013's amendment
took Freehand's four layers, in which the model's editable context is in the
provider's own format, which `rad` cannot promise. What a version promises
about the history, and what the format version above versions, is instead the
session directory's layout and the journal's schema. The transcript promises
nothing beyond being what is sent next.

## Amendment, 2026-12-13: the rows restated

AWU 1017 restated `TESTING.md`'s V rows to the amendments above and added V6
(the session format's version), V7 (`rust-version` within a MINOR) and V8 (the
last release's tests from 1.0). `CHANGELOG.md` replaced `ROADMAP.md` §5, with a
section for each of 0.8.0, 0.9.0 and 0.10.0 from its rows, and under
`## Unreleased`, `### Breaking`, the deletion AWU 1008 made, which broke every
promise 0.10.0 kept. `PLANNING.md` §5 lost the row of the section that went.

`workspace.py` holds V3 by `CHANGELOG.md`'s newest `## <version> (<date>)`
instead of the table's last row, and V7 as brodo's does: a version whose PATCH
is above 0 states the `rust-version` of the tag `vMAJOR.MINOR.0`.

Shown to fire: `CHANGELOG.md` ahead of `Cargo.toml`, and `Cargo.toml` ahead of
it, each failed `workspace.py` naming both versions; 0.10.1 with 0.10.0's
`rust-version` passed, and with it lowered failed V7 against tag `v0.10.0`.
