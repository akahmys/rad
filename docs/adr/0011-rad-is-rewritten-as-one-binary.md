# ADR-0011: `rad` is rewritten as one binary, without WebAssembly or a kernel

- **Status**: Amended
- **Date**: 2026-12-12

## Context

`rad`'s defining design was that every policy — prompting, tool selection,
safety and context management — ran in sandboxed WebAssembly, behind a host
that held mechanism only. The extensions, the WIT worlds, the microkernel that
was replacing them (`ARCHITECTURE-NEXT.md`) and the permission mask all
existed so that policy could be swapped and contained.

ADR-0010 (2026-12-12) left the decisions to the model, after Freehand
(arXiv:2612.02442), and kept that structure. Reconsidered without the codebase,
the structure has nothing left to hold: no prompt rules, no tool selection, no
safety policy and no context policy remain to be swapped or contained. What a
harness still has to do is supply the model's means and measures.

Measured on 2026-12-12 with `wc -l` over the `.rs` files: about 28,400 lines —
`src/` 12,127, `modules/` 5,067, `ext/` 2,276, `crates/` and `models/` 1,439,
`tests/` 7,431. About 2,000 lines are useful as material: process-group
supervision (`src/sys.rs`, `src/process*`), the terminal's abort handling,
`modules/llm-openai`'s stream parsing and `modules/skills`' frontmatter
parsing. All of it is written against the WebAssembly RPC surface.

## Decision

ADR-0010's decisions carry over unchanged: frontier models are the target, the
policy it lists is discarded, and no comparison with the current policy is
run. What this record replaces is its list of what is kept.

`rad` is rewritten as one Rust binary in this repository. The old code is
deleted; the rules, the gate, the hooks, the records and the history stay.

The binary holds six parts:

1. **Providers**: OpenAI, Anthropic and any OpenAI-compatible endpoint,
   streaming, with the usage each response reports.
2. **`bash`**, the model's one tool. The model sets each command's timeout and
   may detach it; a detached job writes its output to a file whose path the
   model is given. Each command runs in its own process group, killed when
   `rad` exits.
3. **The history**, a JSONL file under `.rad/sessions/<id>/` that the model
   edits with `bash` and the loop rereads each turn. When it no longer fits the
   model's window, it is summarised; that is the one fallback.
4. **The meter**, appended after every turn: context size against the window,
   tokens with the cached share, cost from a price table whose defaults the binary holds and the
   configuration overrides, and
   elapsed time.
5. **Undo**: each turn commits the working tree to a separate `GIT_DIR`, so a
   turn can be undone without touching the user's own history. Nothing outside
   the working tree is undone.
6. **The interface**: a terminal UI with interrupt, undo, resume and model
   switching, and a headless `-p` mode.

The prompt describes the environment and states no rules. `AGENTS.md` and
project skills load only from folders the user has trusted. There is no sandbox
and no approval prompt. There is no MCP in the first version.

Rejected:

- **Migrating in place**, the course ADR-0010 kept. It ends with the kernel
  deleted either way, after the work of moving everything into it first.
- **A new repository.** It would keep none of the rules, the gate or the
  records, which outlive the code.
- **Keeping WebAssembly for extension.** The model extends itself with
  scripts, and skills and `AGENTS.md` are files.

## Consequences

- On acceptance, ADR-0002 (the permission gate), ADR-0007 (snapshots by named
  path), ADR-0009 (stage 9) and ADR-0010 are marked `Superseded by ADR-0011`.
  ADR-0001, 0003, 0004, 0005, 0006 and 0008 stand.
- `ROADMAP.md`'s Phases 71, 72 and 77 lose their subject and are replaced by
  the rewrite's milestone. Phase 75's site counts are counts of deleted code;
  its rules still apply, and are held from the new code's first line instead of
  fixed afterwards. Phase 73, Windows support, stays.
- `ARCHITECTURE.md`, `ARCHITECTURE-NEXT.md`, `CONFIG.md`, `EXTENSIONS.md` and
  `README.md` are rewritten. `ARCHITECTURE-NEXT.md` is deleted rather than
  merged, and the document check's exemption for it goes with it.
- `rad` does not work between the old code's deletion and the new loop's first
  turn.
- MCP and every other tool reach the model only as commands it can run.

## Amendment, 2026-12-12

**Undo of the working tree was dropped.** Reviewing the design the same day
found that a separate `GIT_DIR` committed each turn had to follow the ignore
rules or repeat what Phase 76 measured — snapshots that had taken the volume
from 358 Gi free to 289 Gi — and that the history, under the git-ignored
`.rad/`, would not be undone with the files. It also found no rule for a history
file the model had made unreadable.

The human decided:

- **There is no undo of files.** Git is the user's and the model's means of
  going back; work outside a repository, or not committed, cannot be restored by
  `rad`. Part 5 of the decision above is withdrawn, and the interface has no
  undo.
- **The history is copied after every turn**, under its session's directory.
  A copy is what the interface's rewind restores: the conversation goes back,
  the files do not.
- **A history file that no longer reads is replaced by the last copy**, and
  both the model and the user are told what failed to read and which turn it
  was restored to.

- **`bash` gets the whole environment, `rad`'s own provider keys included**,
  as Freehand's does. Removing them was rejected: with no sandbox the model
  reads whatever the user can, other credentials share the environment, a key
  kept in a file is one `cat` away, and the model could no longer run `rad -p`
  itself. `SECURITY.md` names the threat instead — content the model reads
  directing it to send credentials away — and the container as the defence.

- **Windows is supported through WSL2**, where `rad` is the Linux build and
  `bash` and process groups are Linux's. A native Windows build is not
  planned; Phase 73 is restated to this.

The harness rereads the history before it appends a command's result, since the
command may itself have edited the file.

## Amendment, 2026-12-12 (second)

[ADR-0013](0013-where-freehand-has-decided-rad-follows.md) made Freehand the
reference where it has decided. Against it, this record's design changes in
five places: undo of files returns, as Freehand does it; MCP returns, through
`bash`; sessions live under `~/.rad/`; there is no project configuration; and
the interface gains Freehand's web, desktop and ACP fronts after the terminal.
The first amendment's whole environment and WSL2 stand. Its history copies and
recovery are replaced by Freehand's last-good copy, journal and trace, and
rewind becomes a fork (ADR-0013's amendment).

## Amendment, 2026-12-13: detaching

Part 2's detaching of a job and killing of every command at exit were
replaced by Freehand's way, in which neither happens: see
[ADR-0013](0013-where-freehand-has-decided-rad-follows.md)'s 2026-12-13
amendment.


## Amendment, 2026-12-13: a library and its binary, and the first dependency

AWU 1024 began the code. Code that only tests use is dead in the binary's
build, which `-D warnings` fails and Rule 19 lets no `#[expect]` excuse. The
human chose that the package hold a library, `src/lib.rs`, with what is built
as its public items, and the binary that runs it: one binary is still what is
shipped. The human approved `serde_json` as the first external dependency
(CODING.md Rule 20), declared in `[workspace.dependencies]`; its tree is
`itoa`, `memchr`, `serde_core` and `zmij`, and `cargo deny check` passed.
Rule 20's enforcer cell lost its count of the deleted code's dependencies.

The transcript is a list of JSON items in the provider's own format, the
human's choice, as Freehand keeps it (ADR-0013): `responses` is the first
format, after Freehand's `Responses` provider; `provider` is the trait a
service implements; `turn` is the loop, which answers a tool it does not have
`unknown tool <name>` as Freehand does, and stops at `max_calls`. The tests
run it against `src/fake.rs`, the scripted fake provider ADR-0012 names,
included by `#[path]` as the scratch helper is.

Shown: the end-to-end test failed with its script's reply text changed by one
character and with a message's id changed; the others failed with the
reasoning filter inverted, the unknown tool's text changed, and the loop
never ending on a reply. `tests.py` failed on the first `src/lib.rs`: its
member names were shadowed by a test list in the one path a library takes,
never run before; renaming the inner variable fixed it, and the scratch test's
line moved from `bin rad` to `lib rad`.

## Amendment, 2026-12-13: `bash`, and killing a process group

AWU 1025 built `bash` as Freehand's `tool_bash`. The standard library has no
`killpg`, and calling it directly needs `unsafe`, which Rule 4 forbids; the
human approved `rustix` (CODING.md Rule 20), whose `kill_process_group` is
safe to call. Its tree on this machine is `bitflags`, `errno` and `libc`, none
of which compiles C; `cargo deny check` passed.

One departure from Freehand, in mechanism only: Freehand starts each command
in a session of its own (`start_new_session`); `rad` starts it in a process
group of its own (`process_group(0)`), since making a session needs `unsafe`
too. What the session gave is kept: the group is killed whole, and with stdin
closed and the group not in the terminal's foreground, a Ctrl-C at the
terminal does not reach the command.

Shown: a command past its timeout returned within four seconds with a
background child gone, and failed with only the group's leader killed and
with no group of its own; the default timeout, an interrupt, the exit code and
a signal's negated code, the refusals, the middle cut, and the read of an
output past 4,000,000 bytes each failed on a planted defect. That last path
had no test until a planted defect panicked on its subtraction, now
saturating.

## Amendment, 2026-12-13: the transcript and its last-good copy

AWU 1026 built the history's first layer after Freehand's `save_transcript`,
`load_transcript_if_edited`, `load_state` and the revert in `run_turn`: the
same files, the same `{"items": [...]}` form, a bare list read too, the
copy taken only from a save the service accepted with no edit waiting.

One departure, in mechanism only: Freehand notices an edit by the file's
SHA-256 differing from that of its last write; `rad` keeps the bytes last
written and compares them, the same test without a hash or a dependency.

Shown: an unreadable transcript opened from its copy, and failed with the
transcript read in place of the copy; an edit kept the round's items after
it, was not taken up twice, moved the copy only once accepted and was
replaced by the copy when rejected, each failing on a planted defect. The
loop does not call the layer yet: its notes to the model and the revert on a
rejection belong with the next layer's unit.

## Amendment, 2026-12-13: the loop keeps the transcript

AWU 1027 gave `run_turn` Freehand's handling of the transcript: an edit taken
up before each call and after the tools, with Freehand's notes as developer
messages; the transcript saved after each response; an edit the service
rejects replaced by the last-good copy, with Freehand's note, and the call
made again.

Freehand recognises a rejected edit by HTTP 400, by a 422 whose message names
an input item's content, and by a validation error inside an HTTP 200 stream.
`rad` recognises only the first: the other two need the error's code and its
message parsed from the body, which belong with the real provider. Freehand
queues its notes and joins them into one; `rad` appends each at once, the same
while one note at most falls between two calls, as now.

Shown: a rejected edit reverted with its note failed with the revert taken
out; a rejection with no edit waiting ending the turn, an edit made through
`bash` mid-turn, an unreadable edit, and an accepted edit becoming the copy
each failed on a planted defect. The last had no test until a planted
defect, the acceptance not recorded, passed every other.

## Amendment, 2026-12-13: the journal

AWU 1028 built the history's third layer after Freehand's `journal`:
`log/journal.jsonl`, one JSON object appended per event with `ts`, `turn` and
`kind`, for the events `rad` has — `model_call`, `assistant`, `tool_call`,
`tool_result`, `tool_error`, `transcript_edit`, `transcript_revert` and
`interrupt` — each with Freehand's fields that `rad` has the values for.
`model_call` carries only the response's status, and `transcript_edit` only
`when` and the item counts, until the meter gives tokens and cost; `user` waits
for the interface that takes the person's messages. A journal write that
fails ends the turn, as it raises in Freehand.

Three differences, none in what the file says: a line's keys are in
alphabetical order, since `serde_json`'s map is ordered so without its
`preserve_order` feature, where Freehand writes `ts`, `turn`, `kind` first; a
tool call's `args` is the arguments text the model sent, where Freehand
writes the parsed object again; `bash`'s result is now `Ran::Finished` with
the values the journal records, and a refusal `Ran::Refused`.

Shown: the journal of two turns in order, numbered by model call, failed with
the file truncated in place of appended to; the timestamp, the reply's
record, a tool call's number, `bash`'s fields, the revert's and the
interrupt's records each failed on a planted defect. An edit's fields had no
test until a planted defect in them passed every other.

The journal's test took `src/turn/tests.rs` past Rule 1's 300 lines, which
the gate refused. Taking up and reverting an edit moved to `src/turn/edit.rs`,
and AWU 1027's four tests of it to `src/turn/edit/tests.rs` with their
scripts: the same tests, renamed `turn::edit::tests::...` in `test-list.txt`,
and the revert test failed again with the revert taken out.

## Amendment, 2026-12-13: the call trace, and `sha2`

AWU 1029 built the history's fourth layer after Freehand's `calltrace.py`
(ADR-0013's amendment of the same date). The trace keys each value by its
SHA-256, which the standard library lacks; the human approved `sha2`
(CODING.md Rule 20) over writing SHA-256 in `rad` or keying by something
else. Without its default features its tree is `cfg-if`, `cpufeatures`,
`digest` and theirs, none of which compiles C; `cargo deny check` passed.
The human also chose to build the trace before the real provider, its
request frame holding only the items until that provider gives the rest.

What is Freehand's: the two files, their lines' fields, the place beside the
session, a value stored once, a request as the items kept and added, the
edit's keys, the outcome's fields that `rad` has, and continuing a trace
opened again. What is not, and why:

- A value's key is the SHA-256 of `serde_json`'s compact JSON, whose keys are
  in alphabetical order; Freehand keeps a value's key order. The same item
  may so have another key in each, which matters only to a reader of both.
- A request's `sha` is of that JSON of the body; Freehand's is of the bytes
  sent over HTTP. With a real provider they are to be the same bytes.
- No `cache_points` (Claude), no notes (a reasoning summary, a refusal) and no
  reader in production: nothing in `rad` makes or reads them yet. A revert is
  not traced, as in Freehand.

Shown: a request rebuilt from the trace matched its SHA-256 and failed with
the kept prefix counted one too many; counted one too few, the rebuild still
matches, since the list is the same, and the counts' own check fails. Storing
a value once, the frame's hole, an edit's keys, continuing a trace, its place,
the loop's edit and both outcomes each failed on a planted defect. Three of
those passed every test at first — continuing past a shortened list, the
loop's edit, and an output stored whole — until the tests checked them.

## Amendment, 2026-12-13: the meter

AWU 1030 built the meter after Freehand's `account`, `status_line` and
`base_model`: each response's tokens counted, priced at the plain, cached and
cache-write rates, at the long rates past the model's threshold, or the
service's reported cost taken; the status line, in Freehand's words, a note
after each response the person did not interrupt; a turn stopped once the
cost reaches `max_cost_usd`, a cap of 0 being none, as Freehand's falsy
setting. The price table is Freehand's 52 entries, written into
`src/meter/prices.rs` by a script from its source, and compared with it by
a second script: the same models, rates, thresholds and order (Freehand is
MIT licensed, ADR-0014). The table stands before the two functions that
build its rows, since `source.py` counts every line after a function as its
body and took the rows for a recursive call.

What waits, and why: the settings are passed in until `config.json` exists;
the totals are not written to `.state/meta.json`, so a restart counts from
nothing, until the unit that keeps the session's state; prices synced into
`models.json` by `freehand models --sync` are not read. The journal's
`model_call` gained the tokens, the cost rounded to six places, the model and
the response's `incomplete_details`, but not Freehand's request number or
latency, which the trace holds. Python rounds half to even and Rust half away
from zero, which can differ in the last place of a rounded cost.

Shown: a call of 300,000 input tokens priced at the long rates and the turn
stopped before its next call failed with the threshold ignored and with the
cap unchecked; the cache's rates, an unknown price, the reported cost, the
cap's value and its 0, the last context, the status line's switch and a
table entry each failed on a planted defect.

The loop's tests outgrew `src/turn/tests.rs`; their session and readers moved
to `src/fixture.rs`, declared once by `src/tests.rs` beside the fake
provider, as ADR-0012's amendment on the test helpers has it.
