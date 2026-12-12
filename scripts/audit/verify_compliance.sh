#!/bin/bash
# The gate (AUDITING.md). Runs every mechanical check on CODING.md and
# TESTING.md, then the tests, and ends `=== AUDIT PASSED ===` or
# `=== AUDIT FAILED ===`. Each step is one `echo "[...]"` line, so the step list
# in AUDITING.md can be derived from this file:
#
#   grep -E '^echo "\[' scripts/audit/verify_compliance.sh
set -u
cd "$(dirname "$0")/../.." || exit 1

# A neutral environment: no user configuration can switch a lint off.
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CLIPPY_CONF_DIR RUSTDOCFLAGS

ERROR=0
fail() { echo "  FAIL: $*"; ERROR=1; }

for tool in cargo cargo-deny cargo-mutants betterleaks python3 git; do
    command -v "$tool" >/dev/null 2>&1 || { echo "missing tool: $tool"; exit 1; }
done

# The project's own settings (scripts/audit/project.py).
setting() { python3 scripts/audit/project.py "$1"; }

# A pass is recorded for the commit only when the tree held no change from the
# gate's start to its end, so that scripts/hooks/pre-push lets through what the
# gate ran on (ADR-0012).
clean_at_start=$(git status --porcelain 2>/dev/null)
head_at_start=$(git rev-parse -q --verify HEAD 2>/dev/null)

echo "=== audit ==="

echo "[Toolchain] rust-version, the pin and the running compiler agree..."
pin=$(sed -nE 's/^channel = "([0-9.]+)"/\1/p' rust-toolchain.toml)
stated=$(sed -nE 's/^rust-version = "([0-9.]+)"/\1/p' Cargo.toml)
running=$(rustc --version | awk '{print $2}')
if [[ "$pin" != "$stated"* ]]; then fail "rust-version $stated, pin $pin"
elif [ "$running" != "$pin" ]; then fail "rustc $running runs, $pin is pinned"
else echo "  PASS ($pin)"; fi

echo "[Rules 11, 19, 23, L1, V1, V3, V7, T7] Members, lint inheritance, layer order, toolchain, rustflags, one version, the changelog, rust-version within a MINOR, fuzzer..."
python3 scripts/audit/workspace.py || ERROR=1

echo "[Rules 1, 4, 6, 7, 9, 10, 16, 17, 18, 19] cargo clippy --workspace --all-targets -D warnings..."
clippy_out=$(cargo clippy --workspace --all-targets --quiet -- -D warnings 2>&1)
clippy_status=$?
# A clippy.toml path that resolves to nothing is a warning `-D warnings` does
# not promote, so the ban silently does nothing.
if grep -q "does not refer to a" <<<"$clippy_out"; then
    grep -A2 "does not refer to a" <<<"$clippy_out"; fail "clippy.toml names a path that does not exist"
elif [ $clippy_status -ne 0 ]; then
    grep -E "^(error|warning)" <<<"$clippy_out" | sort -u | head -20; fail "clippy"
else echo "  PASS"; fi

# Rule 2 applies to production code only, so it runs apart from the clippy step
# above, on the default targets, libraries and binaries without their tests
# (`--lib` fails on a package that has none). It warns rather than
# denies, and fails if clippy does not finish: a finding that stopped one crate's
# build would leave the crates above it unlinted. The workspace lints fire here
# too; lint_filter.py keeps the step to its own.
echo "[Rule 2] No panic in production code..."
if json=$(cargo clippy --workspace --all-features --quiet --message-format=json -- \
        -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic \
        -W clippy::unreachable -W clippy::todo -W clippy::unimplemented 2>/dev/null); then
    python3 scripts/audit/lint_filter.py clippy::unwrap_used clippy::expect_used \
        clippy::panic clippy::unreachable clippy::todo clippy::unimplemented <<<"$json" || ERROR=1
else fail "clippy did not finish on the workspace"; fi

echo "[Rules 1, 2, 15, 19, T1] File length, no assert!, no unbounded recursion, exceptions only for listed lints, tests in tests.rs..."
python3 scripts/audit/source.py || ERROR=1

echo "[Rules 8, 9] No String or anyhow errors outside an application crate, no errors filtered away..."
python3 scripts/audit/source.py --errors || ERROR=1

echo "[Rule 10] cargo fmt --all --check..."
if cargo fmt --all --check >/dev/null 2>&1; then echo "  PASS"
else cargo fmt --all --check 2>&1 | grep '^Diff in' | sort -u; fail "run 'cargo fmt --all'"; fi

echo "[Rule 13] cargo deny check (licences, advisories, bans, sources)..."
# Advisories need the database fetched, so this fails offline (deny.toml).
if out=$(cargo deny check 2>&1); then echo "  PASS"
else grep -E "^error" <<<"$out" | head -20; fail "cargo deny"; fi

echo "[Docs] Language, tense, links, the record index, no CLAUDE.md..."
python3 scripts/audit/documents.py || ERROR=1

echo "[Rule 10] cargo doc --no-deps -D warnings..."
if out=$(RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --quiet 2>&1); then echo "  PASS"
else grep -E "^(error|warning)" <<<"$out" | sort -u | head -20; fail "cargo doc"; fi

echo "[Rule 14] Secrets, personal data and paths outside the project..."
BEFORE=$ERROR; ERROR=0
# The install step, which a clone has to run once (ADR-0005). Without it the
# version-controlled hooks never run and a commit goes unscanned.
[ "$(git config core.hooksPath)" = "scripts/hooks" ] \
    || fail "the commit hooks are not installed: git config core.hooksPath scripts/hooks"
rules=$(betterleaks config check 2>&1 | sed -nE 's/^OK: ([0-9]+) rules.*/\1/p')
[ "${rules:-0}" -ge 100 ] || fail "betterleaks loaded ${rules:-no} rules; is [extend] missing from .betterleaks.toml?"
# Tracked files, not the whole working tree. Rule 14 is about what is
# committed, and `betterleaks dir .` also reads git-ignored files — on this
# machine `.claude/settings.local.json`, where Claude Code keeps per-machine
# permission grants, which carry 15 absolute home paths and cannot be committed.
# Coverage is still whole: tracked content here, staged content in the
# pre-commit hook, and the history below.
scan_tracked() {   # $1: an optional -c config argument set
    git ls-files -z | xargs -0 betterleaks dir --no-banner --redact "$@" >/dev/null 2>&1
}
scan_tracked \
    || fail "a secret or an outside path in a tracked file; run: git ls-files -z | xargs -0 betterleaks dir --redact"
out=$(python3 scripts/audit/paths.py) || { echo "$out"; ERROR=1; }

# The repository's own rules, over tracked content and over the history. These
# run whatever else is or is not available.
if git rev-parse --verify -q HEAD >/dev/null; then
    # The history, not only the tip: a commit made with --no-verify skipped the
    # hook, and a secret removed from the tip is still published.
    betterleaks git . --no-banner --redact >/dev/null 2>&1 \
        || fail "a secret or a path outside the project in the history"
fi

# The personal rules name a person, so they are deliberately outside the
# repository (AUDITING.md section 2) and a CI runner has no copy.
PERSONAL="${PERSONAL_LEAKS:-$HOME/.config/betterleaks/personal.toml}"
if [ -f "$PERSONAL" ]; then
    scan_tracked -c "$PERSONAL" || fail "personal data in a tracked file"
    if git rev-parse --verify -q HEAD >/dev/null; then
        betterleaks git . --no-banner --redact -c "$PERSONAL" >/dev/null 2>&1 \
            || fail "personal data in the history"
        git log --format='%an%n%ae%n%cn%n%ce%n%B' \
            | betterleaks stdin --no-banner --redact -c "$PERSONAL" >/dev/null 2>&1 \
            || fail "personal data in a commit message or author"
    fi
elif [ -n "${CI:-}" ]; then
    # Skipped rather than failed, and said out loud: a CI pass is weaker than a
    # local one by exactly these three scans, and the local gate runs before a
    # change lands. The repository's own rules above ran either way.
    echo "  NOTE: no personal rules and CI is set, so the three personal-data"
    echo "        scans are skipped. A CI pass is weaker than a local one by"
    echo "        exactly those, and by nothing else."
else
    fail "no personal rules at \$PERSONAL_LEAKS or the default (AUDITING.md section 2)"
fi
[ $ERROR -eq 0 ] && echo "  PASS"
[ $BEFORE -eq 0 ] || ERROR=1

echo "[T3, T15] No test switched off without naming what it needs, nor writing outside its own directory..."
python3 scripts/audit/source.py --ignores || ERROR=1

echo "[T11] The mutation run's exclusions: each with its reason, each matching a mutant..."
python3 scripts/audit/mutants.py || ERROR=1

echo "[Selftest] Each script's check passes the tree and fails a planted defect..."
python3 scripts/audit/selftest.py || ERROR=1

# The list is held before the tests run, and its failure ends the gate there,
# as brodo's does: the tests are not run against a list that is not theirs.
echo "[T2] Every test is in its member's test-list.txt, and every listed test exists..."
if ! python3 scripts/audit/tests.py; then
    echo "  The tests are not run until the list is mended: python3 scripts/audit/tests.py --update"
    echo "=== AUDIT FAILED ==="; exit 1
fi

# Each test binary behind rss_guard.py, so that a test that runs away is killed
# rather than taking the machine down; doctests run without it, rustdoc taking
# no runner (ADR-0012).
echo "[Gate] cargo test --workspace, each binary under a memory and CPU limit..."
guard_log=target/rss_guard-gate.log; rm -f "$guard_log"
host=$(rustc -vV | sed -nE 's/^host: //p' | tr 'a-z-' 'A-Z_')
if out=$(env "CARGO_TARGET_${host}_RUNNER=$PWD/scripts/audit/rss_guard.py" \
        RSS_GUARD_MIB="$(setting TEST_GUARD_MIB)" \
        RSS_GUARD_CPU_SECONDS="$(setting TEST_GUARD_CPU_SECONDS)" \
        RSS_GUARD_LOG="$PWD/$guard_log" cargo test --workspace --no-fail-fast --quiet 2>&1); then
    passed=$(grep -oE 'test result: ok\. [0-9]+ passed' <<<"$out" | awk '{s += $4} END {print s + 0}')
    guarded=$(wc -l <"$guard_log" 2>/dev/null | tr -d ' ')
    if [ "${guarded:-0}" -eq 0 ]; then fail "rss_guard.py logged nothing: the test binaries ran unguarded"
    else echo "  PASS ($passed tests, $guarded binaries guarded)"; fi
else grep -E "^test .* FAILED|^error|panicked|^rss_guard" <<<"$out" | head -20; fail "cargo test"; fi

if [ $ERROR -ne 0 ]; then echo "=== AUDIT FAILED ==="; exit 1; fi
if [ -z "$clean_at_start" ] && [ -n "$head_at_start" ] && [ -z "$(git status --porcelain)" ] \
        && [ "$(git rev-parse HEAD)" = "$head_at_start" ]; then
    mkdir -p target/gate-passed && : >"target/gate-passed/$head_at_start"
    echo "  Recorded a pass at $head_at_start for scripts/hooks/pre-push"
else
    echo "  No pass recorded: the tree changed or held changes, so a push of HEAD is refused"
fi
echo "=== AUDIT PASSED ==="
