#!/usr/bin/env python3
"""The writing rules in AGENTS.md that a script can check.

1. **Language** (writing rule 6): no non-ASCII prose in a tracked Markdown file.
   Scoped to documents on purpose. The rule also covers code and comments, but a
   test whose subject is multibyte text needs the characters themselves —
   `tests/llm_module_tests.rs` splits a three-character string across a chunk
   boundary, and `inline_tool_calls.rs` feeds a non-ASCII sentence to the parser
   to show it is not read as a tool call. Code and comments stay with review.
2. **Tense** (writing rule 2): `ARCHITECTURE.md` and `AGENTS.md` say what is true
   now. A line carrying both a date and a past-tense verb is the shape of a
   dated self-correction, which belongs in a record.
3. **Links** (writing rule 1): every relative Markdown link in a document and
   every one in a source comment resolves.
4. **The record index**: no duplicate or missing number, the index and the
   directory agree in both directions, and every record carries a Status and a
   Date.
5. **No `CLAUDE.md`**: Claude Code reads `AGENTS.md` only while none exists.

Tracked files only, from `git ls-files`: an untracked file is not part of the
repository's prose, and `.claude/settings.local.json` is git-ignored precisely
because it is local.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent

# Exempt from the language check, each for a reason that ends.
LANGUAGE_EXEMPT = {
    # 597 lines. It is dissolved by the architecture merge ROADMAP.md section 4
    # queues; translating a document that is about to be merged away is work
    # thrown twice.
    "ARCHITECTURE-NEXT.md",
    # A historical archive. Its entries are how the current design was arrived
    # at, and rewriting their wording would change the record.
    "docs/plans-archive.md",
}

PRESENT_TENSE = ["ARCHITECTURE.md", "AGENTS.md"]
DATE = re.compile(r"\b20\d\d-\d\d-\d\d\b")
PAST = re.compile(r"\b(was|were|had|used to|became|no longer|turned out)\b")
# The scripts rule 6 is about in this repository: an `AGENTS.md` section
# heading was Japanese, and `ARCHITECTURE-NEXT.md` still is. Hiragana, katakana,
# CJK and halfwidth katakana. An em dash or an emoji is decoration, not another
# language, and a document in a script this does not list is held by review.
OTHER_SCRIPT = re.compile("[\u3040-\u30ff\u3400-\u4dbf\u4e00-\u9fff\uff66-\uff9f]")
LINK = re.compile(r"\]\(([^)#:\s][^)\s#]*)(#[^)]*)?\)")


def tracked() -> list[str]:
    out = subprocess.run(
        ["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True
    )
    return out.stdout.split("\n")


def language(paths: list[str]) -> list[str]:
    out = []
    for name in paths:
        if not name.endswith(".md") or name in LANGUAGE_EXEMPT:
            continue
        for number, line in enumerate((ROOT / name).read_text(errors="replace").split("\n"), 1):
            if OTHER_SCRIPT.search(line):
                out.append(f"  {name}:{number}: not written in English")
                break
    return out


def tense() -> list[str]:
    out = []
    for name in PRESENT_TENSE:
        fence = False
        for number, line in enumerate((ROOT / name).read_text().split("\n"), 1):
            if line.strip().startswith("```"):
                fence = not fence
            elif not fence and DATE.search(line) and PAST.search(line):
                out.append(f"  {name}:{number}: dated past tense: {line.strip()[:80]}")
    return out


def links(paths: list[str]) -> list[str]:
    out = []
    for name in paths:
        if not name.endswith((".md", ".rs")):
            continue
        path = ROOT / name
        for match in LINK.finditer(path.read_text(errors="replace")):
            if ":" in match.group(1):
                continue
            if not (path.parent / match.group(1)).exists():
                out.append(f"  {name}: {match.group(1)} does not exist")
    return out


def record_index() -> list[str]:
    out = []
    directory = ROOT / "docs" / "adr"
    files = sorted(f for f in directory.glob("*.md") if f.name != "README.md")
    numbers = [int(f.name[:4]) for f in files]
    for number in sorted(set(numbers)):
        if numbers.count(number) > 1:
            out.append(f"  ADR-{number:04d} is used by more than one file")
    for number in range(1, max(numbers, default=0) + 1):
        if number not in numbers:
            out.append(f"  ADR-{number:04d} is missing; the numbering has a gap")
    readme = (directory / "README.md").read_text()
    indexed = set(re.findall(r"\]\((\d{4}-[a-z0-9-]+\.md)\)", readme))
    on_disk = {f.name for f in files}
    out += [f"  the index names {n}, which is not there" for n in sorted(indexed - on_disk)]
    out += [f"  {n} is not in the index" for n in sorted(on_disk - indexed)]
    for f in files:
        head = f.read_text().split("\n## ")[0]
        for field in ("**Status**", "**Date**"):
            if field not in head:
                out.append(f"  {f.name} has no {field}")
    return out


def instruction_files() -> list[str]:
    names = ["CLAUDE.md", ".claude/CLAUDE.md", "CLAUDE.local.md"]
    return [
        f"  {n} exists; Claude Code would stop reading AGENTS.md"
        for n in names
        if (ROOT / n).exists()
    ]


def main() -> int:
    paths = tracked()
    failures = []
    checks = (
        ("language", lambda: language(paths)),
        ("tense", tense),
        ("links", lambda: links(paths)),
        ("record index", record_index),
        ("instruction files", instruction_files),
    )
    for label, check in checks:
        found = check()
        if found:
            failures.append(f"  FAIL ({label}):")
            failures.extend(found)
    if failures:
        print("\n".join(failures))
        return 1
    print("  PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
