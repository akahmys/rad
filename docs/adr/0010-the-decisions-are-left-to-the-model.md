# ADR-0010: The decisions are left to the model

- **Status**: Superseded by ADR-0011
- **Date**: 2026-12-12

## Context

Microsoft Research published Freehand in December 2026 (arXiv:2612.02442,
`github.com/microsoft/FreeHand`, MIT). It gives the model a descriptive prompt
of about 200 words, one `bash` tool whose timeout the model sets per command, a
conversation history the model edits itself, and a per-turn meter of context
size, tokens, cost and elapsed time. Compaction is off by default and runs only
when the history no longer fits the window. It has no sandbox and no approval
prompt. Its authors report a higher score at lower cost than the first-party
harnesses in all 11 frontier-model settings, and a lower score with every
lower-tier model they tried. Those numbers are the authors' own and were not
reproduced here.

`rad`'s mechanism already matches that shape: the host has no tools, no
prompts and no model-specific code. Its policy does not. Measured on 2026-12-12
by reading the code, the policy that decides on the model's behalf is:

- history windowing by message count and character budget (`modules/context`,
  and `ext/rad-orchestrator/src/llm.rs` with 30 and 50 message defaults);
- tool output cut at 2000 characters (`ext/rad-orchestrator/src/orchestrator.rs`);
- a harness-written digest of recent work, up to 30 items, appended to the
  system prompt (`digest.rs` in both `modules/agent-loop` and the extension);
- the L3 context backoff (`context_recovery.rs`, `MAX_CONTEXT_RETRIES`);
- the tool-failure circuit breaker (`ext/rad-orchestrator`, `modules/mcp/src/tool.rs`);
- the `policy` module's blocklist, asked by `modules/mcp/src/gate.rs`, and
  human approval (`hitl_enabled`);
- fixed process timeouts (`process_silent_timeout_ms`, `TimeoutPolicy`);
- a role-play prompt, "You are an expert coding assistant…", in place of a
  description of the environment.

## Decision

The human decided that `rad` adopts Freehand's principle: what the agent does
is the model's decision, and policy that decides for it is discarded rather
than kept behind a setting.

Discarded: every item in the list above, except that one last-resort fallback
stays for a history that no longer fits the window — the L3 backoff becomes
that fallback rather than a second mechanism beside it (PLANNING.md §2, item 4).

Added: a runtime prompt that describes the environment and states no rules; a
`bash` tool whose timeout and detachment the model chooses; a history the model
can prune itself; and a meter after every turn.

The target is frontier models, as Freehand's is. A lower-tier or local model
is not something the defaults are shaped for.

Safety is Freehand's: no sandbox and no approval prompt, so the model's
commands run with the user's permissions and nothing asks first. What remains
is Freehand's one guard against untrusted repository content — `AGENTS.md` and
project skills load only from folders the user has trusted.

Kept, because none of it decides for the model: the kernel and its modules, the
DAG, snapshots and rollback, process-group cleanup, MCP, skills, and the
permission mask over modules.

Rejected: measuring the current policy against this one before deciding. The
human accepted the decision on Freehand's published results.

## Consequences

- Part of what stage 8 was to carry into `modules/agent-loop` is deleted
  instead: the circuit breaker in `runner/done.rs`, and with it the extension's
  `context_recovery.rs` and `digest.rs`, and the module's own digest.
- `rad` has no approval prompt. As `AGENTS.md` principle 4 already says, the
  boundary is outside `rad`: a container or VM for untrusted work.
- Freehand's own results put lower-tier models below the harnesses that keep
  these presets, by 5 to 7 points on Terminal-Bench 4. `rad`'s example
  configuration points at a local endpoint; that case is given up, and nothing
  measures by how much.
- The decision rests on numbers nobody here reproduced. If `rad` does worse
  after it, nothing will show it unless a measurement is run then.
- Open, and each answered by a record before its unit starts (PLANNING.md
  §2): the form of the `bash` tool (on `spawn`, or a one-tool MCP server), and
  how the model edits a history that is a DAG rather than a file.
