# ADR-0012: The rewrite's harness is brodo's, cut to what `rad` is

- **Status**: Amended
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

## Amendment, 2026-12-12

**The human chose to delete the old code at Phase 78's start**, rather than
build the new crate beside it, so that no rule needed an exemption for code
about to go and two binaries were never named `rad`. AWU 1008 deleted `src/`,
`modules/`, `ext/`, `crates/`, `models/`, `wit/`, `templates/`, `tests/`,
`update_models.py`, `scripts/build_all.sh`, the release workflow,
`.cargo/config.toml`, `ARCHITECTURE-NEXT.md`, `EXTENSIONS.md` and `CONFIG.md`,
and left one binary crate whose `main` does nothing.

What that changed in the rules:

- `CODING.md` Rule 22, the WebAssembly build, was retired; its number is not
  reused. Rule 12's list of crates that compile C became empty.
- The gate's WebAssembly step went, with CI's copy of its build, the toolchain's
  `wasm32-wasip2` target, and `project.py`'s settings for the deleted members:
  `MEMBER_DIRS`, `LAYERS`, `TARGETS`, `C_BUILDERS` and `ALLOWED_RUSTFLAGS` now
  name only the one crate or nothing, and `DETACHED` and `UNTRUSTED_INPUT` are
  empty.
- `documents.py` no longer exempts `ARCHITECTURE-NEXT.md`, which is gone, and
  `AGENTS.md`'s table no longer lists the three deleted documents.

The gate passed on the empty crate, with 0 tests, and failed at its clippy step
when `main` was given an unused variable.

## Amendment, 2026-12-12: the lint table

AWU 1009 took brodo's `[workspace.lints]` and `clippy.toml` whole, with two
differences: `unsafe_code` is `forbid`, since the rewrite has no module that
needs `unsafe`, and `missing_docs` is held by `cargo doc -D warnings`, which the
gate now runs. Rule 4 became "no `unsafe` anywhere"; its exemption for tests
that call `set_var` went with the old tests.

**Rule 1's function length became 50**, brodo's, in place of `rad`'s 40, which
nothing had held. The human chose it on 2026-12-12, and chose to keep the file
length of 300 lines and hold it with a line count in `source.py` (AWU 1010)
rather than a count of functions, which measures neither what a reader has to
read nor what Rust's `impl` blocks make natural. `clippy::too_many_lines` counts
a body's code lines, not its comments or blank lines: 50 passed and 51 failed.

Every lint was shown to fire on a planted case in a scratch copy: Rules 1, 4,
6, 7, 9, 10, 16, 17, 18 and 19, seventeen lints in all.

## Amendment, 2026-12-13: the source checks

AWU 1010 took brodo's `source.py` and `lint_filter.py` and its gate step for
Rule 2, with three differences.

- **Tests stay in companion `tests.rs` files**, `rad`'s T1, not brodo's, which
  keeps them in a module at the end of the file. The human chose it on
  2026-12-12, so that the 300-line file length counts production code and a
  reader of production code does not read its tests. Production code is every
  file under `src/` but a `tests.rs`; a production file may hold
  `#[cfg(test)]` only above `mod tests;`. The gate's inline check of declared
  companion files moved into `source.py`.
- **Rule 1's file length is held** by a line count of every `.rs` file, not
  by a count of functions.
- **What rad does not have was left out**: brodo's checks of its one `unsafe`
  module, since `unsafe_code` is `forbid` here, and of T15's scratch
  directory, which arrives in AWU 1016. Rule 3's step arrives with the first
  crate listed in `UNTRUSTED_INPUT`.

Two defects were found by planting cases, and fixed: brodo's Rule 2 step ran
`cargo clippy --lib --bins`, which fails outright on a package with no
library, so a planted `unwrap` "failed" the step for that reason alone; and a
`fn` whose body began on its own line was not read for calls, so a one-line
function calling itself was not recursion. Each check was then shown to fail
on its own defect, naming its rule, and to pass the case beside it it must let
through.

## Amendment, 2026-12-13: the selftest

AWU 1011 took brodo's `selftest.py`: each script's check is run on a copy of
the tree, `target/selftest/`, as it is and with the defect it exists to find,
in every gate. Its 17 cases cover `documents.py`, `workspace.py`, each of
`source.py`'s checks, `paths.py`, `lint_filter.py`, `commit_msg_check.py` and
`claude_guard.py`; the gate's cargo and betterleaks steps stay outside it,
each shown to fail in the unit that added it. A case is added with each check
Phase 78 brings.

`source.py`, `workspace.py` and `claude_guard.py` were each made to exit 0 on
everything, and the selftest failed on every case of the one broken. A first
try at the guard failed for the wrong reason, a syntax error from the line that
broke it, and was redone.

## Amendment, 2026-12-13: the test list

AWU 1012 took brodo's `tests.py` and the `commit-msg` rule beside it
(brodo's ADR-0022), so that TESTING.md T2 is held for a deleted or renamed
test. Each member keeps `test-list.txt` beside its `Cargo.toml`, one line per
test as its executable lists it; `tests.py` fails the gate when the list and
the tests differ either way, and a commit removing a line names a record and
stages one. The step runs before the tests, and its failure ends the gate
there, as brodo's does since its amendment of 2026-12-10.

Differences from brodo's: the executables are built on `cargo test`'s default
targets, as the gate's test step runs them, not with `--all-features --lib
--bins --tests --examples`, since naming `--lib` fails on a package with no
library; the members are read from `cargo metadata`, not a `crates/*` glob;
and a member with no list fails rather than being held to an empty one.

Shown to fire: with one planted test listed the T2 step passed, and with the
test deleted the gate failed there and ran no test. In a scratch clone the
hook let through a line added, refused a line removed with no record, and let
it through with one; `selftest.py` gained that refusal as its 18th case, and
failed it when the hook's new check was made to do nothing. The case for an
undeclared `tests.rs` moved to `src/selftest/tests.rs`, since a declared
`src/tests.rs` made it pass.

## Amendment, 2026-12-13: the guard

AWU 1013 replaced `claude_guard.py` with brodo's `git_guard.py`, which splits
a command into words as the shell does and blocks, besides what the old guard
blocked, git's configuration changed for one call or for good and a commit or
a ref made by plumbing. `.claude/settings.json` runs it before every tool call,
not only Bash, so that another tool naming a shell command is read too.

**The human chose on 2026-12-13 what an agent may push**: brodo's rule,
`git push origin` of `main` and version tags `vX.Y.Z`, with no option. Every
other push, the old guard's only answer, is still blocked. Whether a push is
asked for at all stays the human's, and nothing checks it. Until AWU 1014's
`pre-push` hook, a push allowed here is not scanned as it is made; the gate's
scan of the whole history is what holds it.

Left out of brodo's: its Antigravity mode, since `rad` has no other agent's
configuration.

`selftest.py`'s two cases of the old guard became six, a call to pass and one
to block for each thing the guard refuses, the push in two: a branch other
than `main`, and an option. With the guard made to block nothing, all six
failed.

## Amendment, 2026-12-13: the push

AWU 1014 added `scripts/hooks/pre-push` and `leak_input.py`, as the decision
above states the push check, and the gate's record of a pass at a clean tree,
`target/gate-passed/<sha>`, as brodo writes it. `leak_input.py` is brodo's
`--history` mode alone, given the commits a push sends; each blob is labelled
with its path.

Every blob of the whole history, 31 MB, went through standard input with
both rule sets and found nothing (2026-12-13), so reading files without their
paths, and so without the path allow-lists, does not refuse what the gate
lets through.

Shown on a local bare repository, with a planted personal rules file through
`PERSONAL_LEAKS` so that no personal data was written: a push with no gate
pass recorded was refused, and with one let through; a planted GitHub token in
an `.svg`, a planted name in a file, the same in a commit message, an author
email at `example.com`, a planted name in an annotated tag's message and a
tagger email at `example.com` each refused a push; a clean annotated tag went
through. `betterleaks git` over the `.svg` commit found nothing, the case
`leak_input.py` exists for. The hook is outside `selftest.py`, like the gate's
other betterleaks calls.

## Amendment, 2026-12-13: the status

AWU 1015 took brodo's status check into `commit_msg_check.py`: a commit that
adds a record or ticks a box in `ROADMAP.md` and leaves its section 1 as it
was is refused, so that PLANNING.md §1's end of a unit is held. Whether the
new section 1 is true, nothing checks. brodo's `--commits` mode, which runs
the hook's checks on commits already made, was not taken; nothing in `rad`'s
gate calls it.

`selftest.py` gained two cases, a box ticked and a record added, each with
section 1 as it was; with the check made to return nothing, both failed. In a
scratch clone the same tick with section 1 rewritten, a record added with it,
and an edit to section 2 that ticks nothing each went through.

## Amendment, 2026-12-13: the advisories, and AWU 1016 split

**The human split AWU 1016 into four on 2026-12-13**, since its five checks
were not one unit (PLANNING.md §1): 1016 the advisories, 1019 `rss_guard.py`,
1020 `mutants.py`, 1021 `fuzz/` and T15's scratch directory.

AWU 1016 turned on `cargo deny`'s advisories as brodo has them: `deny.toml`'s
`[advisories]` holds an empty `ignore`, and the gate runs `cargo deny check`
whole. **The human chose that the gate fails when the database cannot be
fetched**, as brodo's does, rather than skipping the check offline. The 36
advisories that kept it off concerned the dependencies AWU 1008 deleted; the
crate has none, and the check passed.

Shown to fire: in a copy of the tree, a dependency on `smallvec` 1.6.0 failed
the check on RUSTSEC-2021-0003; with every proxy pointed at a closed port, the
check failed on the fetch.

## Amendment, 2026-12-13: the memory guard

AWU 1019 took brodo's `rss_guard.py` unchanged but for its text, and its gate
step: each test binary runs behind it, killed with its descendants past
`TEST_GUARD_MIB`, 2048, or `TEST_GUARD_CPU_SECONDS`, 1800, brodo's values set
in `project.py`; the step fails if the guard logged no binary. brodo's failure
when no test passed was left out, since `rad` has none until Phase 79 and
`tests.py` already holds a test deleted.

Shown to fire: a planted test growing by 64 MiB at a time was killed at 2178
MiB and failed the gate, its only failure. `selftest.py` gained brodo's case, a
process past 64 MiB killed with exit 137.

## Amendment, 2026-12-13: mutation testing

AWU 1020 added TESTING.md T11 and `mutants.py`. **The human chose on
2026-12-13 to take brodo's run cut to its core**: the run behind
`rss_guard.py` at 1 GiB, two jobs, opt-level 1 and a timeout twice the
unmutated suite's; the patient run of timeouts under 1800 s; the verdict on a
missed mutant, a timeout before any test failed, a baseline failed or built
otherwise, a run unguarded and a mutant listed but not reported; and the gate's
check that `.cargo/mutants.toml` holds only exclusions, each with its reason
and matching a mutant. Not taken: brodo's kinds of exclusion and the promise
each names (its ADR-0043), which rest on public items and documents `rad` does
not have, and its sharded reports (its ADR-0034), for a workflow `rad` does not
have. The report goes under `target/mutants/`, not brodo's `out/`, so that no
ignore rule is added. A list of no mutant fails before the run starts: the run
fails today, on the empty crate, and the gate's check passes with no mutant.
The gate needs `cargo-mutants`, and CI installs it.

Shown to fire: a planted `double` whose one test checked nothing left its four
mutants missed and failed the run; with the test checking `double(3)`, all four
were caught and it passed, each binary in the guard's log. An exclusion with a
reason that matched a mutant passed the check, and one with no reason, and one
matching nothing, each failed it. `selftest.py` gained the first, and failed
it when the check was made to pass everything.

## Amendment, 2026-12-13: the fuzzer and the scratch directory

AWU 1021 took brodo's fuzzer check into `workspace.py`, by crate, since
`rad`'s `UNTRUSTED_INPUT` lists crates: for each, `fuzz/Cargo.toml` exists, is
its own workspace, declares a target and depends on the crate by its path. The
list is empty, so the check holds nothing yet, and `fuzz/` is not created until
its first target, in Phase 79.

It took brodo's T15 as TESTING.md's T15 and its check into `source.py
--ignores`: no file but `TEST_SCRATCH` names `CARGO_TARGET_TMPDIR` or calls
`temp_dir(`. brodo's helper puts each test's directory under
`CARGO_TARGET_TMPDIR`, which cargo does not set for unit tests: in a binary's
unit test it was `None` at compile time and at run time (2026-12-13). **The
human chose to take the check alone**; `TEST_SCRATCH` names `src/scratch.rs`,
which does not exist, and where it puts a test's directory is ROADMAP.md §3's
question 6, answered before the first test that writes a file.

Shown to fire: with `rad` listed, `workspace.py` failed on `fuzz/Cargo.toml`
missing, on it with no `[workspace]`, with no dependency on `rad` and with no
target, and passed it whole; `source.py --ignores` failed on `temp_dir()` in
`main.rs` and passed it in `src/scratch.rs`. `selftest.py` gained the first and
the `main.rs` case, 28 in all, and failed each when its check was made to
return nothing.

## Amendment, 2026-12-13: SECURITY.md and the documents

AWU 1018 wrote `SECURITY.md`, after brodo's: a report goes through GitHub's
private vulnerability reporting, which **the human chose to switch on
themselves**, since it was off (`gh api`, 2026-12-13); `rad` has no sandbox
and no approval prompt; the threat is what the model reads directing it, as
ADR-0011's amendment names it, and the defence the container; and what is in
scope is `rad` doing less than it says.

`AGENTS.md`'s principle 4, which described `rad.json`'s permissions and the
WebAssembly host, now says that `rad` has no sandbox and points to
`SECURITY.md`; its list of rule files lost `.cargo/config.toml`, deleted in
AWU 1008, and Phase 74's "once created"; its table gained `CHANGELOG.md` and
`SECURITY.md`. `PLANNING.md` lost the deleted directories, `ARCHITECTURE-NEXT.md`
and `CONFIG.md`, and its two mentions of a WIT world. AUDITING.md's step table
and the gate's step lines were compared, 16 and 16 in the same order.

Not done here: cutting `PLANNING.md`'s procedural rules to what a check holds
or the human decides, which this record's Consequences leave unsettled row by
row; it is the retrospective's to propose.

## Amendment, 2026-12-13: Phase 78's retrospective

Three things went wrong in the phase in the same way: a check was seen to fail
without its failure being read. `selftest.py` judged a case by its exit code
alone, so a case failing for another reason, as a syntax error did in AWU 1011
and another check in AWU 1014, passed. A `sed` that matched nothing in AWU 1015
left a planted defect unmade, and the check's pass looked like a miss. And the
documents AWU 1008 restated still named what ADR-0011 deleted, in TESTING.md
§1, §5 and §6 and CODING.md L1, found by `grep`, not by any check.

The human took all four proposals:

- `selftest.py`'s cases each name text their output must hold with the defect;
  a case failing without it fails the selftest. Shown by planting a deleted name
  in the link case's defect: it failed for the deleted name, not the link.
- `documents.py` refuses a document of `project.py`'s `PRESENT_DOCUMENTS` that
  matches one of its `DELETED_NAMES`. It failed on WebAssembly, WIT,
  `modules/` and DAG planted in AUDITING.md, and passed `next/` and
  `src/models/x`. A selftest case, the 29th.
- `TESTING.md` §1, §5 and §6, which described the WebAssembly host, the DAG
  history and `tempfile`, describe the scripted fake provider and T15;
  `CODING.md` L1 and Rule 22 and T8 name no deleted directory.
- `TESTING.md` §2.1 asks that a planted defect be confirmed in the diff and the
  failure's message read. `selftest.py` holds its own cases to both; nothing
  holds the rest.

The refactoring cut ROADMAP.md §1, which had grown to a log of every unit,
back to a snapshot. Not proposed here: cutting `PLANNING.md`'s procedural
rules, which stays open.

## Amendment, 2026-12-13: Phase 78 accepted

The acceptance item asked that `selftest.py` show every check failing on its
defect. Measured against the scripts' failure messages, it did not: 13 checks
had no case — `documents.py`'s language, tense, record index, enforcer claims
and `CLAUDE.md`; `workspace.py`'s L1, lint inheritance, V1, Rule 11, Rule 19's
rustflags, the toolchain and V7; and `mutants.py`'s exclusion matching no
mutant. The human chose to add them. Each failed for its reason, 42 cases in
all; the V7 case, given the wrong tag, failed for another reason and the
selftest said so. `reset()` now deletes the tags a case makes.

Left outside the selftest, as its docstring said before, each shown to fire
once when written: `tests.py`, `pre-push`, `leak_input.py`, the commit hooks'
betterleaks calls, and the gate's steps that run cargo alone. The gate passed
on the clean tree at `d795e0c`, and Phase 78 was accepted on both.

## Amendment, 2026-12-13: where a test writes

ROADMAP.md §3's question 6 asked where the test scratch helper puts each
test's directory, since cargo sets no `CARGO_TARGET_TMPDIR` for the unit tests
in `src/`. Measured on 2026-12-13 in a scratch clone with toolchain 1.97.1: in
a binary's unit test, `CARGO_TARGET_TMPDIR` was unset at compile time and at
run time; the test binary was `<target>/debug/deps/<name>`, and with
`CARGO_TARGET_DIR` set it moved there while `CARGO_MANIFEST_DIR` did not; the
test's thread was named after it, its module path joined by `::`, with one
thread or many. Cargo's `CACHEDIR.TAG` was at the target directory's root,
moved or not, and not in a profile's directory.

The human chose the test binary over the manifest's directory and the
system's temporary directory: `src/scratch.rs` gives
`<target>/tmp/<crate>/<test>`, `<target>` three levels above the binary,
where cargo's `CARGO_TARGET_TMPDIR` would be. It is brodo's helper otherwise,
included by `#[path]` into each `tests.rs` that writes, since T1 allows
`#[cfg(test)]` only above `mod tests;`.

Shown: `tests::scratch_dir_is_the_tests_own` writes and reads a file and
holds the directory's name and its `<target>` by the `CACHEDIR.TAG` there; it
failed with the directory taken two levels above the binary, with one
directory shared by every test, and without the crate's name. T15's check
failed on `temp_dir(` in `src/tests.rs` and passed it in `src/scratch.rs`.

## Amendment, 2026-12-13: the test helpers declared once

brodo includes its scratch helper by `#[path]` into each integration test,
each a crate of its own. In `rad` the tests are one crate, and a file loaded
as a module twice fails `clippy::duplicate_mod`, found when AWU 1025's
second test file included it. `src/scratch.rs` and `src/fake.rs` are declared
once, by the library's `src/tests.rs`, and used by every test through
`crate::tests`; TESTING.md T15 says so.

## Amendment, 2026-12-13: a test's directory emptied

`src/scratch.rs` made a test's directory if missing and left what an earlier
run had written there. AWU 1026's tests found it: a run that broke
`transcript.json` made the next run's test of the same name fail before it
wrote anything. The helper now empties the directory when asked for it;
`scratch_dir_is_the_tests_own` asks twice and failed with the emptying taken
out.
