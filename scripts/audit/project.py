"""The project's own settings for the audit: the one file to edit when the
workspace changes.

Changing this file is changing a rule (AGENTS.md, "Changing the rules").
"""

# The documents that describe the present, and what ADR-0011 deleted, which none
# of them may name (documents.py): a regular expression per name. The records,
# CHANGELOG.md and docs/plans-archive.md tell the history and are not in the list.
PRESENT_DOCUMENTS = ["AGENTS.md", "PLANNING.md", "CODING.md", "TESTING.md", "AUDITING.md",
                     "ARCHITECTURE.md", "README.md", "SECURITY.md"]
DELETED_NAMES = [r"\bWebAssembly\b", r"\bWasm\b", r"\bWASI\b", r"\bWIT\b",
                 r"\brad\.json\b", r"\bDAG\b", r"\btempfile\b",
                 r"\bARCHITECTURE-NEXT\b", r"\bCONFIG\.md\b",
                 r"(?<![\w./-])(modules|ext|crates|models|templates)/"]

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

# The one file of the tests that may name the directory tests write in, by
# `CARGO_TARGET_TMPDIR` or `temp_dir(` (TESTING.md T15). It does not exist yet:
# where it puts each test's directory is open until the first test that writes
# a file (ROADMAP.md section 3), since cargo sets no `CARGO_TARGET_TMPDIR` for
# the unit tests in `src/`.
TEST_SCRATCH = "src/scratch.rs"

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
