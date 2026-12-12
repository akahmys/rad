# Auditing

> **Phase: audit.** What is checked mechanically, and by what. The rules
> themselves are in [CODING.md](CODING.md) and [TESTING.md](TESTING.md).

One script runs everything, the tests last:
[`scripts/audit/verify_compliance.sh`](scripts/audit/verify_compliance.sh). It
must end `=== AUDIT PASSED ===`. **Read its last line, not its first.** It needs
`cargo`, `cargo-deny`, `cargo-mutants`, `betterleaks`, `python3` and `git`, and stops if one is
missing.

It unsets `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CLIPPY_CONF_DIR` and
`RUSTDOCFLAGS` so a user's environment cannot switch a lint off, and
`workspace.py` holds the repository's own cargo configuration to set no
`rustflags` at all.

The project's own settings — where a member may live, the layer order, the
application crates, the crates that read untrusted input, the targets, the
dependencies allowed to compile C, the allowed `rustflags` — are in
[`scripts/audit/project.py`](scripts/audit/project.py), read by the script and
by `workspace.py`.

## 1. The steps

Derive the list rather than trusting this table:

```bash
grep -E '^echo "\[' scripts/audit/verify_compliance.sh
```

| Step | Rules |
| :--- | :--- |
| Toolchain: `rust-version`, `rust-toolchain.toml` and the running `rustc` agree | — |
| [`workspace.py`](scripts/audit/workspace.py): members, lint inheritance, layer order, toolchain, `rustflags`, one version, `CHANGELOG.md`'s newest version, `rust-version` within a MINOR, a fuzz target for each crate reading untrusted input | 11, 19, 23, L1, V1, V3, V7, T7 |
| `cargo clippy --workspace --all-targets -- -D warnings`, with `[workspace.lints]` and `clippy.toml` | 1, 4, 6, 7, 9, 10, 16, 17, 18, 19 |
| Rule 2's clippy lints over the libraries and binaries, without their tests, through [`lint_filter.py`](scripts/audit/lint_filter.py) | 2 |
| [`source.py`](scripts/audit/source.py): file length, asserts, recursion, which lints an exception names, where tests live | 1, 2, 15, 19, T1 |
| [`source.py`](scripts/audit/source.py) `--errors`: untyped errors, errors filtered away | 8, 9 |
| `cargo fmt --all --check` | 10 |
| `cargo deny check`: licences, advisories, bans and sources | 13 |
| [`documents.py`](scripts/audit/documents.py): language, tense, links, the record index, enforcer claims, no `CLAUDE.md`, no name ADR-0011 deleted | AGENTS.md writing rules 1, 2, 4, 6 |
| `cargo doc --no-deps -D warnings` | 10 |
| `betterleaks` over the tree and the history, the personal rules, [`paths.py`](scripts/audit/paths.py) | 14 |
| [`source.py`](scripts/audit/source.py) `--ignores`: a test switched off names what it needs; only `TEST_SCRATCH` names the directory tests write in | T3, T15 |
| [`mutants.py`](scripts/audit/mutants.py): `.cargo/mutants.toml` holds exclusions only, each with its reason and matching a mutant | T11 |
| [`selftest.py`](scripts/audit/selftest.py): each script above and each hook's check, on a copy of the tree as it is and with the defect it exists to find, failing for that reason | TESTING.md T4 |
| [`tests.py`](scripts/audit/tests.py): every test the gate runs is in its member's `test-list.txt`, and every listed test exists; a failure ends the gate before the tests run | TESTING.md T2 |
| `cargo test --workspace --no-fail-fast`, each test binary behind [`rss_guard.py`](scripts/audit/rss_guard.py) under `TEST_GUARD_MIB` and `TEST_GUARD_CPU_SECONDS`, failing if the guard logged no binary | TESTING.md section 4 |

**What is not in it**, each with its reason and its entry in `ROADMAP.md`
section 4:

- The fuzzer — there is no target yet. `workspace.py` holds that each crate in
  `UNTRUSTED_INPUT` has one (TESTING.md T7).

**Two traps the script guards against.** A path in `clippy.toml` that resolves
to nothing is a warning `-D warnings` does not promote, so the ban silently does
nothing; the script fails on it. And a member without `[lints] workspace = true`
escapes every lint in the table; `workspace.py` fails on it.

**A step that finds nothing must be shown to find something.** After changing a
check, break the rule once and watch the step fail (TESTING.md T4). For a
script, the planted case goes into `selftest.py`, which tries every one in every
gate; for a step that calls cargo or betterleaks, the case is in the record of
the unit that added it.

## 2. Secrets, personal data, and paths outside the project

[`betterleaks`](.betterleaks.toml) runs in three places:

| Where | Reads |
| :--- | :--- |
| [`scripts/hooks/pre-commit`](scripts/hooks/pre-commit) | the staged change; also runs `paths.py` |
| [`scripts/hooks/commit-msg`](scripts/hooks/commit-msg) | the commit message, which `pre-commit` never sees; `commit_msg_check.py` also requires English, a record for a rule change or a line removed from a `test-list.txt`, and `ROADMAP.md` section 1 changed by a commit that adds a record or ticks a box |
| [`scripts/hooks/pre-push`](scripts/hooks/pre-push) | everything a push sends: each commit's files whole, through [`leak_input.py`](scripts/audit/leak_input.py) on standard input so that no path is skipped by name, its message, author and committer, and an annotated tag's object, with both rule sets; refuses an email that is not a `noreply` address, a dirty tree, and a commit the gate has not recorded a pass at; also runs `paths.py` |
| the gate | every tracked file, and the whole history; with the personal rules also every commit message and author. On a clean tree it records its pass at `target/gate-passed/<sha>` for `pre-push` |

The gate scans **tracked** files rather than the working tree. Rule 14 is about
what is committed, and `betterleaks dir .` also reads git-ignored files — here
`.claude/settings.local.json`, where Claude Code keeps per-machine permission
grants, which carry absolute home paths and can never be committed. Coverage is
whole between the three: tracked content in the gate, staged content in the
hook, what leaves the machine in `pre-push`, and the past in the history scan.
`git push --no-verify` by a human gets round `pre-push`; nothing stops it.

**Install the hooks once per clone**, and the gate checks that you have:

```bash
git config core.hooksPath scripts/hooks
```

**Getting round them.** The gate fails while `core.hooksPath` is not
`scripts/hooks`. In Claude Code, [`.claude/settings.json`](.claude/settings.json)
runs [`git_guard.py`](scripts/hooks/git_guard.py) before every tool call that
names a shell command, which blocks skipping the hooks, a change to
`core.hooksPath` or to git's configuration, a commit or a ref made by plumbing,
and every push but `main` and version tags to `origin` with no option. A command
written another way can pass the guard; the history scan is the backstop
(ADR-0005, ADR-0012).

**Everything fails closed, with one stated exception.** A missing `betterleaks`
stops the gate. A missing personal rules file stops it too — unless `CI` is set,
in which case the three scans that use those rules are skipped and the gate
prints both that it skipped them and that a CI pass is weaker by exactly those
and nothing else. The rules name a person, so they cannot be put in a runner's
environment to check that the name is not in the repository (ADR-0004's
amendment). The repository's own rules run either way, over tracked content and
over the whole history.

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) installs what the gate
needs and calls it, so CI defines no check of its own. The one job beside it
runs `cargo test --workspace` on macOS.

**`.betterleaks.toml` extends the default rules** (`[extend] useDefault = true`);
without that line the file's own rules would be the only ones. The gate fails
when fewer than 100 rules load. It adds rules for an Anthropic key, an AWS key
id, the owner's name and hostname, and an absolute path carrying a username.

**Personal data** — the owner's name — is matched by rules kept outside the
repository, because a committed rule naming a person leaks the name. The file is
`$PERSONAL_LEAKS`, or by default `~/.config/betterleaks/personal.toml`.

A relative path that leads outside the root is what a pattern cannot judge, so
[`paths.py`](scripts/audit/paths.py) resolves every parent-directory reference
against the file holding it.

This document is written without one on purpose: `paths.py` reads the text, not
the intent, and the first draft of this paragraph spelled the reference out and
failed the gate. A real outside path could hide in backticks just as easily, so
the check does not skip inline code — the document works around the check rather
than the other way round.

## 3. Licences and advisories (`cargo-deny`)

[`deny.toml`](deny.toml) is the one place the licence allow-list is written. The
gate runs all four checks, `licenses`, `advisories`, `bans` and `sources`. The
advisory database is fetched on every run, so the gate fails offline, which the
human chose over skipping the check (ADR-0012). An advisory is excepted only in
`deny.toml`'s `ignore`, with its reason.

An *unmatched license allowance* warning means no dependency uses that licence.

## 4. Violation Protocol

**If any check fails:**

1. **STOP** execution immediately.
2. **Identify** the breached rule.
3. **Remediate** the code or the plan.
4. **Re-audit** — run the gate again, whole.
5. **Report** the discrepancy and the fix to the human.

A failed audit and a detected conflict between documents get the same treatment.
Do not narrow a check to make it pass; that is a rule change, and
`AGENTS.md`'s "Changing the rules" says who decides it.
