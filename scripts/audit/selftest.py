#!/usr/bin/env python3
"""The audit's own checks tried on cases of known answer (AUDITING.md, ADR-0012).

Each hand-written check of `scripts/audit/` and `scripts/hooks/` is run on a copy of the
working tree, `target/selftest/`, once as it is, where it must pass, and once with a
defect it exists to find, where it must fail; a guard is given a call it must let through
and one it must block. A check that passes a case it should fail, or fails one it should
pass, fails this, so that a check broken into passing everything is found in every gate.
Adapted from brodo's.

Not tried here: `project.py`, settings the rest read; `tests.py`, whose cases need the
workspace built again in the copy; `verify_compliance.sh`, whose
steps that call no script here were each shown to fail when written (ADR-0012's
amendments); the commit hooks' betterleaks calls, `pre-push` and `leak_input.py`,
likewise, the last two on a local bare repository.
"""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Callable, Optional

ROOT = Path(__file__).resolve().parent.parent.parent
COPY = ROOT / "target" / "selftest"
PY = sys.executable
MAIN = "src/main.rs"
LIST = "test-list.txt"
MESSAGE = "target/selftest-message"  # git-ignored, so the tree stays clean


def git(*args: str, cwd: Path = COPY) -> str:
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True,
                          check=True).stdout


def make_copy() -> None:
    """The working tree, tracked and untracked files git would commit, as one commit of
    a repository of its own, so that a case can be undone by a checkout."""
    shutil.rmtree(COPY, ignore_errors=True)
    COPY.mkdir(parents=True)
    git("init", "-q")
    names = git("ls-files", "-co", "--exclude-standard", "-z", cwd=ROOT).split("\0")
    for name in filter(None, names):
        source = ROOT / name
        if source.is_file():
            target = COPY / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
    git("add", "-A")
    git("-c", "user.name=selftest", "-c", "user.email=selftest@invalid",
        "commit", "-q", "--no-verify", "-m", "selftest")


def reset() -> None:
    """Back to the copy's first commit, which a case may have committed past, with no
    tag a case made."""
    git("reset", "-q", "--hard", git("rev-list", "--max-parents=0", "HEAD").strip())
    git("clean", "-fdq", "-e", "target")
    tags = git("tag", "-l").split()
    if tags:
        git("tag", "-d", *tags)


def append(path: str, text: str) -> Callable[[], None]:
    def edit() -> None:
        (COPY / path).parent.mkdir(parents=True, exist_ok=True)
        with open(COPY / path, "a", encoding="utf-8") as f:
            f.write(text)
    return edit


def replace(path: str, old: str, new: str) -> Callable[[], None]:
    def edit() -> None:
        file = COPY / path
        text = file.read_text()
        if old not in text:
            raise SystemExit(f"selftest: {path} no longer holds {old!r}; update the case")
        file.write_text(text.replace(old, new, 1))
    return edit


def stage(path: str, text: str) -> Callable[[], None]:
    def edit() -> None:
        append(path, text)()
        git("add", path)
    return edit


def staged(path: str, edit: Callable[[], None]) -> Callable[[], None]:
    """An edit to a tracked file, staged."""
    def run() -> None:
        edit()
        git("add", path)
    return run


def unlist(line: str) -> Callable[[], None]:
    """A test listed and committed, then its line taken out of the list and staged."""
    def edit() -> None:
        original = (COPY / LIST).read_text()
        append(LIST, line)()
        git("add", LIST)
        git("-c", "user.name=selftest", "-c", "user.email=selftest@invalid",
            "commit", "-q", "--no-verify", "-m", "selftest: list a test")
        (COPY / LIST).write_text(original)
        git("add", LIST)
    return edit


def tagged(tag: str, *edits: Callable[[], None]) -> Callable[[], None]:
    """The copy's commit tagged, then the edits made after it."""
    def edit() -> None:
        git("tag", tag)
        for each in edits:
            each()
    return edit


def message(text: str) -> Callable[[], None]:
    def edit() -> None:
        (COPY / MESSAGE).write_text(text)
    return edit


def hook_call(command: str) -> str:
    return json.dumps({"tool_name": "Bash", "tool_input": {"command": command}})


def clippy_finding(lint: str) -> str:
    return json.dumps({"reason": "compiler-message", "message": {
        "code": {"code": lint}, "level": "warning", "message": "selftest",
        "spans": [{"file_name": MAIN, "line_start": 1, "is_primary": True}]}})


SOURCE = [PY, "scripts/audit/source.py"]
GUARD = [PY, "scripts/hooks/git_guard.py"]
NOT_AN_APPLICATION = replace("scripts/audit/project.py", 'APPLICATIONS = ["rad"]', "APPLICATIONS = []")

# (name, command, its standard input as it is, its standard input with the defect, the
# defect made to the copy, the exit code expected with it, and text its output must hold
# with it, so that a failure for another reason is not taken for this one); as it is,
# every case exits 0.
Case = tuple[str, list[str], Optional[str], Optional[str], Callable[[], None], int, str]
CASES: list[Case] = [
    ("documents.py: a link that resolves to nothing",
     [PY, "scripts/audit/documents.py"], None, None,
     append("README.md", "\n[selftest](selftest-missing.md)\n"), 1, 'selftest-missing.md does not exist'),
    ("documents.py: a present document naming what ADR-0011 deleted",
     [PY, "scripts/audit/documents.py"], None, None,
     append("AUDITING.md", "\nThe WebAssembly host.\n"), 1, "names WebAssembly"),
    ("documents.py: a document not in English",
     [PY, "scripts/audit/documents.py"], None, None, append("README.md", "\n\u65e5\u672c\u8a9e\n"), 1,
     "not written in English"),
    ("documents.py: a dated past tense in a present-tense document",
     [PY, "scripts/audit/documents.py"], None, None, append("AGENTS.md", "\nOn 2026-01-01 this was the rule.\n"), 1,
     "dated past tense"),
    ("documents.py: a record the index does not name",
     [PY, "scripts/audit/documents.py"], None, None, append("docs/adr/0099-selftest.md", "# ADR-0099: selftest\n"), 1,
     "0099-selftest.md is not in the index"),
    ("documents.py: a rule naming an enforcer that does not exist",
     [PY, "scripts/audit/documents.py"], None, None,
     append("CODING.md", "\n| **99** | selftest | `scripts/audit/selftest-missing.py` |\n"), 1,
     "selftest-missing.py, which does not exist"),
    ("documents.py: a CLAUDE.md beside AGENTS.md",
     [PY, "scripts/audit/documents.py"], None, None, append("CLAUDE.md", "selftest\n"), 1, "would stop reading AGENTS.md"),
    ("workspace.py: a member outside the directories allowed",
     [PY, "scripts/audit/workspace.py"], None, None,
     replace("scripts/audit/project.py", 'MEMBER_DIRS = ["."]', "MEMBER_DIRS = []"), 1,
     "is outside [] (L1)"),
    ("workspace.py: a member not inheriting the lints",
     [PY, "scripts/audit/workspace.py"], None, None, replace("Cargo.toml", "[lints]\nworkspace = true\n", ""), 1,
     "does not declare `[lints] workspace = true`"),
    ("workspace.py: a member with a version of its own",
     [PY, "scripts/audit/workspace.py"], None, None,
     replace("Cargo.toml", "version.workspace = true", 'version = "0.10.0"'), 1,
     "does not take `version.workspace = true` (V1)"),
    ("workspace.py: a member outside the layer order",
     [PY, "scripts/audit/workspace.py"], None, None,
     replace("scripts/audit/project.py", 'LAYERS = ["rad"]', "LAYERS = []"), 1,
     "not in the layer order"),
    ("workspace.py: rustflags for every target",
     [PY, "scripts/audit/workspace.py"], None, None,
     append(".cargo/config.toml", '[build]\nrustflags = ["-Dwarnings"]\n'), 1,
     "sets rustflags for every target (Rule 19)"),
    ("workspace.py: rust-version and the pinned toolchain apart",
     [PY, "scripts/audit/workspace.py"], None, None, replace("Cargo.toml", 'rust-version = "1.97"', 'rust-version = "1.96"'), 1,
     "and the pinned channel 1.97.1 disagree"),
    ("workspace.py: a PATCH that changes rust-version",
     [PY, "scripts/audit/workspace.py"], None, None,
     tagged("v0.10.0",
            replace("Cargo.toml", 'version = "0.10.0"', 'version = "0.10.1"'),
            replace("CHANGELOG.md", "## 0.10.0 (", "## 0.10.1 (2026-12-13)\n\n## 0.10.0 ("),
            replace("Cargo.toml", 'rust-version = "1.97"', 'rust-version = "1.96"')), 1,
     "is not v0.10.0's"),
    ("workspace.py: a version the release record does not state",
     [PY, "scripts/audit/workspace.py"], None, None,
     replace("Cargo.toml", 'version = "0.10.0"', 'version = "0.10.1"'), 1, 'states 0.10.1 (V3)'),
    ("source.py: a file over 300 lines",
     SOURCE, None, None, append(MAIN, "\n" * 300), 1, 'over 300 (Rule 1)'),
    ("workspace.py: a crate reading untrusted input with no fuzz target",
     [PY, "scripts/audit/workspace.py"], None, None,
     replace("scripts/audit/project.py", "UNTRUSTED_INPUT = []", 'UNTRUSTED_INPUT = ["rad"]'), 1, 'fuzz/Cargo.toml is missing'),
    ("source.py: an assert in production code",
     SOURCE, None, None, append(MAIN, "\nfn selftest() { assert!(1 + 1 == 2); }\n"), 1, 'assert in production code (Rule 2)'),
    ("source.py: recursion without a bound",
     SOURCE, None, None, append(MAIN, "\nfn selftest(n: u8) -> u8 {\n    selftest(n)\n}\n"), 1, 'without a stated bound (Rule 15)'),
    ("source.py: an exception for a lint no rule lets one cover",
     SOURCE, None, None,
     append(MAIN, '\n#[expect(clippy::dbg_macro, reason = "selftest")]\nfn selftest() {}\n'), 1, 'may not be excepted (Rule 19)'),
    ("source.py: a test module inline in a production file",
     SOURCE, None, None, append(MAIN, "\n#[cfg(test)]\nmod tests {}\n"), 1, 'not above `mod tests;` (T1)'),
    ("source.py: a tests.rs no module declares",
     SOURCE, None, None, append("src/selftest/tests.rs", "fn selftest() {}\n"), 1, 'not declared by its parent module (T1)'),
    ("source.py --errors: a String as an error outside an application",
     [*SOURCE, "--errors"], None, None,
     lambda: (NOT_AN_APPLICATION(),
              append(MAIN, "\nfn selftest() -> Result<(), String> { Ok(()) }\n")()), 1, 'no type of its own (Rule 8)'),
    ("source.py --errors: errors filtered away",
     [*SOURCE, "--errors"], None, None,
     append(MAIN, "\nfn selftest(v: Vec<Result<u8, u8>>) -> Vec<u8> {\n"
                  "    v.into_iter().filter_map(Result::ok).collect()\n}\n"), 1, 'filtered away (Rule 9)'),
    ("source.py --ignores: an ignore with no reason",
     [*SOURCE, "--ignores"], None, None,
     append(MAIN, "\n#[test]\n#[ignore]\nfn selftest() {}\n"), 1, 'without naming what it needs (T3)'),
    ("mutants.py: an exclusion with no reason",
     [PY, "scripts/audit/mutants.py"], None, None,
     replace(".cargo/mutants.toml", "exclude_re = [\n", "exclude_re = [\n    'selftest',\n"), 1, 'no comment above saying why'),
    ("mutants.py: an exclusion that matches no mutant",
     [PY, "scripts/audit/mutants.py"], None, None,
     replace(".cargo/mutants.toml", "exclude_re = [\n",
             "exclude_re = [\n    # selftest\n    'selftest_matches_nothing',\n"), 1,
     "matches no mutant"),
    ("source.py --ignores: a test's directory named outside the scratch helper",
     [*SOURCE, "--ignores"], None, None,
     append(MAIN, "\nfn selftest() -> std::path::PathBuf {\n    std::env::temp_dir()\n}\n"), 1, 'only src/scratch.rs may name it (T15)'),
    ("paths.py: a relative path out of the project",
     [PY, "scripts/audit/paths.py"], None, None,
     append("README.md", "\n[selftest](../../selftest.md)\n"), 1, 'leads outside the project'),
    ("lint_filter.py: a finding of a named lint",
     [PY, "scripts/audit/lint_filter.py", "clippy::panic"],
     json.dumps({"reason": "build-finished", "success": True}),
     clippy_finding("clippy::panic"), lambda: None, 1, '(clippy::panic)'),
    ("commit_msg_check.py: a rule changed with no record",
     [PY, "scripts/hooks/commit_msg_check.py", MESSAGE], None, None,
     stage("CODING.md", "\nselftest\n"), 1, 'this changes a rule (CODING.md)'),
    ("commit_msg_check.py: a test removed from test-list.txt with no record",
     [PY, "scripts/hooks/commit_msg_check.py", MESSAGE], None, None,
     unlist("bin rad tests::selftest\n"), 1, 'a test removed from a test-list.txt'),
    ("commit_msg_check.py: a box ticked with ROADMAP.md section 1 as it was",
     [PY, "scripts/hooks/commit_msg_check.py", MESSAGE], None, None,
     staged("ROADMAP.md", replace("ROADMAP.md", "- [ ] ", "- [x] ")), 1, 'this ticks a box in ROADMAP.md'),
    ("commit_msg_check.py: a record added with ROADMAP.md section 1 as it was",
     [PY, "scripts/hooks/commit_msg_check.py", MESSAGE], None, None,
     stage("docs/adr/0099-selftest.md", "# ADR-0099: selftest\n"), 1, 'this adds docs/adr/0099-selftest.md'),
    ("commit_msg_check.py: a message not in English",
     [PY, "scripts/hooks/commit_msg_check.py", MESSAGE], None, None,
     message("規則を変える\n"), 1, 'must be in English'),
    ("git_guard.py: a push of a branch other than main",
     GUARD, hook_call("git push origin main"), hook_call("git push origin selftest"),
     lambda: None, 2, "git push other than origin's main"),
    ("git_guard.py: a push with an option",
     GUARD, hook_call("git push origin v0.11.0"), hook_call("git push --force origin main"),
     lambda: None, 2, "git push other than origin's main"),
    ("git_guard.py: a commit past the hooks",
     GUARD, hook_call('git commit -m "selftest --no-verify"'),
     hook_call('git commit --no-verify -m "selftest"'), lambda: None, 2, 'skipping the commit hooks'),
    ("git_guard.py: core.hooksPath changed",
     GUARD, hook_call("git config core.hooksPath scripts/hooks"),
     hook_call("git -c core.hooksPath=/dev/null commit -m selftest"), lambda: None, 2, 'changing core.hooksPath'),
    ("git_guard.py: git's configuration changed",
     GUARD, hook_call("git config user.name"), hook_call("git config alias.p push"),
     lambda: None, 2, "changing git's configuration"),
    ("git_guard.py: a commit made by plumbing",
     GUARD, hook_call("git cat-file -p HEAD"), hook_call("git commit-tree HEAD^{tree}"),
     lambda: None, 2, 'by plumbing, which runs no hook'),
    ("rss_guard.py: a process past its memory",
     [PY, "scripts/audit/rss_guard.py", PY, "-c", "import sys; exec(sys.stdin.read())"],
     "import time; time.sleep(0.5)", "x = bytearray(256 << 20); import time; time.sleep(2)",
     lambda: None, 137, 'limit 64 MiB'),
]


def run(command: list[str], stdin: Optional[str]) -> tuple[int, str]:
    done = subprocess.run(command, cwd=COPY, input=stdin, capture_output=True, text=True,
                          env=dict(os.environ, RSS_GUARD_MIB="64"), check=False)
    return done.returncode, done.stdout + done.stderr


def main() -> int:
    make_copy()
    failures = []
    for name, command, clean_input, broken_input, defect, code, reason in CASES:
        reset()
        (COPY / MESSAGE).parent.mkdir(parents=True, exist_ok=True)
        (COPY / MESSAGE).write_text("Change a rule\n")
        clean, _ = run(command, clean_input)
        defect()
        broken, output = run(command, clean_input if broken_input is None else broken_input)
        if clean != 0 or broken != code:
            failures.append(f"  FAIL: {name}: exit {clean} as it is (0 expected), "
                            f"{broken} with the defect ({code} expected)")
        elif reason not in output:
            failures.append(f"  FAIL: {name}: failed, but its output does not hold "
                            f"{reason!r}: {output.strip()[-160:]}")
    reset()
    if failures:
        print("\n".join(failures))
        return 1
    print(f"  PASS ({len(CASES)} checks, each passing as it is and failing on its defect, "
          "for its reason)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
