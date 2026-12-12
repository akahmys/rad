# ADR-0009: Stage 9 is accepted on what the host keeps, and the main loop has no stage

- **Status**: Superseded by ADR-0011
- **Date**: 2026-10-20

## Context

`ROADMAP.md` section 3's question 5. `ARCHITECTURE-NEXT.md` §3.6 had the kernel
as the only scheduler: §3.6.7's scheduler loop "is `main`", and §3.6.4 drew
`ui-repl` suspended in `term-read-line` while other modules ran, which needs
§3.6.1's `async_support`. Stage 9 was to be accepted on "the Core that remains
is the kernel", and Phase 71 on that sentence.

Measured on 2026-10-20:

- The loop is the host's. `process_event_loop` is defined in
  `src/orchestrator/runner/events.rs` and called from `src/orchestrator/runner.rs`.
- Async is off. `grep -rn async_support src crates` finds nothing; the kernel's
  engine (`src/kernel/shared.rs`) turns on `epoch_interruption` and not async.
- No row of §9.3 lands either. AWU 954 deferred both: async to `net-open`, the
  first syscall that blocks, and the scheduler to stage 9. `net-open` landed
  without async — `llm-openai`'s reads are pumped from a thread of their own,
  because `llm.next` can block for about 15 seconds and the event-loop thread
  also handles aborts and drains posts (AWU 979's record, `bbf5cf2`). Stage 9's
  moves (AWU 985–990) moved the conversation and the terminal's output half,
  not the loop.
- Question 1 waits on the same answer: a module cannot ask the host a question
  mid-call, and it pointed at "stage 8" for §3.6.1's async.

## Decision

The human chose to restate stage 9's criterion to what the host keeps.

Stage 9 is accepted when the conversation and the terminal's output are
modules and `src/dag.rs` is folded into `src/kernel/`. The host keeps
`process_event_loop`, the REPL's input half and `load_session`. §3.6.1, §3.6.4
and §3.6.7 stay as the target, and `ARCHITECTURE-NEXT.md` §8 records the gap as
an open item with no stage. Phase 71 is accepted when `ext/` is empty and stage
9 holds as restated. Question 1 is re-pointed at that §8 item.

Rejected: adding a stage for §3.6.1's async and the loop moving into the
kernel. It would have kept stage 9's sentence true, at the cost of the largest
change the migration has — `async_support` makes every call on the engine
async, and dispatch would be rewritten around async delivery (AWU 954). Nothing
measured needed it except the REPL's input and question 1.

## Consequences

- Phase 71 closes on work already scoped: stage 8 and the fold of
  `src/dag.rs`.
- The kernel is not `main` when the migration's stages are done, and
  `ARCHITECTURE-NEXT.md` says so instead of implying it.
- Async and the loop moving have no stage. Whoever schedules them writes a new
  record, which amends or supersedes this one.
