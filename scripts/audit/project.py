"""The project's own settings for the audit: the one file to edit when the
workspace changes.

Changing this file is changing a rule (AGENTS.md, "Changing the rules").
"""

# Where a workspace member may live (CODING.md L1). The root package is ".".
MEMBER_DIRS = ["."]

# Rule 11. A member may depend only on members earlier in this list.
LAYERS = ["rad"]

# A member outside the layer order. None since the rewrite began (ADR-0011).
DETACHED = []

# Application crates. They may print, and use `anyhow` or `String` errors.
APPLICATIONS = ["rad"]

# Crates that read untrusted input, where indexing and slicing are banned
# (Rule 3). Empty until the rewrite's first parser lands (ADR-0012).
UNTRUSTED_INPUT = []

# The limits the gate's tests run under, each test binary with its descendants
# killed past either by `rss_guard.py` (TESTING.md section 4, ADR-0012):
# resident memory in MiB and CPU seconds. brodo's values.
TEST_GUARD_MIB = "2048"
TEST_GUARD_CPU_SECONDS = "1800"

# The targets the project is built for. Adding one is a claim that it works.
TARGETS = ["aarch64-apple-darwin"]

# The dependencies that compile C. A new entry needs a record.
C_BUILDERS = []

# The `rustflags` entries the repository may set, by target. None.
ALLOWED_RUSTFLAGS = {}


if __name__ == "__main__":
    import sys

    # `python3 scripts/audit/project.py NAME` prints a setting, a list
    # space-separated, for the shell.
    value = globals()[sys.argv[1]]
    if isinstance(value, str):
        print(value)
    else:
        print(" ".join(value if isinstance(value, list) else value.keys()))
