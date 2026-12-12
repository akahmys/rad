#!/usr/bin/env python3
"""Every text blob of some commits, for betterleaks to read through standard input,
where its default allow-list, which skips paths such as `node_modules/`, `.svg` and
`.gltf` by name, matches nothing (AUDITING.md section 2, ADR-0012).

    leak_input.py REV...    the blobs `git rev-list --objects REV...` names

`scripts/hooks/pre-push` gives it the commits a push sends. Each blob is written whole,
behind a line naming it, `#### <sha> <path>`, so that a finding can be traced; one that
is not text, UTF-8 with no NUL, is left out. Adapted from brodo's `--history` mode.
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


def git(*args: str, data: bytes = b"") -> bytes:
    return subprocess.run(["git", *args], cwd=ROOT, input=data, capture_output=True,
                          check=True).stdout


def is_text(data: bytes) -> bool:
    if b"\0" in data:
        return False
    try:
        data.decode("utf-8")
    except UnicodeDecodeError:
        return False
    return True


def main() -> int:
    if not sys.argv[1:]:
        print(__doc__, file=sys.stderr)
        return 2
    objects = git("rev-list", "--objects", *sys.argv[1:]).decode().splitlines()
    paths = {o.split(" ", 1)[0]: o.split(" ", 1)[1] for o in objects if " " in o}
    names = "\n".join(o.split(" ")[0] for o in objects).encode()
    # Each object as `<name> <type> <size>`, its bytes and a line end, in one call.
    batch, at = git("cat-file", "--batch", data=names), 0
    while at < len(batch):
        end = batch.index(b"\n", at)
        name, kind, size = batch[at:end].decode().split(" ")
        data = batch[end + 1 : end + 1 + int(size)]
        at = end + 1 + int(size) + 1
        if kind == "blob" and is_text(data):
            # A line holding no `=`, `:` or `,`, which a rule would read as an assignment
            # joining the name to the text before it.
            label = f"\n\n#### {name} {paths.get(name, '')}\n".encode()
            sys.stdout.buffer.write(label + data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
