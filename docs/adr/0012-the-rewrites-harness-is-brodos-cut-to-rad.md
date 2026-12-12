# ADR-0012: The rewrite's harness is brodo's, cut to what `rad` is

- **Status**: Accepted
- **Date**: 2026-12-12

## Context

ADR-0011 rewrites `rad` as one binary and keeps the rules, the gate, the hooks
and the records. The harness kept was built for the code being deleted: of `CODING.md` and
`TESTING.md`'s 40 rule rows, 24 had an enforcer cell beginning "nothing"
(counted from the tables, 2026-12-12), and Phase 75 was planned as fixing
hundreds of existing sites one rule at a time.

brodo, the owner's library in the neighbouring directory, holds the same rule
set with most of it enforced. Measured on 2026-12-12 with `ls` and `wc -l` over every file in
`scripts/audit/` and `scripts/hooks/`: `rad`'s are 10 files and 965 lines,
brodo's 20 and 4,303.
brodo has what `rad` lacks: `selftest.py`, which shows each check failing on the
defect it exists to find; `tests.py`, which holds every test to a committed
list; `git_guard.py`, a fuller guard than `claude_guard.py`; a `pre-push` hook;
fuzz targets for untrusted input; mutation testing under a memory guard; and
`cargo deny`'s advisories switched on.

Neither project scanned for secrets or personal data at push time. Both scan
the staged change at commit and the whole history in the gate. `rad` has no
`pre-push` hook, so a push a human makes is not checked at all; brodo's refuses
a push without a recorded gate pass but scans nothing itself. A commit made by
`rebase`, `cherry-pick`, `merge` or another clone runs no `pre-commit`, and a
personal rule added later reaches no earlier commit. Every author and committer
email in both histories was a `users.noreply.github.com` address
(`git log --format='%ae%n%ce'`, 2026-12-12).

## Decision

The rewrite's first milestone is the harness: the gate passes on an empty
crate and `selftest.py` shows every check firing, before any of `rad`'s code is
written. The rules then hold from the first line instead of being fixed after.

Taken from brodo, adapted to one binary:

- The enforcement of `CODING.md`'s rules as brodo holds them, with `clippy.toml`, `source.py` and
  `lint_filter.py`. `rad`'s own numbers and texts stand: Rule 4 exempts no
  file, Rule 12's list of crates that compile C stays, since an HTTPS
  client may need one, unmeasured until the dependencies are chosen, Rule 23 stays, and Rule 22, WebAssembly, is retired and leaves its
  number unused. Rule 3's untrusted input is the provider's stream, the
  history file the model edits, skill frontmatter and the config, and each has
  a fuzz target.
- `selftest.py`, `tests.py` with a `test-list.txt`, and `commit_msg_check.py`
  requiring `ROADMAP.md` §1 changed by a commit that adds a record or ticks a
  box.
- `git_guard.py` in place of `claude_guard.py`.
- Mutation testing before a milestone closes, under the memory guard; tests
  writing only under their own `CARGO_TARGET_TMPDIR` directory; `cargo deny`'s
  advisories on.
- `CHANGELOG.md` and `SECURITY.md`, the latter stating that `rad` has no
  sandbox.

Added for `rad`: a scripted fake provider, so that the loop runs end to end
with the same output for the same input; and tests holding the model's tools
to `bash` alone and the runtime prompt to a committed copy.

Secrets and personal data are checked at three points, and the human decided
that push is the one that must be whole:

1. **Commit** (`pre-commit`, `commit-msg`): the staged change and the message.
   An early warning, kept because a finding there costs least to fix.
2. **Push** (`pre-push`): everything the push sends — every commit's change,
   message, author and committer, and every tag's message — scanned with the
   repository's rules and the personal rules, with `leak_input.py` reading the
   files betterleaks skips by name, and `paths.py`. An author or committer
   email that is not a `noreply` address is refused. A missing scanner or rule
   file refuses the push. The hook also requires brodo's recorded gate pass at
   each commit pushed.
3. **The gate**: the whole history, so that a rule added later reaches every
   earlier commit.

Not taken: brodo's sources rules S1, S3, S4 and S5 and `PROVENANCE.md`, its
Rule 12 (no C compiled at all), its Rule 22 (settings structs), Miri,
semver checks, the formats document, image tests, benchmarks and T14's survey.
S2 is taken if code is copied from Freehand or another crate.

Rejected: scanning at push only, which leaves a finding to be fixed by
rewriting commits made long before; and relying on GitHub's push protection,
which cannot hold the personal rules.

## Consequences

- No code of `rad`'s is written until the harness milestone closes.
- `git push --no-verify` by a human gets round the push check. Nothing stops
  it; `git_guard.py` stops an agent doing it.
- `PLANNING.md`'s procedural rules are cut to what a check holds or the human
  decides, which this record's acceptance does not yet settle row by row.
