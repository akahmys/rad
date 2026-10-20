# ADR-0004: One script is the gate, and it says what it leaves out

- **Status**: Amended
- **Date**: 2026-10-19

## Context

`.github/workflows/ci.yml` was the only gate, and it defined its own steps:
`betterleaks`, `cargo check`, `cargo clippy -D warnings`, `cargo test`, and a
separate job for `wasm32-wasip2`. Nothing ran the same set locally, so "it
passes" meant "it passed in CI, on whichever compiler GitHub's image happened to
provide". `AGENTS.md` named `ci.yml` as the gate and said there was no local
one, because naming a script that did not exist is the false claim writing rule
4 is about.

AWU 997 and 998 then added checks that nothing ran: `[workspace.lints]` is only
consulted by a clippy invocation someone makes, and `workspace.py` is a script
on disk until something calls it.

## Decision

`scripts/audit/verify_compliance.sh` runs every mechanical check and then the
tests, and ends `=== AUDIT PASSED ===` or `=== AUDIT FAILED ===`. It is what
`TESTING.md` section 4 points at, which is also what makes `AGENTS.md`'s
reference to that section true — it pointed at test-data management before.

Each step prints one `echo "[...]"` line, so `AUDITING.md`'s step table is
**derived** from the script:

```bash
grep -E '^echo "\[' scripts/audit/verify_compliance.sh
```

A table maintained beside the script drifts from it; a table the script
generates cannot.

**It unsets `RUSTFLAGS` rather than setting it empty.** The template exports
`RUSTFLAGS=""` so no user configuration can switch a lint off. Here that would
also override `.cargo/config.toml`'s `target.wasm32-wasip2.rustflags`, which the
component build needs, and the wasm step would fail for a reason that is not a
rule violation. Unsetting keeps a user's environment out while leaving the
repository's own configuration in force, and `workspace.py` is what holds that
configuration to the one allowed entry — so the property the template wanted is
still held, by a check rather than by an environment variable.

**Four things it does not run, and it says so**, each with its reason in
`AUDITING.md` and its work in `ROADMAP.md` section 4: `cargo deny check
advisories`, `cargo doc -D warnings`, the fuzzer, and `source.py`. A gate that
quietly skips a check is worse than one with fewer steps, because the first
reads as complete.

**The working-tree scan covers tracked files, not the whole tree.** Rule 14 is
about what is committed, and `betterleaks dir .` also reads git-ignored files —
on the machine this landed on, `.claude/settings.local.json` holds 15 absolute
home paths in per-machine permission grants and can never be committed. Scanning
`git ls-files` instead keeps `.betterleaks.toml` untouched: no allow-list entry
was added, so nothing was widened. Coverage stays whole between the three
places — tracked content in the gate, staged content in the pre-commit hook, and
the past in the history scan.

## Consequences

- The gate is slower than CI's five parallel jobs: one machine runs the native
  clippy pass, the wasm pass, a full history scan and the test suite in turn.
  That is the cost of one definition of each check.
- A contributor needs `cargo-deny`, `betterleaks`, `python3` and a personal
  rules file. The gate fails closed on each rather than skipping.
- **`ci.yml` still defines its own steps.** Until AWU 1001 folds it into one
  call of the gate, a check can pass locally and differ in CI, which is the
  situation this record only half ends.
- The step list is derivable, so adding a step without a `[...]` line hides it
  from `AUDITING.md`. Nothing checks that; it is held by review.

## Amendment, 2026-10-20

Two things, both found by AWU 1001 while folding CI into the gate.

**The gate was not building the Wasm components the tests load.** Its Rule 22
step ran `cargo clippy --target wasm32-wasip2`, which type-checks without
emitting a component, and 33 integration tests load
`target/wasm32-wasip2/debug/*.wasm`. On the machine this was written on those
files existed from August, so the test step passed against artifacts two months
old — and two of the thirteen were older than their own source, `ui` by two
days and `agent-loop` by rather more. A clean clone had nothing to load at all.
The step now builds before it lints, and the build is in the gate rather than in
CI precisely so that "it passed locally" and "it passed in CI" mean the same
thing. This is the failure the record above describes in general terms, found in
the record's own implementation.

**The personal rules cannot reach a CI runner.** They name a person, so they
live outside the repository by `AUDITING.md` section 2, and the gate failed
closed on their absence — which made the gate unrunnable in CI and would have
kept `ci.yml` defining its own steps forever. The gate now skips those three
scans when the file is absent **and** `CI` is set, and prints both that it
skipped them and that a CI pass is weaker by exactly those and nothing else. The
repository's own rules, over tracked content and over the whole history, run
either way. Supplying the file as a CI secret was the alternative; it was
rejected because it puts a person's name in a repository setting to check that
the name is not in the repository.

With those two, `ci.yml` installs what the gate needs and calls it. One job
remains beside it, running `cargo test --workspace` on macOS: a Linux-only pass
is not evidence about a program that spawns processes through a pty, and a gate
on one runner cannot give two platforms. That job builds the Wasm components
with the same command the gate's Rule 22 step uses, which is the one line this
arrangement duplicates, and `ci.yml` says so where it does it.

## Second amendment, 2026-10-20

**How the gate is invoked is part of what it reports.** Phase 76's
retrospective found two runs that returned 0 without the gate having passed. In
the first, the gate was wrapped in `timeout`, which macOS does not ship: the
shell printed `command not found` and the wrapper's absence was the only thing
that ran. In the second, the gate's output was piped through `tail`, and the
pipeline returned `tail`'s status beneath an `=== AUDIT FAILED ===` line. Both
were caught because `AGENTS.md` already said to read the last line, not the exit
status of whatever surrounded the script.

`AGENTS.md` now says to run the gate unpiped and redirect its output to a file
when it is to be read afterwards. The human adopted it as proposed.

Nothing enforces it. A check was considered and not taken: the script could
refuse to run when its standard output is a pipe (`[ -p /dev/stdout ]`). That
would catch the second case and not the first, since a missing wrapper never
starts the script, and it would make the gate's own refusal the line `tail`
shows — which is the line the existing rule already tells the reader to trust.
The rule is held by the reader, as the existing one is.
