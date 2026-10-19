"""The project's own settings for the audit: the one file to edit when the
workspace changes.

Changing this file is changing a rule (AGENTS.md, "Changing the rules").
"""

# Where a workspace member may live (CODING.md L1). The root package is ".".
MEMBER_DIRS = [".", "crates", "models", "modules", "ext", "templates"]

# Rule 11. A member may depend only on members earlier in this list. The modules
# depend on `rad-sdk` and nothing on each other, so their order among themselves
# carries no claim; what the list states is that none of them may depend on
# `rad-orchestrator` or on the host.
LAYERS = [
    "rad-abi",
    "rad-models",
    "rad-sdk",
    "context-module",
    "mcp-module",
    "echo-module",
    "relay-module",
    "pong-module",
    "spawn-module",
    "net-module",
    "llm-openai-module",
    "skills-module",
    "policy-module",
    "agent-loop-module",
    "dag-module",
    "ui-module",
    "rad-orchestrator",
    "rad",
]

# A member outside the layer order: it neither depends on one nor is depended on
# by one. The authoring template is built to prove it still compiles.
DETACHED = ["rad-extension-template"]

# Application crates. They may print, and use `anyhow` or `String` errors.
APPLICATIONS = ["rad"]

# Crates that read untrusted input, where indexing and slicing are banned
# (Rule 3). `llm-openai-module` belongs here in substance and is not on the list
# yet: `session.rs` slices its UTF-8 tail once, in a function no test covers
# (ROADMAP.md section 4).
UNTRUSTED_INPUT = ["rad-models", "mcp-module", "skills-module", "dag-module"]

# The targets the project is built for. Adding one is a claim that it works.
TARGETS = ["aarch64-apple-darwin", "wasm32-wasip2"]

# The dependencies that compile C. `rad` is not pure Rust and does not claim to
# be — the template's rule does not transfer — so what the audit holds is this
# list and no more. A fifth entry needs a record.
C_BUILDERS = ["ring", "tree-sitter", "tree-sitter-rust", "wasmtime"]

# The one `rustflags` entry the repository may set, and the target it is set for.
# A component links against host functions the guest does not define, so the
# wasm build needs it; anything else can switch a lint off without a trace.
ALLOWED_RUSTFLAGS = {"wasm32-wasip2": ["-C", "link-args=--allow-undefined"]}


if __name__ == "__main__":
    import sys

    # `python3 scripts/audit/project.py NAME` prints a setting space-separated,
    # for the shell.
    value = globals()[sys.argv[1]]
    print(" ".join(value if isinstance(value, list) else value.keys()))
