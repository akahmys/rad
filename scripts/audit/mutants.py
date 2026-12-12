#!/usr/bin/env python3
"""Mutation testing before a milestone closes (TESTING.md T11, ADR-0012).

With no argument, the gate's check of `.cargo/mutants.toml`, which holds the exclusions
and nothing else: one `exclude_re = [` block, each pattern a single-quoted string on a
line of its own under a comment saying why the mutants it matches are equivalent, or
`# As above.` for the comment before; and each pattern excludes at least one mutant, by
cargo-mutants' own regex engine. A pattern that matches nothing is stale, like an
unfulfilled `#[expect]`.

With `--run [ARGS…]`, the milestone's run: `cargo mutants --workspace` behind
`rss_guard.py`, its tests built at opt-level 1, its copies of the tree and its report
under `target/mutants/`. It fails when a mutant is missed; when one timed out before any
test failed, since only a failed test shows the timeout was the mutant's doing; when the
unmutated baseline failed or was not built so; when the guard logged nothing; and, but
with `--iterate`, unless the report holds every mutant `cargo mutants --list` gives with
ARGS, a list of none failing. ARGS go to cargo-mutants (`-f <file>`, `--iterate`).

With `--run --patient`, the mutants the last report shows timing out before any test
failed run again, alone, under `PATIENT_TIMEOUT` seconds each: one caught is killed; one
whose tests all pass is only slower, and is listed in `.cargo/mutants.toml` as equivalent
with that reason; one still timing out fails. The verdict is the last report's missed
mutants and the patient run's.

brodo's, cut to its core: its exclusions' kinds and the promise each names, and its
sharded reports, were not taken (ADR-0012). Any other argument is refused.
"""

import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CONFIG = ROOT / ".cargo" / "mutants.toml"
OUT = ROOT / "target" / "mutants"
PATIENT_OUT = OUT / "patient"
GUARD = ROOT / "scripts" / "audit" / "rss_guard.py"
# The file holds the exclusions only, so that a setting of the run, which is a rule, is
# changed here with a record: one `exclude_re = [` line, its patterns and comments, a
# `]`, and outside them blank lines and comments alone.
OPENING = "exclude_re = ["
# brodo's values: 1 GiB, thirty times its unmutated suite's largest peak; two jobs, since
# four with no guard took its machine down; a timeout twice the unmutated suite's time.
GUARD_MIB = 1024
JOBS = 2
TIMEOUT_MULTIPLIER = "2.0"
# The patient run's timeout, in seconds.
PATIENT_TIMEOUT = "1800"
# The tests built at opt-level 1, debug assertions and overflow checks kept: in brodo,
# every mutant's outcome the same as unoptimized, in a quarter of the time.
OPTIMIZED = "--config=profile.test.opt-level=1"


def patterns() -> tuple[list[str], list[str]]:
    """The `exclude_re` patterns, and what is wrong with how they are written."""
    lines = CONFIG.read_text().splitlines()
    starts = [i for i, l in enumerate(lines) if l.strip() == OPENING]
    if len(starts) != 1:
        return [], [f"  .cargo/mutants.toml: no single '{OPENING}' line"]
    ends = [i for i, l in enumerate(lines) if i > starts[0] and l.strip() == "]"]
    inside = range(starts[0], ends[0] + 1) if ends else range(starts[0], len(lines))
    settings = [n for n, l in enumerate(lines, start=1)
                if n - 1 not in inside and l.strip() and not l.strip().startswith("#")]
    if settings:
        return [], [f"  .cargo/mutants.toml:{n}: a setting; only 'exclude_re' belongs here, "
                    "the run's settings are in mutants.py" for n in settings]
    found, errors = [], []
    comment: list[str] = []
    for n, raw in enumerate(lines[starts[0] + 1:], start=starts[0] + 2):
        line = raw.strip()
        if line == "]":
            return found, errors
        if line.startswith("#"):
            comment.append(line)
            continue
        if not (line.startswith("'") and line.endswith("',") and line.count("'") == 2):
            errors.append(f"  .cargo/mutants.toml:{n}: not a single-quoted pattern on its own line")
        elif not comment:
            errors.append(f"  .cargo/mutants.toml:{n}: no comment above saying why it is equivalent")
        else:
            found.append(line[1:-2])
        comment = []
    return found, errors + ["  .cargo/mutants.toml: 'exclude_re' is not closed"]


def count(*args: str) -> int:
    out = subprocess.run(
        ["cargo", "mutants", "--workspace", "--list", "--no-config", *args],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout
    return len(out.splitlines())


def check() -> int:
    found, errors = patterns()
    every = count()
    for p in found:
        if count("--exclude-re", p) == every:
            errors.append(f"  .cargo/mutants.toml: matches no mutant: '{p}'")
    if errors:
        print("\n".join(errors))
        return 1
    print(f"  PASS ({len(found)} patterns, each with its reason and a mutant; {every} mutants)")
    return 0


def host() -> str:
    out = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
    return next(l.split()[1] for l in out.splitlines() if l.startswith("host:"))


def mutants(args: list[str], out: Path) -> None:
    """Runs cargo-mutants over the workspace behind the guard, writing to `out`."""
    tmp = ROOT / "target" / "mutants-tmp"
    shutil.rmtree(tmp, ignore_errors=True)
    tmp.mkdir(parents=True)
    out.mkdir(parents=True, exist_ok=True)
    log = out / "rss_guard.log"
    log.unlink(missing_ok=True)
    env = dict(os.environ)
    env[f"CARGO_TARGET_{host().upper().replace('-', '_')}_RUNNER"] = str(GUARD)
    env["RSS_GUARD_MIB"] = str(GUARD_MIB)
    env["RSS_GUARD_LOG"] = str(log)
    env["TMPDIR"] = str(tmp)
    subprocess.run(["cargo", "mutants", "--workspace", f"--cargo-arg={OPTIMIZED}",
                    "-j", str(JOBS), "-o", str(out), *args], cwd=ROOT, env=env, check=False)


def guarded(out: Path) -> list[str]:
    log = out / "rss_guard.log"
    if not (log.exists() and log.read_text().strip()):
        return ["  rss_guard.py logged nothing: the test binaries ran unguarded"]
    return []


def run(args: list[str]) -> int:
    if args[:1] == ["--patient"]:
        return patient(args[1:])
    # The list first: a run of nothing shows nothing, and is not started.
    listed = listing(args)
    if not listed:
        return report(["  cargo mutants --list gives no mutant with these arguments"])
    mutants(["--timeout-multiplier", TIMEOUT_MULTIPLIER, *args], OUT)
    out = OUT / "mutants.out"
    # `--iterate` leaves out the mutants an earlier run caught.
    whole = [] if "--iterate" in args else unreported(out, listed)
    return report(verdict(out) + guarded(OUT) + whole)


def escaped(name: str) -> str:
    """A mutant's name as a regex matching it alone; a space needs no escape."""
    return re.sub(r"([\\.+*?()|\[\]{}^$#&\-~])", r"\\\1", name)


def patient(args: list[str]) -> int:
    """The last report's unexplained timeouts, run again under `PATIENT_TIMEOUT`."""
    if args:
        return report([f"  --patient takes no argument: {' '.join(args)}"])
    before = verdict(OUT / "mutants.out")
    prefix = "  timed out before any test failed: "
    missed = [f for f in before if not f.startswith(prefix)]
    slow = [f.removeprefix(prefix) for f in before if f.startswith(prefix)]
    if not slow:
        return report(missed)
    pattern = "^(" + "|".join(escaped(n) for n in slow) + ")$"
    mutants(["--timeout", PATIENT_TIMEOUT, "--re", pattern], PATIENT_OUT)
    written = PATIENT_OUT / "mutants.out" / "outcomes.json"
    if not written.exists():
        return report(missed + ["  the patient run wrote no report"])
    rerun = json.loads(written.read_text())["outcomes"]
    failures = baseline(rerun) + optimized(written.parent, rerun)
    names = {o["scenario"]["Mutant"]["name"] for o in rerun if o["scenario"] != "Baseline"}
    lost = [n for n in slow if n not in names]
    if lost:
        failures.append(f"  not run again, {len(lost)} timeouts, such as: {lost[0]}")
    for o in rerun:
        if o["scenario"] == "Baseline":
            continue
        name = o["scenario"]["Mutant"]["name"]
        # `--re` lets a deleted struct field through, whatever its name: only the named count.
        if name not in slow:
            continue
        if o["summary"] == "MissedMutant":
            failures.append(f"  only slower, its tests passing: {name}")
        elif o["summary"] == "Timeout":
            failures.append(f"  still timing out after {PATIENT_TIMEOUT} s: {name}")
    print(f"  {len(slow)} timeouts run again, under {PATIENT_TIMEOUT} s each")
    return report(missed + failures + guarded(PATIENT_OUT))


def baseline(reported: list[dict]) -> list[str]:
    """A failed or missing unmutated baseline, without which no mutant shows anything."""
    base = [o for o in reported if o["scenario"] == "Baseline"]
    if not base:
        return ["  no unmutated baseline: no mutant was tested against a passing tree"]
    if any(o["summary"] != "Success" for o in base):
        return ["  the unmutated baseline failed: no mutant was tested"]
    return []


def optimized(out: Path, reported: list[dict]) -> list[str]:
    """A baseline whose tests were not built with `OPTIMIZED`, which every mutant's were
    not either: its times and timeouts are not the run's."""
    for o in reported:
        if o["scenario"] != "Baseline":
            continue
        text = (out / o["log_path"]).read_text(errors="replace")
        commands = [l for l in text.splitlines()
                    if l.startswith("*** ") and re.search(r"\bcargo test\b", l)]
        if not commands or any(OPTIMIZED not in c.split() for c in commands):
            return [f"  the baseline's tests were not built with {OPTIMIZED}: {out}"]
    return []


def listing(args: list[str]) -> list[str]:
    """The mutants `cargo mutants --list` gives over the workspace with ARGS."""
    return subprocess.run(
        ["cargo", "mutants", "--list", "--workspace", *args],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout.splitlines()


def unreported(out: Path, listed: list[str]) -> list[str]:
    """The mutants listed that the report does not hold: a run cut off."""
    reported = {o["scenario"]["Mutant"]["name"] for o in outcomes(out)}
    missing = [n for n in listed if n not in reported]
    print(f"  {len(listed) - len(missing)} of {len(listed)} mutants listed are reported")
    if not missing:
        return []
    return [f"  in no report, {len(missing)} mutants, such as: {missing[0]}"]


def outcomes(out: Path) -> list[dict]:
    """A report's mutants' outcomes, the baseline left out."""
    written = out / "outcomes.json"
    if not written.exists():
        return []
    return [o for o in json.loads(written.read_text())["outcomes"] if o["scenario"] != "Baseline"]


def verdict(out: Path) -> list[str]:
    """What a cargo-mutants report shows was not caught."""
    written = out / "outcomes.json"
    if not written.exists():
        return [f"  no report at {out.relative_to(ROOT)}"]
    every = json.loads(written.read_text())["outcomes"]
    failures = baseline(every) + optimized(out, every)
    reported = outcomes(out)
    for o in reported:
        name = o["scenario"]["Mutant"]["name"]
        if o["summary"] == "MissedMutant":
            failures.append(f"  missed: {name}")
        elif o["summary"] == "Timeout":
            text = (out / o["log_path"]).read_text(errors="replace")
            if not any(l.startswith("test ") and l.endswith(" ... FAILED") for l in text.splitlines()):
                failures.append(f"  timed out before any test failed: {name}")
    print(f"  {len(reported)} mutants reported")
    return failures


def report(failures: list[str]) -> int:
    if failures:
        print("\n".join(failures))
        print("  kill each with a test (T4), or list it in .cargo/mutants.toml with its reason")
        return 1
    print("  PASS (none missed)")
    return 0


def main() -> int:
    if shutil.which("cargo-mutants") is None:
        print("  cargo-mutants is not installed: cargo install --locked cargo-mutants")
        return 1
    args = sys.argv[1:]
    if not args:
        return check()
    if args[:1] == ["--run"]:
        return run(args[1:])
    print("  usage: mutants.py [--run [--patient] [ARGS]]")
    return 2


if __name__ == "__main__":
    sys.exit(main())
