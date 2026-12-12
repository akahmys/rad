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
  Freehand keeps it; `serde_json` is the one external dependency.
- **`responses`** is the OpenAI Responses API's format: a person's message, a tool's
  result, and the digest of a response — the items it adds, the tool calls it asks for,
  and its text.
- **`provider`** is what a service is asked: `Provider::send`, the next response to the
  whole transcript, or a `ProviderError` with the HTTP status, 0 when nothing answered.
- **`turn`** is the loop: `run_turn` calls the model until it replies without a tool
  call, at most `max_calls` times. It has no tool yet: a call is answered `unknown tool
  <name>`.

The tests run the loop against a scripted fake provider, `src/fake.rs`, which replays a
committed script and keeps what it was sent; each test writes only under the directory
`src/scratch.rs` gives it.

## 2. The directories

```
rad/
├── src/            # the library and the binary
├── docs/adr/       # the decision records
├── scripts/audit/  # the gate and its checks
└── scripts/hooks/  # the git hooks and the agent's guard
```
