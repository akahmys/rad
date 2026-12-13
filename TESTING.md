# Testing

> **Phase: verification.** What must pass before a change lands. The mechanical
> checks are in [AUDITING.md](AUDITING.md); the rules for the code itself are in
> [CODING.md](CODING.md).

This document defines the testing strategy and standards for the `rad`
ecosystem. Section 2 is the part to read first: it is what the project learned
from tests that passed while the thing they checked was broken.

## 1. What is tested, and how

- **Unit tests** hold a module's logic, in the companion `tests.rs` beside it (T1).
- **End-to-end tests** run the loop against a scripted fake provider, which replays a
  committed script of responses, so that the same input gives the same output
  (ADR-0012). Tests also hold the model's tools to `bash` alone and the runtime prompt
  to a committed copy (ADR-0012). None exists until Phase 79 writes the loop.

---

## 2. Making a Test Mean Something

A test that passes proves nothing until you know it *can* fail. Every rule below
was learned by a test that passed while the thing it was meant to check was
broken.

### 2.1 Negative Controls Are Not Optional

**Before calling a check verification, break the thing it checks and watch it
fail.** A passing suite is consistent with the fix working, and equally
consistent with the test never reaching it.

When a change spans several sites, break them **one at a time**: if removing any
one of them fails the same set of tests, the sites are not separately covered.
Each site should have a test that is about *it*.

**Confirm the break went in, and read why the check failed.** A planted defect that
the edit never made, as a `sed` that matched nothing, leaves a pass that looks like a
check missing it; a check that fails for a reason other than the defect shows nothing
about the defect. Look at the diff before running the check, and at the failure's
message after. `selftest.py` holds its own cases to both; anything else, **nothing**.

### 2.2 An Unfired Probe and a Probe That Cannot Fire Look Identical

Instrumenting code to prove it is unreachable — a `panic!` on entry, a counter —
only means something once the same instrument has been shown to fire somewhere
that *is* reached. Otherwise "it never triggered" and "it could never trigger"
produce the same green suite.

### 2.3 Self-Consistency Is Not Verification

A component can agree with itself while disagreeing with everything else. A
module wrote its session file to a path the host cannot read, and every
module-side test passed, because the writes and the reads went through the same
wrong path. It surfaced only when a test read the file **the way the host reads
it**.

Where two implementations must agree, have the test cross the boundary between
them rather than staying on one side.

### 2.4 A Differential Is Only as Good as the Behaviour Its Input Provokes

Comparing two implementations on an input that reaches neither one's interesting
path proves they agree about nothing. A message-list comparison passed while one
side was missing a whole feature, because the fixture's tool call carried no
argument that would have triggered it.

Build the fixture from what the code has opinions about, then assert that the
fixture provoked them.

### 2.5 A Control Has to Discriminate

Confirming that a module shares the host's type by *adding a field* to that type
proves nothing — a struct built through `Default` still compiles. Renaming a
method the module actually calls fails its build, which is the control that
distinguishes sharing from coincidence.

Ask what your control would do if the property were false. If the answer is
"the same thing", it is not a control.

### 2.6 Run the Whole Suite, Not Just the Part You Changed

Tests that pass alone and fail together are the only way process-global state
shows up: an environment variable, a singleton, a shared file. Both have
happened here — `RAD_TEST_PORT` poisoning four unrelated tests, and a module
writing every test's conversation into one file in the repo.

Use `--no-fail-fast`. Fail-fast truncates the count and hides how much actually
ran.

### 2.7 Cover the Operations That Exist, Not the Ones You Thought Of

When routing calls through a new layer, enumerate the callers rather than
recalling them. Four separate write paths to the conversation graph were missed
across three consecutive units — each found by asking "what else writes this?"
rather than by a failing test.

### 2.8 Do Not Widen Visibility to Suit a Test

If a test wants a `pub(crate)` item, reach it the way production does, or put the
test in a companion file inside the crate. Making an item `pub` for a test
changes the API to fit the test rather than the other way round.

---

## 3. Rules

**Every rule names what enforces it, or says "nothing"** (AGENTS.md writing rule
4). A rule marked **nothing** is held by review.

| Rule | Requirement | Enforced by |
| :--- | :--- | :--- |
| **T1** | A test lives in a companion file — `src/<module>/tests.rs`, declared `#[cfg(test)] mod tests;` by its parent — or in `tests/` for an integration test. Never `#[cfg(test)]` anywhere else in a production file | [`source.py`](scripts/audit/source.py): a production file holds `#[cfg(test)]` only above `mod tests;`, and every `tests.rs` under `src/` is declared so |
| **T2** | A tolerance is never loosened, and a test never deleted or disabled, without a record (PLANNING.md section 2) | a test deleted or renamed: [`tests.py`](scripts/audit/tests.py) holds every test to its member's `test-list.txt`, and the `commit-msg` hook asks a record of a commit that removes a line from one; a tolerance loosened, **nothing**; review the diff of every test and tolerance |
| **T3** | A test is `#[ignore]`d only as `#[ignore = "needs …"]`, naming something the repository does not hold | [`source.py`](scripts/audit/source.py) `--ignores`, directly or under `cfg_attr`, however the attribute's lines break; that the repository lacks what it names, **nothing** |
| **T4** | A new test is shown to fail against the defect it guards: break the code, watch it fail, restore (section 2.1). The break is larger than any tolerance the test applies, or it cannot fail | **nothing**. It is the discipline section 2 exists for, and the only thing that can hold it is the unit's own record of having done it |
| **T5** | A tolerance is a named constant defined once, never a literal at the comparison, so T2's review reads one line | nothing |
| **T6** | A performance comparison takes the fastest of many runs of each variant, the variants run in turn, each from evicted caches and in a fresh process; it is run twice and states how far the runs agree | nothing. `rad` has no performance suite; the rule is here for when it has one |
| **T7** | Every crate that reads untrusted input (`UNTRUSTED_INPUT`) has a fuzz target in `fuzz/` for each way in which it reads it: the provider's stream, the history file, skill frontmatter and the configuration (ADR-0012) | [`workspace.py`](scripts/audit/workspace.py): for each crate listed, `fuzz/Cargo.toml` exists, is its own workspace, declares a target and depends on the crate; a target per way in, **nothing**. The list is empty until Phase 79's first parser, and `fuzz/` comes with its first target |
| **T15** | A test writes its files only under its own directory, which the helper in `TEST_SCRATCH` gives, so that tests run in parallel never share a file (ADR-0012) | [`source.py`](scripts/audit/source.py) `--ignores`: no file of any target but `TEST_SCRATCH` names `CARGO_TARGET_TMPDIR` or calls `temp_dir(`; a test writing by a path built otherwise, **nothing**. The helper puts each test's directory at `<target>/tmp/<crate>/<test>`, `<target>` found from the test binary and emptied when asked for (ADR-0012), and is declared once, by the crate root's `tests.rs`, for every test to use |
| **T8** | Every check runs with `--workspace`. Without it cargo selects only the root package and silently skips every other member's tests: 52 of 149 when this was found, before the rewrite | the gate and `ci.yml` both pass `--workspace`; that they keep doing so is **nothing** |
| **T11** | Before a milestone closes, every mutant cargo-mutants makes of the workspace is run, through `scripts/audit/mutants.py --run` and never without it: behind `rss_guard.py` at 1 GiB, two jobs, the tests built at opt-level 1 with debug assertions kept. It passes when the unmutated baseline passed so built, the guard logged each run, every mutant listed is reported, a list of none failing, no mutant is missed, and every timeout follows a failed test or, run again by `mutants.py --run --patient` under 1800 s, is caught. A missed mutant is killed by a new test (T4), or excluded in `.cargo/mutants.toml` with the human's approval under a comment saying why it is equivalent; the file holds those exclusions only (ADR-0012) | [`mutants.py`](scripts/audit/mutants.py) `--run`: the verdict above; in the gate, every exclusion has its reason and matches a mutant, and the file holds no setting; that the run is made and that an exclusion was approved, **nothing**; the milestone's checklist in ROADMAP.md lists the run |

---

## 4. Before a change lands

| Check | Requirement |
| :--- | :--- |
| `./scripts/audit/verify_compliance.sh` | ends `=== AUDIT PASSED ===`. It runs every mechanical check and then the tests, each test binary behind [`rss_guard.py`](scripts/audit/rss_guard.py), killed with its descendants past the memory and CPU time `project.py` sets, its doctests unguarded. Run it with no edit in flight |
| `ROADMAP.md` section 1 | overwritten (PLANNING.md section 1) |

The gate is the authority, and `.github/workflows/ci.yml` calls it rather than
defining steps of its own. A CI pass is weaker than a local one by three scans
and nothing else: the ones that use the personal rules, which name a person and
so cannot reach a runner. The gate prints that it skipped them.

Beside the gate, CI runs `cargo test --workspace` on macOS. `rad` spawns
processes through a pty, so a Linux-only pass is not evidence about macOS, and a
gate on one runner cannot give two platforms.

One thing the gate deliberately does not run: the fuzzer, since there is none
(AWU 1021).

### 4.1 Running the tests alone

```bash
cargo test --workspace --no-fail-fast
```

`--no-fail-fast` matters: fail-fast truncates the count and hides how much
actually ran (section 2.6).

### 4.2 Coverage

There is no coverage measurement today: no `tarpaulin`, `llvm-cov`, or `grcov`
is configured, and CI has no coverage step. Earlier revisions of this document
stated an 85% minimum and required coverage reports in CI; both described
tooling that does not exist, so neither could be enforced or even evaluated.

If coverage becomes a requirement, add the tooling first and state the
threshold afterwards — a number with no measurement behind it is worse than
no number, because it reads as satisfied.

---

## 5. Substitutes

No test calls a provider's service: the scripted fake provider stands in for one
(section 1). A substitute is added only where the real thing is a service outside the
machine.

## 6. Test data

A test's input is committed beside it, and a test writes files only under its own
directory (T15).

---

## 7. Versions

| Rule | Requirement | Enforced by |
| :--- | :--- | :--- |
| **V1** | The version is `0.MINOR.PATCH` while V5 has not decided 1.0, written once as `[workspace.package] version` in the root `Cargo.toml`; every member takes `version.workspace = true`, but a `DETACHED` one, which states its own (ADR-0008) | `scripts/audit/workspace.py` |
| **V2** | A version follows semantic versioning over what it promises: the command line and its options, `-p`'s output and exit codes, the configuration file's schema, the session directory's layout and the journal's schema, and where `AGENTS.md` and skills are looked for; the runtime prompt's text, the meter's wording and the model's behaviour promise nothing. Below 1.0 a MINOR may break a promise; from 1.0 only a MAJOR may. Closing a milestone that changes what a user gets raises MINOR, and one that changes nothing a user gets sets no version; a change that only fixes the last version, or changes the default prices or model names, raises PATCH. No version is set until Phase 79 closes as 0.11.0 (ADR-0008) | nothing |
| **V3** | `CHANGELOG.md` has a section per version, newest first, headed `## <version> (<date>)`, with the milestones it closed and every change that breaks a user; its newest is the version `Cargo.toml` states. A breaking change is added under `## Unreleased`, `### Breaking`, in the commit that makes it. The phase labels in `docs/plans-archive.md` are not releases (ADR-0008) | `scripts/audit/workspace.py`, for the newest version; the entries, **nothing** |
| **V4** | The commit that sets a version passes the gate and carries the tag `v` + the version. How a release is distributed is open (ADR-0008) | nothing. `git tag -l` (2026-12-13) lists `v0.0.0`, `v0.9.0` and `v0.10.0`, the last two each on the commit that set it, `v0.0.0` from before this rule |
| **V5** | 1.0 is the human's decision, recorded in a record | nothing |
| **V6** | The session directory's layout and the journal's schema carry a format version of their own, independent of the release, raised by any change to them. A release reads the format before its own and refuses older ones, naming them (ADR-0008) | nothing until Phase 79 writes them |
| **V7** | `rust-version` is raised only by a release raising MAJOR or MINOR, never PATCH (ADR-0008) | `scripts/audit/workspace.py`: a version whose PATCH is above 0 states the `rust-version` of the tag `vMAJOR.MINOR.0` |
| **V8** | From 1.0, the last release's tests of the command line, the configuration and the session format run against the current code (ADR-0008) | nothing before 1.0 |
