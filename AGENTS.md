# Governance

Where each thing is written down, and what outranks what. Read this first, every
session.

## Hierarchy of truth

```
1. The human's instruction in the session
   └── 2. Measurement: running the code, and the output of whatever it is compared with
        └── 3. This file
             └── 4. The phase documents, in the order work happens:
                    PLANNING.md → CODING.md → TESTING.md → AUDITING.md
                 and ARCHITECTURE.md, the design they are applied to
```

When an instruction conflicts with a rule here, say so before acting on it.

**Measurement outranks documentation.** A claim about the code is established by
running something, not by reading a document, a name or a comment. A claim about
anything outside the repository — a library, a format, a provider's API, a model's
behaviour — is established by its source or its output, never by recollection. A
document that disagrees with a measurement is corrected.

The phase documents state rules; `ARCHITECTURE.md` states the design. They do
not overlap. If a rule and the design seem to conflict, stop and ask the human.

**The code is being rewritten** ([ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md),
[ADR-0013](docs/adr/0013-where-freehand-has-decided-rad-follows.md)). Until
Phase 79 builds it, the design those records state is not the code, and
`ARCHITECTURE.md` describes only what exists.

## Which document answers what

| Document | Answers | Does **not** contain |
| :--- | :--- | :--- |
| [AGENTS.md](AGENTS.md) | Where is everything, and what outranks what? | Rules |
| [PLANNING.md](PLANNING.md) | How is work sized, started, stopped and decided, and what does an agent read? | Any specific plan |
| [CODING.md](CODING.md) | What must code satisfy, and where do files go? | Why the design is this shape |
| [TESTING.md](TESTING.md) | What must pass before a change lands, and how is a version numbered? | Test results |
| [AUDITING.md](AUDITING.md) | What is checked mechanically, and by what? | The rules being checked |
| [ARCHITECTURE.md](ARCHITECTURE.md) | What is the design **now**? | History, rules |
| [ROADMAP.md](ROADMAP.md) | Where is the work, what is next, what is open? | Rules, design |
| [CHANGELOG.md](CHANGELOG.md) | What did each version change, and what did it break? | Rules, plans |
| [SECURITY.md](SECURITY.md) | How is a vulnerability reported, and what does `rad` not protect against? | Rules, design |
| [README.md](README.md) | What is the project, and how is it built? | Rules, design |
| [docs/adr/](docs/adr/README.md) | Why is a rule or the design the way it is? | The present design |
| [docs/plans-archive.md](docs/plans-archive.md) | What did the completed phases do? | Anything still open |

`ARCHITECTURE.md` is about 530 lines, larger than every rule document combined.
Read the sections the work touches, never the file out of habit.

Claude Code loads this file at the start of a session only while no `CLAUDE.md`,
`.claude/CLAUDE.md` or `CLAUDE.local.md` exists, so the repository has none. A
subagent starts without this file: a task handed to one carries the rules it
needs.

## Writing rules

1. **One fact, one home.** Link to it instead of restating it. Where a decision's
   rationale goes is PLANNING.md §6.
2. **Present tense here and in `ARCHITECTURE.md`; past tense in `docs/adr/`.** A
   reversal is recorded in a decision record, not narrated in the design.
3. **A quoted figure carries its date or the command that derives it.** A number
   with no measurement behind it is worse than no number, because it reads as
   satisfied.
4. **A rule names what enforces it, or says "nothing".** An unchecked rule is a
   comment.
5. **One record, one topic**, amended rather than multiplied
   ([docs/adr/README.md](docs/adr/README.md)).
6. **English** for code, comments, documents and commit messages.
7. **Concise.** Say the rule and its reason; leave out history and alternatives,
   which belong in a record.

[`scripts/audit/documents.py`](scripts/audit/documents.py) checks rules 1
(links resolve), 2 (dated past tense in the two present-tense documents), 4 (a
rule names no enforcer the gate does not run — ADR-0006) and 6 (no document
written in another script), and the record index. The rest are held
by review. Rule 6 also covers code and comments, which the script does not: a
test whose subject is multibyte text needs the characters themselves.

## The gate

```bash
./scripts/audit/verify_compliance.sh   # must end "=== AUDIT PASSED ==="
```

It runs every mechanical check and then the tests. **Read its last line, not
its first.** **Run it unpiped**, with its output redirected to a file if it is
to be read afterwards: a pipeline's exit status is its last command's, so
`verify_compliance.sh | tail` reports 0 over `=== AUDIT FAILED ===`, and a
wrapper that does not exist (`timeout` on macOS) reports success without the
gate having run at all (ADR-0004). Enforced by **nothing**. [TESTING.md](TESTING.md) §4 is what must pass before a change
lands, and [AUDITING.md](AUDITING.md) has the step list and the four things the
gate deliberately leaves out.

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) defines no check of its
own: it installs what the gate needs and calls it. One job runs beside it,
`cargo test --workspace` on macOS, because a gate on one runner cannot give two
platforms (ADR-0004).

A CI pass is weaker than a local one by exactly three scans — the ones that use
the personal rules, which name a person and so cannot reach a runner. The gate
says so when it skips them (AUDITING.md §2).

The hooks are in [`scripts/hooks/`](scripts/hooks/) and are installed once per
clone (ADR-0005):

```bash
git config core.hooksPath scripts/hooks
```

The gate fails while that is not set, so a clone cannot commit unscanned without
the audit saying so.

## Changing the rules

A rule is anything that states or enforces one: the phase documents, the lint
levels in `Cargo.toml`, `rustfmt.toml`, `rust-toolchain.toml`, `deny.toml`,
`.betterleaks.toml`, `clippy.toml`, `.github/workflows/ci.yml`,
`.claude/settings.json`, and everything in `scripts/audit/` and
`scripts/hooks/`. An exclusion added to `.cargo/mutants.toml` needs the human's
approval too (TESTING.md T11).

1. **The human decides.** An agent proposes a change, tightening or loosening,
   and makes it only once the human approves it in the session.
2. **It is recorded** in the decision record on its topic, amended or new.
3. **It lands whole**, in one commit: the rule's text, its enforcement, the
   `AUDITING.md` table, and the record. The check is shown to fire by breaking
   the rule once (TESTING.md §2.1).
4. **Numbers are never reused.** A retired rule leaves a gap, and its record
   says why.

`scripts/hooks/commit-msg` refuses a commit that touches a rule file without
naming a record and staging one. Whether the human approved, **nothing** checks,
and nothing can.

## Principles

1. **Correctness is shown by a test that can fail.** Code is right when a check
   that would catch the defect passes, not when it looks right. `TESTING.md` §2
   is this principle worked out against the ways it has failed here.
2. **Reproducibility is a feature.** The same input and binary give the same
   output.
3. **Do not guess, and do not decide what is open.** An open question
   ([ROADMAP.md](ROADMAP.md) §3) is answered by a measurement and a record, not
   by an implementation that settles it in passing. When unsure, ask the human.
4. **`rad` has no sandbox and no approval prompt.** Its `bash` runs with the
   user's rights and whole environment, provider keys included (ADR-0011);
   the defence is the container it runs in ([SECURITY.md](SECURITY.md)). Do not
   rely on `rad` to catch a mistake.
5. **Smallest possible change.** Solve the problem in front of you, keep the
   modification localised, and add no mechanism the current unit does not need
   (PLANNING.md §4).

## Violation Protocol

See [AUDITING.md](AUDITING.md). Same rule for a failed audit and a detected
conflict: **stop, identify, remediate, re-audit, report.**
