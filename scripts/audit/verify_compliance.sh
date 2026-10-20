#!/bin/bash
# The gate (AUDITING.md). Runs every mechanical check on CODING.md and
# TESTING.md, then the tests, and ends `=== AUDIT PASSED ===` or
# `=== AUDIT FAILED ===`. Each step is one `echo "[...]"` line, so the step list
# in AUDITING.md can be derived from this file:
#
#   grep -E '^echo "\[' scripts/audit/verify_compliance.sh
set -u
cd "$(dirname "$0")/../.." || exit 1

# A neutral environment, but not an empty RUSTFLAGS. The template exports
# RUSTFLAGS="" so no user configuration can switch a lint off; here that would
# also override `.cargo/config.toml`'s `target.wasm32-wasip2.rustflags`, which
# the component build needs, and the wasm step would fail for a reason that is
# not a rule violation. Unsetting keeps a user's environment out while leaving
# the repository's own configuration in force, and `workspace.py` is what holds
# that configuration to one allowed entry.
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CLIPPY_CONF_DIR RUSTDOCFLAGS

ERROR=0
fail() { echo "  FAIL: $*"; ERROR=1; }

for tool in cargo cargo-deny betterleaks python3 git; do
    command -v "$tool" >/dev/null 2>&1 || { echo "missing tool: $tool"; exit 1; }
done

# The project's own settings (scripts/audit/project.py).
setting() { python3 scripts/audit/project.py "$1"; }
WASM_TARGET=wasm32-wasip2
WASM_PKGS=$(cargo metadata --no-deps --format-version 1 | python3 -c \
    'import sys,json;print(" ".join("-p "+p["name"] for p in json.load(sys.stdin)["packages"] if "/ext/" in p["manifest_path"] or "/modules/" in p["manifest_path"]))')

echo "=== audit ==="

echo "[Toolchain] rust-version, the pin and the running compiler agree..."
pin=$(sed -nE 's/^channel = "([0-9.]+)"/\1/p' rust-toolchain.toml)
stated=$(sed -nE 's/^rust-version = "([0-9.]+)"/\1/p' Cargo.toml)
running=$(rustc --version | awk '{print $2}')
if [[ "$pin" != "$stated"* ]]; then fail "rust-version $stated, pin $pin"
elif [ "$running" != "$pin" ]; then fail "rustc $running runs, $pin is pinned"
else echo "  PASS ($pin)"; fi

echo "[Rules 11, 19, 23, L1, V1, V3] Members, lint inheritance, layer order, toolchain, rustflags, one version, release record..."
python3 scripts/audit/workspace.py || ERROR=1

echo "[Rules 7, 10, 17, 18] cargo clippy --workspace --all-targets -D warnings..."
clippy_out=$(cargo clippy --workspace --all-targets --quiet -- -D warnings 2>&1)
clippy_status=$?
# A clippy.toml path that resolves to nothing is a warning `-D warnings` does
# not promote, so the ban silently does nothing. There is no clippy.toml yet;
# this guard is here for when Rule 6 adds one.
if grep -q "does not refer to a" <<<"$clippy_out"; then
    grep -A2 "does not refer to a" <<<"$clippy_out"; fail "clippy.toml names a path that does not exist"
elif [ $clippy_status -ne 0 ]; then
    grep -E "^(error|warning)" <<<"$clippy_out" | sort -u | head -20; fail "clippy"
else echo "  PASS"; fi

echo "[Rule 22] cargo build and clippy --target $WASM_TARGET over modules/ and ext/..."
# The build is not only Rule 22's. 33 integration tests load
# `target/$WASM_TARGET/debug/*.wasm`, and `cargo clippy` type-checks without
# emitting a component, so without this the test step below runs against
# whatever artifacts happen to be on disk — which is the "it passed locally"
# the gate exists to close. The packages are derived from the workspace rather
# than listed: `ci.yml` records a hand-written list drifting three times.
# shellcheck disable=SC2086
if ! build_out=$(cargo build --target "$WASM_TARGET" $WASM_PKGS --quiet 2>&1); then
    grep -E "^(error|warning)" <<<"$build_out" | sort -u | head -20
    fail "cargo build on $WASM_TARGET"
# shellcheck disable=SC2086
elif ! wasm_out=$(cargo clippy --target "$WASM_TARGET" $WASM_PKGS --quiet -- -D warnings 2>&1); then
    grep -E "^(error|warning)" <<<"$wasm_out" | sort -u | head -20
    fail "clippy on $WASM_TARGET"
else
    echo "  PASS ($(($(wc -w <<<"$WASM_PKGS")/2)) packages, components written to target/$WASM_TARGET/debug)"
fi

echo "[Rule 10] cargo fmt --all --check..."
if cargo fmt --all --check >/dev/null 2>&1; then echo "  PASS"
else cargo fmt --all --check 2>&1 | grep '^Diff in' | sort -u; fail "run 'cargo fmt --all'"; fi

echo "[Rule 13] cargo deny check licenses bans sources..."
# Not `advisories`: deny.toml leaves vulnerability scanning off by a decision
# recorded there, and 36 are outstanding (ROADMAP.md section 4). Turning it on
# is a rule change, not something this script should do quietly.
if out=$(cargo deny check licenses bans sources 2>&1); then echo "  PASS"
else grep -E "^error" <<<"$out" | head -20; fail "cargo deny"; fi

echo "[Docs] Language, tense, links, the record index, no CLAUDE.md..."
python3 scripts/audit/documents.py || ERROR=1
# Not `cargo doc -D warnings`: four public doc comments link to private items,
# all of them older than this gate (ROADMAP.md section 4). It joins the step
# above with the unit that fixes them.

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

echo "[T1, T3] Companion test files declared, and no test switched off..."
# T3: an `#[ignore]` must say what the repository lacks, so a disabled test
# cannot hide as a plain attribute.
ignores=$(git ls-files '*.rs' | xargs grep -n '#\[ignore' 2>/dev/null \
    | grep -v '#\[ignore = "needs ' || true)
# T1: every `tests.rs` under `src/` is declared by its parent module, so a
# companion file cannot sit there unreached.
undeclared=$(python3 - <<'PY'
import pathlib, re, subprocess
root = pathlib.Path(".")
tracked = subprocess.run(["git", "ls-files"], capture_output=True, text=True).stdout.split()
for name in (f for f in tracked if f.startswith("src/") and f.endswith("/tests.rs")):
    parent = pathlib.Path(name).parent
    if not any(
        c.is_file() and re.search(r"^\s*mod tests;", c.read_text(), re.M)
        for c in (root / f"{parent}.rs", root / parent / "mod.rs")
    ):
        print(f"  {name} is not declared by its parent module")
PY
)
[ -z "$ignores" ] || { echo "$ignores"; fail "a test is switched off without saying what it needs"; }
[ -z "$undeclared" ] || { echo "$undeclared"; fail "an undeclared companion test file"; }
[ -n "$ignores$undeclared" ] || echo "  PASS"

echo "[Gate] cargo test --workspace..."
if out=$(cargo test --workspace --no-fail-fast --quiet 2>&1); then
    echo "  PASS ($(grep -oE 'test result: ok\. [0-9]+ passed' <<<"$out" \
        | awk '{s += $4} END {print s + 0}') tests)"
else grep -E "^test .* FAILED|^error|panicked" <<<"$out" | head -20; fail "cargo test"; fi

if [ $ERROR -ne 0 ]; then echo "=== AUDIT FAILED ==="; exit 1; fi
echo "=== AUDIT PASSED ==="
