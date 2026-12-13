# `rad` Architecture

What the code is now. `rad` is being rewritten as one binary
([ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)), following
Freehand where Freehand has decided
([ADR-0013](docs/adr/0013-where-freehand-has-decided-rad-follows.md)). Those
records state the design to be built; this document grows with the code that
builds it.

## 1. The code

One package, `rad`, in the workspace root: a library and the binary that runs it. The
binary's `main` does nothing yet.

- **The transcript** is a list of JSON items in the format of the provider's API, as
  Freehand keeps it; `serde_json`, `rustix` and `sha2` are the external dependencies.
- **`responses`** is the OpenAI Responses API's format: a person's message, a tool's
  result, and the digest of a response — the items it adds, the tool calls it asks for,
  and its text.
- **`provider`** is what a service is asked: `Provider::send`, the next response to the
  whole transcript, or a `ProviderError` with the HTTP status, 0 when nothing answered.
- **`bash`** is the model's one tool, as Freehand's: `bash -lc` in a process group of
  its own, stdin closed, stdout and stderr to a file, killed with its group by
  `rustix` on its timeout (the call's, or 120 s) or on an interrupt. The result is the
  output, its middle cut past 40,000 characters, and `[exit N, T s]` or `[killed after
  N s timeout]`. A job the model detaches outlives the command.
- **`turn`** is the loop: `run_turn` calls the model until it replies without a tool
  call, at most `max_calls` times, and runs each tool call in order; a tool other than
  `bash` is answered `unknown tool <name>`. An interrupt ends the turn and gives every
  open call the interrupted result. It takes up an edit of the transcript before each
  call and after the tools, telling the model in a developer note, and saves the
  transcript after each response. An edit the service rejects with HTTP 400 is replaced
  by the last-good copy, with a note, and the call made again; `turn::edit` holds that
  handling.
- **`transcript`** is the history's first layer, as Freehand's: `transcript.json`,
  `{"items": [...]}`, which the model may edit, written through a temporary file, and
  `.state/transcript.last_good.json`, the last one the service accepted. An edit is
  noticed by its bytes differing from those last written; it replaces the items written,
  those appended since stay after it, and it becomes the copy only once the service
  accepts it, or is replaced by the copy if it rejects it. A transcript that does not
  read opens from its copy.
- **`journal`** is the history's third layer, as Freehand's: `log/journal.jsonl`, one
  JSON object appended per event, with `ts`, `turn` (the session's model calls so far)
  and `kind`. The loop journals each model call, the reply, each tool call, `bash`'s
  exit code, kill, duration, characters and output file, a tool's failure, an edit, a
  revert and an interrupt. A line's keys are in alphabetical order, `serde_json`'s.
- **`trace`** is the history's fourth layer, as Freehand's `calltrace.py`: beside the
  session (a `trace/<name>` beside `sessions/` for a session there, else the hidden
  sibling `.<name>.trace`), never inside a
  directory the model reads. `blobs.jsonl` holds each distinct JSON value once under
  the SHA-256 of its JSON (`sha2`); `requests.jsonl` holds each request as its frame,
  the items it keeps from the last and those it adds, and the SHA-256 and length of its
  body, then its outcome, and each edit as the keys it removed and added. The frame
  holds only the items until a real provider sends more.
- **`meter`** counts each response's tokens and prices them from Freehand's table
  (`meter/prices.rs`, written from its source by a script), at the long rates past a
  model's threshold, or takes the cost the service reports; a model with neither shows
  no cost from then on. The loop adds its status line as a note after each response
  that is not interrupted, and stops a turn once the cost reaches `max_cost_usd`. Its
  settings are passed in, and its totals live only as long as the process.

The tests run the loop against a scripted fake provider, `src/fake.rs`, which replays a
committed script and keeps what it was sent, in a session `src/fixture.rs` gives them; each test writes only under the directory
`src/scratch.rs` gives it, emptied when the test asks for it.

## 2. The directories

```
rad/
├── src/            # the library and the binary
├── docs/adr/       # the decision records
├── scripts/audit/  # the gate and its checks
└── scripts/hooks/  # the git hooks and the agent's guard
```
