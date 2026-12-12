# ADR-0007: A snapshot copies what the turn names

- **Status**: Superseded by ADR-0011
- **Date**: 2026-10-20

## Context

`rad` takes a filesystem snapshot before executing a turn's pending tool calls,
so an L2 error can restore the workspace (`runner/done.rs`, and
`RasRpcCommand::CheckoutSnapshot` on the error path above it). Two decisions in
that path were never examined together:

- `execute_pending_calls` passes `target_paths: vec![PathBuf::from(".")]` — the
  whole workspace, whatever the calls are about to touch.
- `FsSandbox::copy_dir_all` recurses into every subdirectory with no exclusions.

The cost was found by looking at the disk rather than by any test.
`.rad/snapshots` held 27 directories. One of them, `node_47`, was 113 GB across
390,280 files: `target/` accounted for 113 GB of that, `templates/` 349 MB, and
everything else together about 350 MB. `.git/` was copied too. The 349 MB was
not source either: `templates/rust/target` is 348 MB of it, and the workspace
with the four names below excluded at every depth is 9.5 MB
(`du -sh -I target -I .git -I node_modules -I .rad .`, 2026-10-20). The volume showed
612 Gi used of 926 Gi; deleting the 27 directories returned it to 543 Gi.

So a snapshot was copying roughly 12,000× what a rollback could use, once per
assistant turn with pending tool calls. Two of those numbers do not add up on
their own — 27 directories of 113 GB is about 3 TB of content on a 926 GB
volume, and removing all of it freed 69 GB — so the copies were sharing storage
rather than each occupying its own. The mechanism was **not** confirmed: APFS
cloning is the obvious candidate, but whether `std::fs::copy` reaches it on
macOS was not read in the standard library's source (the `rust-src` component
is not installed here) and not measured directly. What is measured is that the
sharing exists and that it is the only reason the volume had not filled.

Nothing was wrong with the *design* of the argument: `take_snapshot` takes
`target_paths` precisely so a caller can say what it is about to disturb. The
call site ignored it.

Three fixes were available. Excluding build and VCS directories inside
`copy_dir_all` (A) keeps the current coarse behaviour and makes it affordable.
Capping the snapshot by size or file count (B) turns the problem into a silent
truncation at an arbitrary threshold. Passing the paths the pending calls name
(C) is what the parameter was for.

## Decision

(C) and (A), in that order of intent and the reverse order of landing.

`execute_pending_calls` derives its `target_paths` from the pending calls'
arguments, reading `path`, `file_path` and `filename` — the same keys
`digest.rs` already reads to say which files a conversation touched. A call that
names no path contributes no target. When no call names one, no snapshot is
taken, rather than falling back to `"."`.

`copy_dir_all` skips `target/`, `.git/`, `node_modules/` and `.rad/` by
directory name. This is the safety valve, not the fix: any other caller passing
a directory — `tests/e2e_tests.rs` passes a file, `src/fs/tests.rs` passes both
— is covered by it without knowing about it, and `.rad/` is in the list because
the snapshot directory lives there and copying it into itself is the one failure
that compounds.

(A) lands first. It is independent, and with it in place a `"."` that survives
anywhere is expensive rather than catastrophic.

## Consequences

- A rollback no longer restores a file that a shell command modified without
  naming it in its arguments. This is a real narrowing. It is accepted because
  the alternative is a 113 GB copy per turn, and because the guarantee was
  already partial in the other direction: `restore_dir_all` copies and never
  deletes, so a file a command *created* was never undone by a rollback even
  when `"."` was snapshotted.
- A path outside the workspace in a tool's arguments would make `take_snapshot`
  fail on `strip_prefix`, taking the whole snapshot with it. The derivation
  therefore keeps only relative paths that do not climb out with `..`; an
  absolute path is dropped with the same loss of coverage as a command that
  names no path at all.
- A path that does not exist yet is harmless and is kept: `canonicalize_path`
  resolves the longest existing prefix (`src/fs/path.rs`, `clean_path`) and
  `take_snapshot` then skips it, because it is neither `is_dir` nor `is_file`.
  That is how a to-be-created file is handled without a special case.
- Excluding by directory name excludes a user's own directory of that name. A
  workspace with a real `target/` of source files loses it from snapshots. The
  names were chosen for being conventionally generated; no mechanism
  distinguishes the two cases and none is added.
- The 27 existing snapshot directories were deleted rather than migrated.
  Nothing under `.rad` is tracked and `.gitignore` excludes it, so what was lost
  is rollback for turns that had already finished.
- Neither change is caught by a test that existed. `src/fs/tests.rs`'s
  `test_snapshot_backup_restore` passes a file and a two-file directory, so no
  exclusion it could make would alter the result, and nothing anywhere asserted
  on what `execute_pending_calls` passes. Both AWUs land their own check.
