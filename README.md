# rad

A coding agent in Rust that leaves the decisions to the model: one `bash` tool,
a history the model edits, and a meter after every turn. It is being rewritten
from nothing, following Microsoft Research's Freehand where Freehand has
decided; [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md) and
[ADR-0013](docs/adr/0013-where-freehand-has-decided-rad-follows.md) state the
design, and [ROADMAP.md](ROADMAP.md) where the work is.

The code does nothing yet. The last working version is the tag `v0.10.0`.

## Building

```bash
cargo build
git config core.hooksPath scripts/hooks   # once per clone
./scripts/audit/verify_compliance.sh      # the gate; must end "=== AUDIT PASSED ==="
```

## License

[MIT License](LICENSE)
