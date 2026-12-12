#!/usr/bin/env python3
"""Checks on the workspace manifests (CODING.md Rules 11, 19 and L1).

1. Every member sits in a directory `MEMBER_DIRS` allows, so a new crate cannot
   join the build from anywhere.
2. Every member declares `[lints] workspace = true`. Without it a crate escapes
   every lint in `[workspace.lints]` and nothing else notices — the trap
   `AUDITING.md` names.
3. Dependencies point only down the layer order, in every dependency kind. A
   member missing from the order fails, so a new crate is placed before it is
   built. A `DETACHED` member may neither depend on a member nor be depended on.
4. `rust-version` agrees with the channel `rust-toolchain.toml` pins, so the
   version the gate runs on is the version the manifest claims.
5. No cargo configuration sets `rustflags` beyond `ALLOWED_RUSTFLAGS`, since
   `rustflags` can switch any lint off without a trace in the code.
6. One version (TESTING.md V1, ADR-0008): the root declares
   `[workspace.package] version`, every member takes `version.workspace = true`
   and states no version of its own, and a `DETACHED` member does the opposite —
   it is copied out of the workspace, where inheriting would not build.
7. The newest version in CHANGELOG.md is the workspace version (V3), so a
   version cannot be set without being recorded, nor recorded without being
   set; and a version whose PATCH is above 0 states the `rust-version` of the
   tag `vMAJOR.MINOR.0` (V7). After brodo's.
8. Every crate in `UNTRUSTED_INPUT` is fuzzed (TESTING.md T7): `fuzz/Cargo.toml`
   exists, is its own workspace, so that cargo-fuzz never joins this one,
   declares a target, and depends on the crate by its path. After brodo's.

Not checked, because the tree does not pass it yet; it is in ROADMAP.md
section 4 with its count: every dependency declared once in
`[workspace.dependencies]` (22 external ones are not).
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from project import ALLOWED_RUSTFLAGS, DETACHED, LAYERS, MEMBER_DIRS, UNTRUSTED_INPUT

ROOT = Path(__file__).resolve().parent.parent.parent
LINTS = re.compile(r"^\[lints\]\s*\nworkspace\s*=\s*true\s*$", re.MULTILINE)
CHANNEL = re.compile(r'^channel\s*=\s*"([0-9.]+)"', re.MULTILINE)
RUST_VERSION = re.compile(r'^rust-version\s*=\s*"([0-9.]+)"', re.MULTILINE)
WORKSPACE_VERSION = re.compile(
    r'^\[workspace\.package\]\s*\n(?:[^\[\n][^\n]*\n|\n)*?version\s*=\s*"[0-9]+\.[0-9]+\.[0-9]+"',
    re.MULTILINE,
)
RELEASE = re.compile(r"^## (\d+\.\d+\.\d+) \(", re.MULTILINE)
VERSION_FORM = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
OWN_VERSION = re.compile(r'^version\s*=\s*"', re.MULTILINE)
PACKAGE_TABLE = re.compile(r'^\[package\]\s*\n(?:[^\[\n][^\n]*\n|\n)*', re.MULTILINE)
INHERITED_VERSION = re.compile(r'^version\.workspace\s*=\s*true\s*$', re.MULTILINE)


def metadata() -> dict:
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    )
    return json.loads(out.stdout)


def check_package(pkg: dict) -> list[str]:
    out = []
    name = pkg["name"]
    directory = Path(pkg["manifest_path"]).parent.relative_to(ROOT)
    top = "." if directory == Path(".") else directory.parts[0]
    if top not in MEMBER_DIRS:
        out.append(f"  {name}: member at {directory} is outside {MEMBER_DIRS} (L1)")

    # The system python may predate tomllib, so the section is matched as text.
    text = Path(pkg["manifest_path"]).read_text()
    if not LINTS.search(text) or re.search(r"^\[lints\.", text, re.MULTILINE):
        out.append(f"  {name}: does not declare `[lints] workspace = true`")

    # Only the `[package]` table: the root manifest's `[workspace.package]`
    # states the version every member inherits, and is not the root's own.
    package = PACKAGE_TABLE.search(text)
    table = package.group(0) if package else ""
    inherits, own = INHERITED_VERSION.search(table), OWN_VERSION.search(table)
    if name in DETACHED:
        if inherits or not own:
            out.append(f"  {name}: a detached member states its own version (V1)")
    elif own or not inherits:
        out.append(f"  {name}: does not take `version.workspace = true` (V1)")

    if name in DETACHED:
        for dep in pkg["dependencies"]:
            if dep["name"] in LAYERS or dep["name"] in DETACHED:
                out.append(f"  {name} -> {dep['name']}: a detached member depends on a member (Rule 11)")
        return out

    if name not in LAYERS:
        out.append(f"  {name}: not in the layer order in project.py (Rule 11)")
        return out
    rank = LAYERS.index(name)
    for dep in pkg["dependencies"]:
        target, kind = dep["name"], dep["kind"] or "normal"
        if target in DETACHED:
            out.append(f"  {name} -> {target} ({kind}): nothing depends on a detached member (Rule 11)")
        elif target in LAYERS and LAYERS.index(target) >= rank:
            out.append(f"  {name} -> {target} ({kind}): points up the layer order (Rule 11)")
    return out


def toolchain() -> list[str]:
    pin = CHANNEL.search((ROOT / "rust-toolchain.toml").read_text())
    stated = RUST_VERSION.search((ROOT / "Cargo.toml").read_text())
    if not pin:
        return ["  rust-toolchain.toml states no channel"]
    if not stated:
        return ["  Cargo.toml states no rust-version"]
    if not pin.group(1).startswith(stated.group(1)):
        return [
            f"  rust-version {stated.group(1)} and the pinned channel "
            f"{pin.group(1)} disagree"
        ]
    return []


def cargo_config() -> list[str]:
    """Every `rustflags` in a cargo configuration, against `ALLOWED_RUSTFLAGS`.

    Walked line by line rather than matched with one pattern: a `rustflags`
    line looks the same inside `[target.<triple>]`, where one entry is allowed,
    and at the top level, where it applies to every target. The first version
    of this check flagged the allowed entry because the pattern could not tell
    the two apart.
    """
    out = []
    for path in [ROOT / ".cargo" / "config", ROOT / ".cargo" / "config.toml"]:
        if not path.is_file():
            continue
        where = path.relative_to(ROOT)
        section = None
        for number, line in enumerate(path.read_text().split("\n"), 1):
            stripped = line.split("#")[0].strip()
            if stripped.startswith("["):
                section = stripped.strip("[]")
                continue
            if not re.match(r"rustflags\s*=", stripped):
                continue
            value = stripped.split("=", 1)[1].strip()
            if section is None or not section.startswith("target."):
                out.append(f"  {where}:{number} sets rustflags for every target (Rule 19)")
                continue
            target = section.split(".", 1)[1]
            allowed = ALLOWED_RUSTFLAGS.get(target)
            if allowed is None:
                out.append(f"  {where}:{number} sets rustflags for {target}, which allows none (Rule 19)")
            else:
                try:
                    parsed = json.loads(value)
                except json.JSONDecodeError:
                    out.append(f"  {where}:{number} rustflags is not a list this check can read")
                    continue
                if parsed != allowed:
                    out.append(
                        f"  {where}:{number} sets rustflags {value} for {target}, "
                        f"not the allowed {json.dumps(allowed)} (Rule 19)"
                    )
    return out


def workspace_version() -> list[str]:
    text = (ROOT / "Cargo.toml").read_text()
    found = WORKSPACE_VERSION.search(text)
    if not found:
        return ["  Cargo.toml: no `[workspace.package] version` for members to inherit (V1)"]
    version = re.search(r'"([0-9.]+)"', found.group(0)).group(1)

    changelog = ROOT / "CHANGELOG.md"
    releases = RELEASE.findall(changelog.read_text()) if changelog.is_file() else []
    if not releases:
        return ["  CHANGELOG.md: no section `## <version> (<date>)` to record releases in (V3)"]
    if releases[0] != version:
        return [f"  CHANGELOG.md's newest version is {releases[0]}, Cargo.toml states {version} (V3)"]

    form = VERSION_FORM.match(version)
    if not form:
        return [f"  Cargo.toml version {version} is not MAJOR.MINOR.PATCH (V1)"]
    major, minor, patch = form.groups()
    if patch == "0":
        return []
    tag = f"v{major}.{minor}.0"
    shown = subprocess.run(["git", "show", f"refs/tags/{tag}:Cargo.toml"], cwd=ROOT,
                           capture_output=True, text=True)
    if shown.returncode != 0:
        return [f"  version {version} is a PATCH, and tag {tag} is not here to compare its rust-version with (V7)"]
    now, then = RUST_VERSION.search(text), RUST_VERSION.search(shown.stdout)
    now, then = (now.group(1) if now else "none"), (then.group(1) if then else "none")
    if now != then:
        return [f"  version {version} is a PATCH, and its rust-version {now} is not {tag}'s {then} (V7)"]
    return []


def fuzzer(packages: list[dict]) -> list[str]:
    if not UNTRUSTED_INPUT:
        return []
    manifest = ROOT / "fuzz" / "Cargo.toml"
    if not manifest.is_file():
        return [f"  fuzz/Cargo.toml is missing, and UNTRUSTED_INPUT lists {', '.join(UNTRUSTED_INPUT)} (T7)"]
    text = manifest.read_text()
    out = []
    if not re.search(r"^\[workspace\]", text, re.MULTILINE):
        out.append("  fuzz/Cargo.toml has no [workspace] table of its own (T7)")
    if not re.search(r"^\[\[bin\]\]", text, re.MULTILINE):
        out.append("  fuzz/Cargo.toml declares no target (T7)")
    places = {p["name"]: Path(p["manifest_path"]).parent for p in packages}
    for crate in UNTRUSTED_INPUT:
        if crate not in places:
            out.append(f"  UNTRUSTED_INPUT lists {crate}, which is no member (T7)")
            continue
        name = re.escape(crate)
        path = re.escape(os.path.relpath(places[crate], ROOT / "fuzz")) + "/?"
        inline = rf'^{name}\s*=\s*\{{[^}}\n]*path\s*=\s*"{path}"'
        table = rf'^\[dependencies\.{name}\]\s*\n(?:[^\[\n].*\n)*?path\s*=\s*"{path}"'
        if not re.search(f"{inline}|{table}", text, re.MULTILINE):
            out.append(f"  {crate} reads untrusted input and fuzz/Cargo.toml does not depend on it (T7)")
    return out


def main() -> int:
    failures = toolchain() + cargo_config() + workspace_version()
    if any("(V1)" in f for f in failures):
        # `cargo metadata` cannot read a workspace whose members inherit a
        # version that is not there, so report that before asking it.
        print("\n".join(failures))
        return 1
    packages = metadata()["packages"]
    for pkg in packages:
        failures += check_package(pkg)
    failures += fuzzer(packages)
    if failures:
        print("\n".join(failures))
        return 1
    print("  PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
