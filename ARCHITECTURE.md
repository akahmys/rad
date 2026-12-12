# `rad` Architecture

What the code is now. `rad` is being rewritten as one binary
([ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)), following
Freehand where Freehand has decided
([ADR-0013](docs/adr/0013-where-freehand-has-decided-rad-follows.md)). Those
records state the design to be built; this document grows with the code that
builds it.

## 1. The code

One binary crate, `rad`, in the workspace root. Its `main` does nothing.

## 2. The directories

```
rad/
├── src/            # the binary
├── docs/adr/       # the decision records
├── scripts/audit/  # the gate and its checks
└── scripts/hooks/  # the git hooks and the agent's guard
```
