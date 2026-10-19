# Coding

> **Phase: implementation.** What code must satisfy. What to decide first is in
> [PLANNING.md](PLANNING.md); what to run afterwards is in
> [TESTING.md](TESTING.md).

"Production code" is everything under a member's `src/` up to its
`#[cfg(test)]` module, plus generated bindings, which no rule below reaches.
The crates each rule names — layers, application crates, crates that read
untrusted input, targets — are listed once, in
[`scripts/audit/project.py`](scripts/audit/project.py).

**Every rule names what enforces it, or says "nothing"** (AGENTS.md writing rule
4). A rule marked **nothing** is held by review and is on `ROADMAP.md` section 2
or 4 with the count of what stands between it and a check. The numbering follows
`project_template_rust` so that a rule and its reasoning stay findable; where a
rule does not transfer, the row says what replaced it.

## 1. Rules

| Rule | Requirement | Enforced by |
| :--- | :--- | :--- |
| **1** | A function is at most 40 lines, and a file at most 300. Keep logical cohesion: do not fragment a function to satisfy the count | **nothing**. `clippy::too_many_lines` at its default 100 reports 9, `check_permissions` at 48 and `handle_meta` at 178 among them |
| **2** | No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `assert!`, `assert_eq!` or `assert_ne!` in production code. Use `?` and typed errors; state an invariant with `debug_assert!` | **nothing**. 2 `unwrap`/`expect`, 5 `panic!`-family and 1 `assert!` remain; the `assert!` is a test backdoor (ROADMAP.md section 4) |
| **3** | No indexing or slicing (`a[i]`, `&a[i..j]`) in a crate that reads untrusted input (`UNTRUSTED_INPUT`). Elsewhere code may index through ids validated when they were made | **nothing** yet; the four listed crates are at zero, so the check lands with the gate. `llm-openai-module` is not listed because of one site |
| **4** | No `unsafe` in production code. A test that needs `std::env::set_var`, which edition 2024 made unsafe, states why in a `// SAFETY:` comment that is true | **nothing**. Production is already at zero; `unsafe_code = "deny"` cannot go in `[workspace.lints]` while the test modules need it |
| **5** | A structural absence is a type, not a sentinel or an `Option` | nothing |
| **6** | No `HashMap` or `HashSet`: their iteration order varies between runs. Use `BTreeMap`, `BTreeSet` or a `Vec` | **nothing**. 68 sites in 25 files. The lint is `disallowed_types`, which needs a list in `clippy.toml`; denying it without one bans nothing |
| **7** | No wildcard arm (`_ =>`) in a `match` over an enum, so a new variant breaks every decision on it | `clippy::match_wildcard_for_single_variants` in `[workspace.lints]` holds the single-variant case. `wildcard_enum_match_arm`, the general case, is **nothing**: 43 sites, one of them in `check_permissions` |
| **8** | Library crates return typed errors (`thiserror`). No `Result<_, String>` and no `anyhow`, except in an application crate (`APPLICATIONS`) | nothing |
| **9** | No error discarded: no `let _ =` on a `#[must_use]` value, no `filter_map(Result::ok)` | **nothing**. `let_underscore_must_use` reports 362, most of them best-effort channel sends |
| **10** | `cargo fmt --all --check` passes; the build and clippy give no warning; every public item has a doc comment and every doc link resolves | `cargo fmt`, `cargo clippy -D warnings` and `[workspace.lints]` for the first two. `cargo doc -D warnings` is **nothing** yet: four public doc comments link to private items |
| **11** | A member depends only on members below it in `LAYERS`, in every dependency kind. A `DETACHED` member neither depends on a member nor is depended on | [`scripts/audit/workspace.py`](scripts/audit/workspace.py) |
| **12** | The dependencies that compile C are exactly `C_BUILDERS`. **The template's "pure Rust" rule does not transfer**: `ring`, `tree-sitter`, `tree-sitter-rust` and `wasmtime` all compile C, and `rad` does not claim otherwise. A fifth needs a record | **nothing** yet; `cargo tree -i cc` derives the list and the gate will hold it |
| **13** | A dependency's licence is on `deny.toml`'s allow-list, it comes from crates.io, and no dependency is banned or duplicated | the gate runs `cargo deny check licenses bans sources`, and all three pass. **No known advisory** is **nothing**: `deny.toml` leaves advisory scanning off by a decision recorded there, and `cargo deny check advisories` reports 36 (ROADMAP.md section 4) |
| **14** | No secret, no personal data and no absolute path carrying a username is committed | `betterleaks` with [`.betterleaks.toml`](.betterleaks.toml), in the gate and in [`scripts/hooks/pre-commit`](scripts/hooks/pre-commit); the personal rules live outside the repository and a CI run says when it skipped them |
| **15** | No recursion in production code; walk with an explicit stack (`Vec`). Exception: `// Bounded recursion: <the bound>` among the comments above the `fn`, naming what limits the depth | **nothing**. 6 functions recurse directly, all of them tree or filesystem walks |
| **16** | Every loop that iterates toward a condition stops at a maximum from its configuration, and ending without reaching it is a typed result | nothing |
| **17** | No `as` cast that can truncate, wrap or lose the sign (use `try_from`), and no `==` between floats | `clippy::cast_possible_wrap`, `cast_sign_loss` and `float_cmp` in `[workspace.lints]`. `cast_possible_truncation` is **nothing**: 2 sites |
| **18** | No `dbg!`, and no `print!`-family macro outside an application crate or the `ui` module, whose job is the terminal's output | `clippy::dbg_macro` in `[workspace.lints]`. Where printing is allowed is **nothing**: 7 sites outside `APPLICATIONS`, 4 of them the `ui` module's own output |
| **19** | An exception is `#[expect(lint, reason = "…")]`, never `#[allow]`, so it fails once nothing needs it. No `rustflags` beyond `ALLOWED_RUSTFLAGS` | `workspace.py` for `rustflags`. The attribute form is **nothing**: 5 `#[allow]` and no `#[expect]`, and `allow_attributes` cannot be denied until they are converted |
| **20** | Every external dependency is declared once in `[workspace.dependencies]` and inherited with `workspace = true`. A new one is approved by the human before it is added | **nothing**. 22 external dependencies are declared on a member directly, 20 of them on the root package |
| **21** | Input or an option the project does not support is a typed error that names it, never a silent default | nothing |
| **22** | Extensions and modules ship as `wasm32-wasip2`. Lint and build that target too: a native-only pass misses target-specific breakage | the gate: `cargo build` then `cargo clippy --target wasm32-wasip2` over every member under `modules/` and `ext/`. The build is also what the test step loads |
| **23** | Every member declares `[lints] workspace = true`. Without it the crate escapes every lint in the table and nothing else notices | `workspace.py` |

## 2. Where files go

The directories are in ARCHITECTURE.md section 3.

| Rule | Requirement | Enforced by |
| :--- | :--- | :--- |
| **L1** | Every workspace member sits in a directory `MEMBER_DIRS` allows: the root, `crates/`, `models/`, `modules/`, `ext/` or `templates/` | `workspace.py` |
| **L2** | A test lives in a companion file — `src/<module>/tests.rs`, declared `#[cfg(test)] mod tests;` in its parent — never `#[cfg(test)]` in a production file. A companion file is also at most 300 lines | nothing |
| **L3** | Output and anything a tool builds goes under `target/`, `out/` or `.rad/`, all git-ignored | nothing |
| **L4** | A script lives in `scripts/audit/` (checks) or `scripts/hooks/` (git and Claude Code hooks) | nothing |

## 3. Scope and footprint

These are not lint-shaped, and none of them is enforced by anything. They are
why a change is reviewed as well as checked.

- **Implement only what the current unit requires.** No extra traits, no unused
  generics, no `TODO` placeholders, no future-proofing (PLANNING.md section 4).
- **Smallest possible change, kept localised.** No collateral reformatting or
  restyling of code the unit does not touch.
- **Prefer ownership transfer, cloning or `Rc`/`Arc`** to a lifetime annotation
  that has to be read twice.
