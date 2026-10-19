# ADR-0001: A decision's rationale lives in a record here, and the documents link to it

- **Status**: Accepted
- **Date**: 2026-10-19

## Context

Phase 71 kept running into the same filing problem, recorded in what was then
`PLANS.md`: a decision's reasoning landed in up to four places at once — the
commit message, the plan file's per-AWU entry, a code comment, and a section of
`ARCHITECTURE-NEXT.md` — and each time the copy that turned out to be useful was
somewhere other than where it was written first. §3.4.4's limit had to be moved
next to the claim it limits. The lock-order invariant was a code comment and a
test before it became a rule a module author could find (§3.6.9). The
verification techniques sat in per-AWU prose until they went to `TESTING.md`.

None of that was a filing accident. There was no place whose job was "this
decision, why, and what was rejected", so the reasoning went wherever the work
happened to be.

The migration produced about a dozen entries in substance before any mechanism
existed to hold them: one policy hook inside `modules/mcp` rather than five at
the host; no syscall-level gate, and why watching syscalls defends nothing;
approach (C) for stage 8; decision (A) for stage 9; `dag` required with no
fallback, after four divergences; `block_path_patterns` dropped after being
measured dead; the WIT invariant, narrowed three times with the evidence each
time. Each has the same shape — the question, the options, what was measured,
what follows — and each is currently reconstructed by reading a commit message.

The plan file framed the decision as a condition: a fourth home for rationale
that removes none of the others would make this worse, not better, because that
is precisely how the plan file reached 2,488 lines. So the question to settle
was not whether records are useful but **whether they replace a place or add a
fifth one**.

## Decision

Records replace a place. Each document answers one question, and rationale is
not one of the questions any of the others answers:

| Where | Answers | Stops holding |
|---|---|---|
| `docs/adr/` | Why is a rule or the design the way it is? What was rejected? | — |
| `ARCHITECTURE.md` | What is the design **now**? | Why it is this shape, and what was considered instead. It links to the record. |
| `ROADMAP.md` | What is open, next, undecided? | A completed decision's reasoning. |
| A commit message | What does this change do, and what measurement shows it works? | The standing decision behind it, once that decision has a record. |
| A code comment | What limits this, right here? | Reasoning that applies beyond the lines it sits above. |

So `ARCHITECTURE.md` loses its rationale sections to records that it links to,
and this is what makes the mechanism a replacement rather than an addition. A
commit message keeps its measurements and negative controls — they are about
that change, not about a standing decision — and names the record when it acts
on one.

What needs a record is PLANNING.md §2. A change to a rule needs one by
`AGENTS.md`, and the `commit-msg` hook refuses a commit that touches a rule file
without naming and staging one.

The scope now is the harness. The pass that folds the existing design's
rationale out of `ARCHITECTURE.md`, `ARCHITECTURE-NEXT.md` and
`docs/plans-archive.md` into records stays queued where `ROADMAP.md` §4 puts
it — after the migration, because stages 8 and 9 still delete a good part of
what that rationale explains.

## Consequences

- `PLANNING.md` §6's routing table gains a row for records, and says what stops
  going into `ROADMAP.md` and `ARCHITECTURE.md` as a result.
- Rationale written before this record exists only in commit messages. It is not
  backfilled on principle: `ROADMAP.md` §4's documentation pass decides, entry
  by entry, which of it is still current enough to be worth a record. Of the 45
  AWUs in `docs/plans-archive.md`, 31 have no commit naming them, so for those
  the archive is the only copy and stays.
- A fifth home is now possible by mistake. Nothing checks that
  `ARCHITECTURE.md` has stopped carrying rationale; that is held by review.
