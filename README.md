# rad

A coding agent in Rust that leaves the decisions to the model.

**Status: being rewritten.** The binary does nothing yet. The rewrite's first release is
0.11.0, when Phase 79 closes ([ROADMAP.md](ROADMAP.md)); the last working `rad` is the
tag `v0.10.0`, under its earlier design.

## The design

`rad` follows [Freehand](https://github.com/microsoft/FreeHand) wherever Freehand has
decided, and a departure needs a record
([ADR-0013](docs/adr/0013-where-freehand-has-decided-rad-follows.md)). It is one binary
([ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)):

- **One tool, `bash`.** The model runs commands with a timeout it sets, or a default,
  and may detach a long one. Each command runs in its own process group, killed when
  `rad` exits. MCP servers are reached through `bash`, by `rad mcp`.
- **A history the model edits.** The model's context is a file it can rewrite with
  `bash`, kept beside a last-good copy, an append-only journal and a lossless trace
  outside every directory the model reads. Rewinding forks a new session.
- **A meter after every turn**: context against the window, tokens with the cached
  share, cost and elapsed time.
- **Undo of files**, by snapshots of the working directory under `~/.rad/`, without
  touching the project's own git history.
- **Providers**: OpenAI, Anthropic and any OpenAI-compatible endpoint, streaming.
- **A terminal interface** with interrupt, undo, resume and model switching, and a
  headless `-p` mode.

The prompt describes the environment and states no rules. There is no project
configuration, and `AGENTS.md` and project skills load only from folders you have
trusted.

**There is no sandbox and no approval prompt.** `bash` runs with your rights and your
whole environment. Run `rad` in a container that holds only what the task needs; see
[SECURITY.md](SECURITY.md).

## Building

The rewrite builds its harness first: every rule has a check that is shown to fail on
the defect it exists to find, before any of `rad`'s code is written
([ADR-0012](docs/adr/0012-the-rewrites-harness-is-brodos-cut-to-rad.md)).

```bash
cargo build
git config core.hooksPath scripts/hooks   # once per clone
./scripts/audit/verify_compliance.sh      # the gate; must end "=== AUDIT PASSED ==="
```

The gate needs `cargo-deny`, `cargo-mutants`, `betterleaks`, `python3` and `git`.
How work is planned, written, tested and audited is in [AGENTS.md](AGENTS.md).

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). Releases up to 0.10.0 are under the MIT
License.
