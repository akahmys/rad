#!/usr/bin/env python3
"""Claude Code PreToolUse hook on Bash (`.claude/settings.json`). Exit 2 blocks.

It stops what would get round the commit hooks or leave the machine
(AUDITING.md section 2):

* `--no-verify` or `-n` on a commit and the commands that make one,
* any change to `core.hooksPath` other than installing the hooks,
* `git push`, until the human decides a push is theirs to ask for.

Only a git invocation is read: once heredoc bodies and quoted strings are
removed, a segment of the command — split at `;`, `&`, `|` and line ends — whose
first word is `git`. Text that merely mentions git is not one, which is why the
quoted strings go first: a commit message that contains the words `git push` is
data.

A command written another way (`sh -c`, a variable, a shell function) can pass
this. The guard is a guard rail, not a containment boundary — the same thing
`AGENTS.md` principle 4 says about the permission lists — and the gate's history
scan is the backstop.
"""

# `str | None` in an annotation is evaluated at import time, and the system
# python this hook runs on predates it.
from __future__ import annotations

import json
import re
import sys

SEGMENT = re.compile(r"[^;&|\n]+")
GIT = re.compile(r"^\s*(?:\w+=\S*\s+)*git\b(.*)$", re.DOTALL)
BLOCKED = [
    (
        re.compile(
            r"\b(commit|merge|rebase|cherry-pick|am|revert)\b.*"
            r"(--no-verify\b|\s-[a-zA-Z]*n[a-zA-Z]*\b)"
        ),
        "skipping the commit hooks",
    ),
    (
        re.compile(
            r"--unset\b.*core\.hookspath|core\.hookspath\b.*--unset",
            re.IGNORECASE | re.DOTALL,
        ),
        "unsetting core.hooksPath",
    ),
    (
        # A value after the key is a write. The lookahead lets the install step
        # through, and requiring a non-space character after the whitespace
        # lets a bare read through — `git config core.hooksPath` with no value
        # is what the gate itself runs.
        re.compile(r"core\.hookspath\s+(?!scripts/hooks\s*$)\S", re.IGNORECASE),
        "pointing core.hooksPath somewhere else",
    ),
    (
        re.compile(r"^(\s+(-C\s+\S+|-c\s+\S+|--\S+))*\s+push\b"),
        "git push: pushing is the human's to ask for",
    ),
]

HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1[^\n]*\n.*?\n\s*\2\s*(?=\n|$)", re.DOTALL)
QUOTED = re.compile(r"'[^']*'|\"(?:\\.|[^\"\\])*\"")


def code_only(command: str) -> str:
    """The command without heredoc bodies and quoted strings, which are data."""
    return QUOTED.sub("''", HEREDOC.sub("", command))


def blocked(command: str) -> str | None:
    for segment in SEGMENT.findall(code_only(command)):
        invocation = GIT.match(segment)
        if not invocation:
            continue
        for pattern, what in BLOCKED:
            if pattern.search(invocation.group(1)):
                return what
    return None


def main() -> int:
    command = json.load(sys.stdin).get("tool_input", {}).get("command", "")
    what = blocked(command)
    if what:
        print(
            f"Blocked by scripts/hooks/claude_guard.py: {what}. Ask the human.",
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
