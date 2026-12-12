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
5. **The record index**: see 4.
6. **Enforcer claims** (writing rule 4): a rule's "Enforced by" cell names only
   a script that exists and that the gate runs, or a `cargo` subcommand the gate
   runs. A cell that says "nothing" is exempt — it claims nothing.
7. **No `CLAUDE.md`**: Claude Code reads `AGENTS.md` only while none exists.
8. **Deleted names** (writing rule 2): a document that describes the present names
   nothing ADR-0011 deleted; both lists are `project.py`'s.

Tracked files only, from `git ls-files`: an untracked file is not part of the
repository's prose, and `.claude/settings.local.json` is git-ignored precisely
because it is local.
"""

import re
import subprocess
import sys
from pathlib import Path

from project import DELETED_NAMES, PRESENT_DOCUMENTS

ROOT = Path(__file__).resolve().parent.parent.parent

# Exempt from the language check, each for a reason that ends.
LANGUAGE_EXEMPT = {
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


def enforcers() -> list[str]:
    """A rule's "Enforced by" cell names only what the gate runs.

    AGENTS.md writing rule 4 lets a rule name an enforcer or say "nothing". What
    it does not allow is naming one the gate never runs, which reads as checked
    and is not. A cell that says "nothing" is exempt: it claims nothing, and it
    is free to name a command illustratively — Rule 12 cites `cargo tree -i cc`
    as how its list is derived, and Rule 13 cites the `advisories` check as the
    one deliberately left out.

    Matching is coarse on purpose. A cell writes `cargo clippy -D warnings`
    while the gate writes `cargo clippy --workspace --all-targets --quiet --
    -D warnings`, and the gate reaches the wasm target through a variable, so a
    verbatim comparison reports four cells that are perfectly honest. The first
    two words of a command, and a script path whole, are what both ends agree
    on.

    A hook under `scripts/hooks/` is an enforcer git runs rather than the gate.
    What backs it is the gate's check that `core.hooksPath` points at them,
    without which the hooks never run at all.
    """
    gate_path = ROOT / "scripts" / "audit" / "verify_compliance.sh"
    if not gate_path.is_file():
        return ["  scripts/audit/verify_compliance.sh is missing; nothing runs the checks"]
    gate = gate_path.read_text()
    out = []
    for name in ("CODING.md", "TESTING.md"):
        for line in (ROOT / name).read_text().split("\n"):
            row = re.match(
                r"^\| \*\*((?:Rule )?[0-9]+|L[0-9]+|[TV][0-9]+)\*\* \| (.+?) \| (.+?) \|$", line
            )
            if not row:
                continue
            tag, cell = row.group(1), row.group(3)
            if "nothing" in cell.lower():
                continue
            for code in re.findall(r"`([^`]+)`", cell):
                if code.startswith("scripts/"):
                    if not (ROOT / code).is_file():
                        out.append(f"  {name} rule {tag} names {code}, which does not exist")
                    elif code.startswith("scripts/hooks/"):
                        # A hook is run by git, not by the gate. What backs it is
                        # the gate's check that `core.hooksPath` points at them,
                        # without which they never run at all (ADR-0005).
                        # The comparison, not the words: the gate names
                        # `core.hooksPath` twice, once in the check and once in
                        # the message that tells you to run it, so looking for
                        # the string alone would pass with the check deleted.
                        installed = re.search(
                            r"git config core\.hooksPath.*=.*scripts/hooks", gate
                        )
                        if not installed:
                            out.append(
                                f"  {name} rule {tag} names {code}, and the gate does not "
                                "check that the hooks are installed"
                            )
                    elif code not in gate:
                        out.append(f"  {name} rule {tag} names {code}, which the gate does not run")
                elif code.startswith("cargo "):
                    head = " ".join(code.split()[:2])
                    if head not in gate:
                        out.append(f"  {name} rule {tag} names `{code}`, and the gate runs no {head}")
    return out


def deleted() -> list[str]:
    out = []
    names = re.compile("|".join(DELETED_NAMES))
    for name in PRESENT_DOCUMENTS:
        for number, line in enumerate((ROOT / name).read_text().split("\n"), 1):
            match = names.search(line)
            if match:
                out.append(f"  {name}:{number}: names {match.group(0)}, which ADR-0011 deleted")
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
        ("enforcer claims", enforcers),
        ("instruction files", instruction_files),
        ("deleted names", deleted),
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
