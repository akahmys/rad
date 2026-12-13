# ADR-0013: Where Freehand has decided, `rad` follows

- **Status**: Amended
- **Date**: 2026-12-12

## Context

ADR-0010 and ADR-0011 took Freehand's principle and then designed `rad`'s
parts from it. Freehand's own documentation was read afterwards, on
2026-12-12 — `docs/usage.md`, `docs/config.md`, `docs/security.md` and
`docs/container.md` on the `main` branch of `github.com/microsoft/FreeHand` —
and it had decided several of those parts differently:

- **Undo of files.** It snapshots the working directory before each user
  message into a private repository per folder under `~/.freehand/snapshots/`,
  reading a git repository's own objects and writing nothing to it, and skips
  files `.gitignore` matches, files over 1 MB, and cache and dependency
  folders; undo is off in the home directory. ADR-0011's amendment had dropped
  undo for the disk use Phase 76 measured, which those exclusions answer.
- **MCP** is reached through `bash`, by `freehand mcp tools` and
  `freehand mcp call`, not given to the model as tools.
- **Sessions** live in `~/.freehand/sessions/<id>/`, outside the project.
- **There is no project configuration**: a repository cannot change settings.
- **`bash`** has a default timeout, 120 s, used when the model gives none, and
  a `tool_output_max_chars` setting whose behaviour the documents do not state.
- **The environment** is passed whole by default, and `shell_environment_policy`
  can exclude variables such as `*KEY*`, `*SECRET*` and `*TOKEN*`.
- It also has hooks around each command, caps on turns and cost, a reminder
  after five responses with no text, forking and HTML export of a session, a
  web interface, a desktop app and an ACP server.

## Decision

The human decided that `rad` follows Freehand: where Freehand has made a
choice, `rad` makes the same one, and a departure needs a record that names it.
Freehand's documentation, and its source where the documentation is silent,
is the reference; neither is recalled.

What that changes:

- **Undo of files returns**, as Freehand does it, with its exclusions. ADR-0011's
  2026-12-12 amendment withdrawing it is reversed.
- **MCP returns**, reached through `bash` by `rad mcp` subcommands.
- **Sessions and undo snapshots live under `~/.rad/`**, not in the project.
- **There is no project configuration.**
- **`bash`** takes a default timeout and an output setting as Freehand's do; the
  output setting's behaviour is read from Freehand's source before it is built.
- **The environment** is passed whole by default, with Freehand's policy setting.
- **Hooks, the caps, the reminder, forking and export** are built as Freehand
  has them.
- **The web interface, the desktop app and ACP** follow, after the terminal
  interface.

What `rad` keeps that Freehand's documents do not cover, as additions rather
than departures: the history's format version (ADR-0008) and the harness
(ADR-0012). The history copies first listed here were found to be Freehand's
own last-good copy (the amendment below). A Freehand choice found later to contradict one
of them is brought to the human.

Not followed: Freehand's language. `rad` stays Rust.

## Consequences

- ADR-0010's list of what is discarded is read against this record: a
  fixed default timeout and an output setting come back because Freehand has
  them, and the reminder, which ADR-0010's "no runtime reminders" would have
  excluded.
- Code drawn from Freehand's source, which is MIT, keeps its notice and is
  recorded, as brodo's S2 asks (ADR-0012).
- Freehand changes. Which revision `rad` follows is named when a part is
  built from it, and a later change to Freehand is not followed without a unit
  that reads it.

## Amendment, 2026-12-12

**Freehand's source showed that its history is four layers, not one file.**
Read on 2026-12-12 at the `main` branch whose root tree is `67a9683`:
`src/freehand/prompt.md`, `session.py`, `snapshots.py`,
`runtime/calltrace.py` and `runtime/compaction.py` in full, and the first
39,903 of `runtime/agent.py`'s 103,375 characters. The rest of `agent.py` was
seen only as a summary, and the interface's files were not read; what rests on
them is marked below.

- **Memory**: `transcript.json`, the model's editable context in the
  provider's own format, rewritten after every turn through a temporary file.
  An edit is noticed by its hash and shown to the user as one line; an edit
  the service rejects is reverted and the error shown.
- **Recovery**: `.state/transcript.last_good.json`, restored when the
  transcript does not read, and an error when it does not either (summary).
- **Events**: `log/journal.jsonl`, append-only — user, assistant, tool call,
  tool result, transcript edit, interrupt and rewind — read for display and
  export.
- **Trace**: `trace/<id>/` under the home directory, append-only and
  deduplicated by hash, a lossless record of what was sent and received, kept
  "outside every directory the model reads or edits".

A rewind is a fork: a new session holding the transcript's items up to a
point, with a rewind line in the journal. Undo of files is separate, by
snapshot. The prompt, about 1,150 characters, says the model is a coding
agent, names the transcript's path and that its edits are what is sent next,
describes the line appended after each turn, and says that a reply with no
tool call ends the task. Nothing invites the model to keep memory in files;
instruction files are read once, in the first message.

The human decided:

- **`rad`'s history is Freehand's four layers.** The history copied after every
  turn and restored when unreadable (ADR-0011's first amendment) is replaced
  by the last-good copy, the journal and the trace, and rewind by a fork. This
  record's decision no longer lists it as an addition.
- **Memory across sessions is the model's own**: `rad` offers no memory file
  and its prompt invites none; the model writes files where it chooses.
- **The prompt is Freehand's**, the role sentence included, which ADR-0010's
  list had discarded.
- **When a result is appended relative to the model's edit** follows
  Freehand's `agent.py`, read in full before Phase 79 builds it; the summary
  says an edit is loaded after the tool round and before the next call.

What a version promises about the history moves from the transcript, whose
format is the provider's, to the session's layout and the journal (ADR-0008).

## Amendment, 2026-12-13: `agent.py` read in full

Read on 2026-12-13 at commit `67a968330f37` of `github.com/microsoft/FreeHand`
(MIT): `src/freehand/runtime/agent.py`, all 1,909 lines and 103,401 bytes,
and `runtime/shellenv.py`, 43 lines. The terminal interface, `ui.py` and
`tui.py`, was not read; the human chose that it be read by the unit that
builds `rad`'s, and nothing below rests on it.

What the summary had said and the source confirmed:

- **Recovery**: an unreadable `transcript.json` is replaced on resume by
  `.state/transcript.last_good.json`, and an unreadable copy is an error. A
  transcript becomes the last-good copy only once the service has accepted
  it; an edit the service rejects is replaced by that copy, and the model is
  told why.
- **Order within a turn**: before each call, an edited transcript is taken
  up and the harness notes appended. After the call, the reply and each tool
  result are appended; then an edit made through `bash` during the round is
  taken up, with that round's items kept after the edited ones; then the
  notes, the meter line last; then the file is saved, so that the next call
  sends exactly what it holds.

What it showed that the records had not stated:

- **`bash`** takes `command`, an optional `timeout_s` and a required
  `description` written for the person. The timeout is the call's, or the
  default of 120 s, between 1 and 86,400. Each command runs as `bash -lc` in
  a session of its own, its output in a file under `log/outputs/`, and is
  killed with its process group on a timeout or an interrupt. Its result is
  the output with a closing line, `[exit N, T s]` or `[killed after N s
  timeout]`; past 40,000 characters (`tool_output_max_chars`) the middle is
  cut and replaced by a marker naming the file holding all of it.
- **A long job is the model's to detach**, by `nohup CMD > LOG 2>&1 &`, as the
  tool's description says. The runtime neither detaches a command nor kills
  one when it exits. ADR-0011's part 2 had `rad` detach a job and kill every
  command at exit.
- **The meter** is a harness note added to the context after every turn:
  the turn, the context in tokens and the window when one is configured, the
  tokens in and cached and out, the cost when the model's price is known, and
  the minutes elapsed. Prices are a built-in table per model with long-context
  rates, which `pricing_per_token` overrides.
- **The summary** is made when the context passes a threshold if the person
  turned it on, and otherwise only at the window's edge or after a call that
  overflowed. It must be smaller than what it replaces; the replaced items are
  archived under `log/outputs/`.
- **The caps**: `max_turns`, 1,000 calls a run or message by default, and
  `max_cost_usd`, none by default. The reminder is sent only with
  `progress_updates` on.
- **An interrupt** kills the running command, gives every open tool call the
  result "interrupted by the user before this finished", and tells the model
  in a note. A crash gives such calls an error result on resume.
- **One process at a time** holds a session, by a lock in `.state/`.

The human decided that `rad` follows Freehand on the one point that differs:
**`rad` neither detaches a command nor kills commands when it exits.** A
command is killed with its process group on a timeout or an interrupt, and a
long job is the model's to detach, as the tool's description tells it.
ADR-0011's part 2 is replaced to that extent.

## Amendment, 2026-12-13: `calltrace.py` read in full

AWU 1029 read `src/freehand/runtime/calltrace.py` at 67a968330f37 in full,
182 lines, SHA-256 `3c5a169fbcd62eae40617717a2c4673092ba7cf2116e92784066eac128b694f9`,
and the calls to it in `agent.py`. The trace is beside the session, never in
a directory the model reads: `blobs.jsonl`, each distinct JSON value once
under the SHA-256 of its compact JSON, and `requests.jsonl`, each request as
its frame, the items it keeps from the last request and those it adds, and
the SHA-256 and length of the bytes sent, followed by its outcome; each edit
as the keys it removed and added and the list after it; and notes such as a
streamed reasoning summary or a refusal. Opened again, the trace continues.
A `Reader` rebuilds any request and checks it against its SHA-256.
