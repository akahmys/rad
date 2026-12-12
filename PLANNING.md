# Planning

> **Phase: planning.** How work is sized, started, stopped and decided, and what
> an agent reads while doing it. The rules for the code itself are in
> [CODING.md](CODING.md).

## 1. A unit of work

Work is decomposed into Atomic Work Units. An AWU satisfies all of:

- **One measurable Definition of Done.** Exactly one, and it is a thing that can
  be run or read, not a feeling that the work is finished.
- **Tight scope.** Ideally under three files touched, and never a mass refactor
  bundled with a behaviour change.
- **Context fit.** If it needs more than about ten files loaded to carry out, it
  is two units.

1. **Start** by reading [ROADMAP.md](ROADMAP.md) §1. `AGENTS.md` is already
   loaded.
2. **End** by overwriting ROADMAP.md §1 — what was done, the next step, and
   every unresolved problem — and ticking the milestone's checklist in §2. It is
   a snapshot, not a log; history is in git. A commit that adds a record or
   ticks a box and leaves §1 as it was is refused by
   [`commit_msg_check.py`](scripts/hooks/commit_msg_check.py); whether §1 says
   what is true, **nothing**.
3. **Nothing open is ever deleted.** Not an unstarted AWU, not a roadmap entry,
   not a carried-forward item. A completed unit is a different matter: its
   record is its commit message (§6).
4. **Stop when stuck.** After three attempts that fail to explain a failure or a
   mismatch, stop. Record in ROADMAP.md §1 what fails, where, by how much, what
   was tried, and the hypothesis. Do not loosen the tolerance or the test.

**Planning layers.** ROADMAP.md §2 holds milestones with minimal text. The next
three to five AWUs are written out with their scope and DoD; a later milestone
is expanded into AWUs only when the current one is nearing completion.

## 2. What needs a record

A decision record ([docs/adr/README.md](docs/adr/README.md)) is written, and
accepted by the human, before any of these:

1. **A change to the design** ([ARCHITECTURE.md](ARCHITECTURE.md)).
2. **Answering an open question** (ROADMAP.md §3). Only a measurement answers
   one; an implementation that settles it in passing is a defect.
3. **An exception** that a rule in CODING.md or TESTING.md says needs one.
4. **A second mechanism for a purpose one already serves.** The record removes
   one of them.
5. **A change to a rule** (AGENTS.md, "Changing the rules").

## 3. Spikes

A spike is a throwaway prototype that answers an open question by measurement.
It is run only when the human asks, lives outside the workspace members, and is
never imported by `src/`, `modules/`, `crates/` or `models/`. Its deliverables
are a measurement report and the record built on it.

## 4. Keeping it small

**Clarity and maintainability over complexity.**

- **Favour simplicity.** Choose the simplest implementation that satisfies the
  DoD. Avoid abstractions nothing yet needs.
- **No speculation.** Implement only what the current AWU requires: no extra
  traits, no unused generics, no `TODO` placeholders, no future-proofing that
  costs complexity now.
- **Minimal footprint.** Smallest possible change, kept localised. No collateral
  refactoring of unrelated code or styles.
- **Before adding** a decision, a type or a mechanism, look for an existing one
  it can join. No two mechanisms serve one purpose (§2, item 4).

## 5. `ROADMAP.md` structure

Five sections, in this order. §1 is overwritten at the end of every unit of
work; the rest change when the work does.

| Section | Holds |
|---|---|
| 1. Status | What is done, what is next, and every unresolved problem. A snapshot, not a log. |
| 2. Milestones | The open phases, each with its checklist and what it is accepted on. |
| 3. Open questions and spikes | Each question, and what would answer it. |
| 4. Administrative items still open | Carried-forward items, deferred decisions, unresolved flakes, queued passes. |
| 5. Releases | Each version with its date and what set it. |

A completed phase's checklist and its AWU index move to
`docs/plans-archive.md`.

## 6. Where rationale goes

`ROADMAP.md` is read at the start of a session to answer "where are we and what
is open". Everything else has a better home, and putting it there makes that
question harder to answer.

| What | Where | Not |
|---|---|---|
| Why a rule or the design is the way it is, and what was rejected | `docs/adr/` (ADR-0001) | `ARCHITECTURE.md`, which links to the record instead |
| What a completed unit did, measured, and rejected along the way | Its commit message, in full — `git show <hash>` is one command | `ROADMAP.md`; a one-line index row in `docs/plans-archive.md` points at the hash |
| A reusable verification technique | `TESTING.md` §2 | A per-unit narrative, where nobody reads it again |
| A design decision or an invariant | `ARCHITECTURE.md` / `ARCHITECTURE-NEXT.md`, with a link to the record it rests on | — |
| A configuration change | `CONFIG.md` | — |
| A limit or a caveat | Next to the thing it limits: a code comment, or the section making the claim | — |
| The roadmap, the unit in progress, what is carried forward, what is undecided, and any measurement the next session would otherwise re-derive | `ROADMAP.md` | — |

When `ROADMAP.md` passes a few hundred lines, that is the signal it has absorbed
something belonging elsewhere. A completed phase moves to
`docs/plans-archive.md` whole — those entries are how the current design was
arrived at, and summarising them would lose exactly the part that is not
derivable from the code.

## 7. Retrospective and refactoring

A unit of work that looks back, then tidies up, held before a milestone closes
and whenever a unit leaves duplication behind.

1. **The retrospective** sets what happened since the last one against the
   rules: every claim a measurement later corrected, every check found passing
   without checking, every procedure that had to be redone. Each becomes a
   proposal for a rule, a check or a procedure, and the human decides it
   (AGENTS.md, "Changing the rules"). What is decided lands in the record on its
   topic; the rest is not written down, since history is in git.
2. **Refactoring changes no behaviour.** Tests are not changed (TESTING.md T2)
   and the gate passes before and after. A change that alters an output is not
   refactoring and is planned as its own unit.

Enforced by **nothing**; each milestone's checklist in ROADMAP.md lists it.

## 8. Writing a plan for a structural change

Before a structural change, state:

1. **The goal**, and what outcome counts as reaching it.
2. **What needs a decision** (§2), as a question for the human.
3. **The changes**, by crate or module, marked `[NEW]`, `[MODIFY]` or
   `[DELETE]`.
4. **The check that would fail if the change were wrong.** A verification plan
   that cannot fail is a list of commands.

If implementation then reveals a design flaw or scope creep: **stop**, describe
the discrepancy and the change the plan needs, and **wait for the human's
approval**. Once approved, update ROADMAP.md §1 and the milestone's checklist;
the reason for the revision goes in the commit message of the unit that revised
it.

Decisions go to `docs/adr/`, sequencing to ROADMAP.md. There is no standing plan
file.

## 9. Finding out how something works

Never guess at an implementation, a schema, a WIT world, an API, or a library's
behaviour.

1. **Run something.** Names, doc comments and documents are claims about the
   code.
2. **Read the source** of a library or a reference before relying on or
   describing it, and cite the file and version. Memory is not a source.
3. **Say where you looked.** A search feels exhaustive from inside its own
   boundary.
4. **Make a search find something before trusting that it finds nothing.** A
   wrong pattern and an absent thing look the same.
5. **Read whole definitions**: structs, enums and traits entire, and what
   `lib.rs` exports and `Cargo.toml` declares.
6. **Look up, never recall, anything outside the repository** — a release, a
   crate version, a model name, a file's header — **and compute any figure** (a
   size, a count, a magnitude) before writing it.
7. **Compare results as numbers** (by bits, or within a stated tolerance), never
   as text: how a number is printed differs between languages and formats.

## 10. Tools and context

Reasoning capacity is the scarce resource; noise in the context window spends
it.

- **On-demand loading.** Read only the files the current phase needs. Never load
  the repository, and never load `ARCHITECTURE.md` whole — it is about 530 lines
  and the work touches a section of it.
- **Incremental edits.** Prefer a content-addressed edit, which locates its
  target by surrounding text rather than by line number, over rewriting a file.
- **Minimal verbosity.** Avoid high-output commands (`ls -R`, an unfiltered
  recursive grep). Use targeted filters.
- **Context hygiene.** Prune logs and redundant error output once they have been
  read.
- **Prefer `core-utilities-mcp`** over a raw shell command for what it covers —
  file management, process control — for its structured output and its error
  handling.
