# Architecture decision records

Why a rule or the design is the way it is. The design itself is in
[ARCHITECTURE.md](../../ARCHITECTURE.md), what is open in
[ROADMAP.md](../../ROADMAP.md), and what needs a record is PLANNING.md §2.

## Writing one

- **One topic per record.** Before adding a record, check whether an existing
  one on the topic can be amended: add a dated `## Amendment` section and set
  its Status to `Amended`. A new record is for a new topic, or for reversing an
  old one.
- **Past tense**, under a page. If it needs more, the design belongs in
  `ARCHITECTURE.md`.
- A record is not deleted. A reversed one is marked `Superseded by ADR-NNNN`.
- **Numbers are never reused.** A retired record leaves its number occupied.

```
# ADR-NNNN: <the decision, as a statement>

- **Status**: Proposed | Accepted | Amended | Superseded by ADR-NNNN
- **Date**: YYYY-MM-DD

## Context
## Decision
## Consequences
```

A record is `Proposed` until the human accepts it.

## Index

| # | Decision | Status |
|---|---|---|
| [0001](0001-rationale-has-one-home.md) | A decision's rationale lives in a record here, and the documents link to it | Accepted |
| [0002](0002-no-exemption-for-rads-own-config.md) | `rad`'s own configuration directory has no exemption in the permission gate | Superseded by ADR-0011 |
| [0003](0003-lints-are-inherited-and-the-toolchain-is-pinned.md) | Lints are inherited from the workspace, and the toolchain is pinned | Accepted |
| [0004](0004-one-script-is-the-gate.md) | One script is the gate, and it says what it leaves out | Amended |
| [0005](0005-the-hooks-are-version-controlled-and-guarded.md) | The commit hooks are version controlled, and getting round them is guarded | Amended |
| [0006](0006-a-rule-may-not-name-an-enforcer-the-gate-does-not-run.md) | A rule may not name an enforcer the gate does not run | Accepted |
| [0007](0007-a-snapshot-copies-what-the-turn-names.md) | A snapshot copies what the turn names | Superseded by ADR-0011 |
| [0008](0008-one-version-raised-when-a-milestone-closes.md) | One version, raised when a milestone closes | Amended |
| [0009](0009-stage-9-is-accepted-on-what-the-host-keeps.md) | Stage 9 is accepted on what the host keeps, and the main loop has no stage | Superseded by ADR-0011 |
| [0010](0010-the-decisions-are-left-to-the-model.md) | The decisions are left to the model | Superseded by ADR-0011 |
| [0011](0011-rad-is-rewritten-as-one-binary.md) | `rad` is rewritten as one binary, without WebAssembly or a kernel | Amended |
| [0012](0012-the-rewrites-harness-is-brodos-cut-to-rad.md) | The rewrite's harness is brodo's, cut to what `rad` is | Amended |
| [0013](0013-where-freehand-has-decided-rad-follows.md) | Where Freehand has decided, `rad` follows | Amended |
| [0014](0014-rad-is-licensed-gpl-3-or-later.md) | `rad` is licensed GPL-3.0-or-later | Accepted |
