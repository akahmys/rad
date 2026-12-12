#!/usr/bin/env python3
"""Checks a commit message against the staged change (run by `commit-msg`).

1. The message is in English (AGENTS.md writing rule 6). The same scripts
   `documents.py` looks for, for the same reason: a message in another language
   is one the next reader may not have.
2. A change to a rule carries its record (AGENTS.md, "Changing the rules"): when
   a staged file states or enforces a rule, the message names a record and a
   record is staged too.
3. A test deleted or renamed carries its record (TESTING.md T2): when a line
   leaves a `test-list.txt`, the same is required.
4. A unit of work that ends rewrites the status (PLANNING.md section 1): a
   commit that adds a record or ticks a box in `ROADMAP.md` changes its
   section 1. Adapted from brodo's.

What it cannot check is whether the human approved the change. Nothing can.
"""

from __future__ import annotations

import re
import subprocess
import sys

OTHER_SCRIPT = re.compile("[぀-ヿ㐀-䶿一-鿿ｦ-ﾟ]")
RECORD_NAME = re.compile(r"\bADR-\d{4}\b")
RULE_FILES = re.compile(
    r"^(AGENTS|PLANNING|CODING|TESTING|AUDITING)\.md$"
    r"|^(clippy|rustfmt|rust-toolchain|deny)\.toml$"
    r"|^\.betterleaks\.toml$"
    r"|^\.cargo/config\.toml$"
    r"|^\.github/workflows/ci\.yml$"
    r"|^scripts/(audit|hooks)/"
    r"|^\.claude/settings\.json$"
)
RECORD_FILE = re.compile(r"^docs/adr/\d{4}-")
TICKED = re.compile(r"^\s*- \[x\]", re.MULTILINE)
STATUS = re.compile(r"^## 1\. .*?(?=^## 2\. )", re.MULTILINE | re.DOTALL)
TEST_LIST = re.compile(r"(^|/)test-list\.txt$")
# A line removed in a diff, not the `---` header naming the old file.
REMOVED = re.compile(r"^-(?!--)", re.MULTILINE)
# A lint level in a manifest is a rule too, wherever the manifest sits.
LINT_LEVEL = re.compile(r'^[+-]\s*[\w:]+\s*=\s*"(allow|warn|deny|forbid)"', re.MULTILINE)


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], capture_output=True, text=True, check=True
    ).stdout


def shown(spec: str) -> str:
    """A file as `git show` gives it, or nothing where it is not."""
    run = subprocess.run(["git", "show", spec], capture_output=True, text=True)
    return run.stdout if run.returncode == 0 else ""


def status(added: list[str], before: str, after: str) -> str | None:
    """What is wrong with a commit that ends a unit, given the files it `added` and
    ROADMAP.md `before` and `after` it: one adding a record or ticking a box that leaves
    ROADMAP.md section 1 as it was."""
    records = [f for f in added if RECORD_FILE.match(f)]
    ticked = len(TICKED.findall(after)) > len(TICKED.findall(before))
    if not (records or ticked):
        return None
    if (m := STATUS.search(before)) and (n := STATUS.search(after)) and m[0] != n[0]:
        return None
    why = "adds " + ", ".join(records) if records else "ticks a box in ROADMAP.md"
    return f"this {why}, so it ends a unit and must rewrite ROADMAP.md section 1 (PLANNING.md section 1)"


def main() -> int:
    with open(sys.argv[1], encoding="utf-8") as handle:
        message = "\n".join(
            line for line in handle.read().split("\n") if not line.startswith("#")
        )
    if OTHER_SCRIPT.search(message):
        print(
            "commit-msg: the message must be in English (AGENTS.md writing rule 6). "
            "Describe non-ASCII test data rather than reproducing it.",
            file=sys.stderr,
        )
        return 1

    staged = git("diff", "--cached", "--name-only").split()
    rules = [f for f in staged if RULE_FILES.search(f)]
    for manifest in (f for f in staged if f.endswith("Cargo.toml")):
        if LINT_LEVEL.search(git("diff", "--cached", "-U0", "--", manifest)):
            rules.append(f"{manifest} (a lint level)")
    lists = [f for f in staged if TEST_LIST.search(f)]
    if lists and REMOVED.search(git("diff", "--cached", "-U0", "--", *lists)):
        rules.append("a test removed from a test-list.txt (TESTING.md T2)")
    record_staged = any(f.startswith("docs/adr/0") for f in staged)
    if rules and (not RECORD_NAME.search(message) or not record_staged):
        print(
            "commit-msg: this changes a rule (" + ", ".join(rules) + "), so the "
            'message must name a record and one must be staged (AGENTS.md, '
            '"Changing the rules").',
            file=sys.stderr,
        )
        return 1

    added = git("diff", "--cached", "--name-only", "--no-renames", "--diff-filter=A").split()
    why = status(added, shown("HEAD:ROADMAP.md"), shown(":ROADMAP.md"))
    if why:
        print(f"commit-msg: {why}.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
