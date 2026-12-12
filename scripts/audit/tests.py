#!/usr/bin/env python3
"""Every test the gate runs is in its member's `test-list.txt` (TESTING.md T2).

The tests of each member's library, binaries, integration tests and examples are listed
by their own executables (`--list`), built on `cargo test`'s default targets, ignored ones included, one line each:
`<kind> <target> <test>`; a library's doctests by `cargo test --doc -- --list`, as
`doc <crate> <file> - <item> #<k>`, the k-th of that item's, without the line rustdoc
names, so that an edit above one does not rename it. A member with no test is held to an
empty list. The gate fails when the list and the tests differ, either way; `--update`
rewrites the lists. A line removed from a list is a test deleted or renamed, which the
`commit-msg` hook lets through only with a record (`commit_msg_check.py`).
Adapted from brodo's (ADR-0012).
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LIST = "test-list.txt"


def cargo(*args: str) -> str:
    return subprocess.run(["cargo", *args], cwd=ROOT, capture_output=True, text=True,
                          check=True).stdout


def members() -> dict[Path, str]:
    """Each workspace member's directory, with its package's name."""
    meta = json.loads(cargo("metadata", "--no-deps", "--format-version=1"))
    return {Path(p["manifest_path"]).parent: p["name"] for p in meta["packages"]}


def executables() -> list[tuple[Path, str, str, str]]:
    """Built as the gate's `cargo test --workspace` builds them, on its default targets,
    so that the list holds what the gate runs: naming `--lib` fails on a package with
    no library."""
    out = cargo("test", "--workspace", "--no-run", "--quiet", "--message-format=json")
    found = []
    for line in out.splitlines():
        m = json.loads(line)
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
            crate = Path(m["manifest_path"]).parent
            found.append((crate, m["target"]["kind"][0], m["target"]["name"], m["executable"]))
    return found


def doctests(name: str) -> list[str]:
    """A library's doctests, each by its file, its item and its place among the item's."""
    listed = cargo("test", "-p", name, "--doc", "--", "--list", "--format", "terse")
    out, seen = [], {}
    for line in listed.splitlines():
        if not line.endswith(": test"):
            continue
        test = re.sub(r" \(line \d+\)", "", line[: -len(": test")])
        seen[test] = seen.get(test, 0) + 1
        out.append(f"doc {name} {test} #{seen[test]}")
    return out


def actual() -> dict[Path, list[str]]:
    names = members()
    lists: dict[Path, list[str]] = {crate: [] for crate in names}
    for crate, kind, target, exe in executables():
        listed = subprocess.run([exe, "--list", "--format", "terse"], capture_output=True,
                                text=True, check=True).stdout
        tests = [l[: -len(": test")] for l in listed.splitlines() if l.endswith(": test")]
        lists.setdefault(crate, []).extend(f"{kind} {target} {n}" for n in tests)
    for crate in lists:
        if (crate / "src" / "lib.rs").exists():
            lists[crate].extend(doctests(names[crate]))
    return {c: sorted(ls) for c, ls in lists.items()}


def main() -> int:
    lists = actual()
    if "--update" in sys.argv:
        for crate, lines in lists.items():
            (crate / LIST).write_text("".join(f"{l}\n" for l in lines))
        return 0
    failures = []
    for crate, lines in lists.items():
        path = crate / LIST
        name = path.relative_to(ROOT)
        if not path.exists():
            failures.append(f"  {name}: missing")
            continue
        recorded = path.read_text().splitlines()
        failures += [f"  {name}: not listed: {l}" for l in sorted(set(lines) - set(recorded))]
        failures += [f"  {name}: listed, not found: {l}" for l in sorted(set(recorded) - set(lines))]
    if failures:
        print("\n".join(failures[:40]))
        print("  run 'python3 scripts/audit/tests.py --update'; a test removed needs a record (T2)")
        return 1
    print(f"  PASS ({sum(len(l) for l in lists.values())} tests listed)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
