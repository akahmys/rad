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
| **1** | A function body holds at most 50 lines of code, and a `.rs` file at most 300 lines. Keep logical cohesion: do not fragment a function to satisfy the count | `clippy::too_many_lines` at 50 in `clippy.toml`, which counts the body's code lines and not its comments or blank lines (measured 2026-12-12: 50 passes, 51 fails); [`source.py`](scripts/audit/source.py) for the file length, in every target |
| **2** | No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `assert!`, `assert_eq!` or `assert_ne!` in production code. Use `?` and typed errors; state an invariant with `debug_assert!` | the gate's Rule 2 step, clippy over the libraries and binaries without their tests, for the first six; [`source.py`](scripts/audit/source.py) for the asserts |
| **3** | No indexing or slicing (`a[i]`, `&a[i..j]`) in a crate that reads untrusted input (`UNTRUSTED_INPUT`). Elsewhere code may index through ids validated when they were made | **nothing** yet; the four listed crates are at zero, so the check lands with the gate. `llm-openai-module` is not listed because of one site |
| **4** | No `unsafe` anywhere | `unsafe_code = "forbid"` in `[workspace.lints]` |
| **5** | A structural absence is a type, not a sentinel or an `Option` | nothing |
| **6** | No `HashMap` or `HashSet`: their iteration order varies between runs. Use `BTreeMap`, `BTreeSet` or a `Vec` | `clippy::disallowed_types` with the list in `clippy.toml`; the gate fails if a path in it resolves to nothing |
| **7** | No wildcard arm (`_ =>`) in a `match` over an enum, so a new variant breaks every decision on it | `clippy::wildcard_enum_match_arm` and `match_wildcard_for_single_variants` in `[workspace.lints]` |
| **8** | Crates other than an application (`APPLICATIONS`) return typed errors (`thiserror`). No `Result<_, String>` and no `anyhow` | [`source.py`](scripts/audit/source.py) `--errors`, however the types nest or the lines break |
| **9** | No error discarded: no `let _ =` on a `#[must_use]` value, no `filter_map(Result::ok)` | `clippy::let_underscore_must_use` in `[workspace.lints]`; [`source.py`](scripts/audit/source.py) `--errors` for `filter_map` and `flat_map` of `Result::ok` or of a closure calling `.ok()` |
| **10** | `cargo fmt --all --check` passes; the build and clippy give no warning; every public item has a doc comment and every doc link resolves | `cargo fmt`, `cargo clippy -D warnings`, `missing_docs` in `[workspace.lints]`, and `cargo doc -D warnings` in the gate |
| **11** | A member depends only on members below it in `LAYERS`, in every dependency kind. A `DETACHED` member neither depends on a member nor is depended on | [`scripts/audit/workspace.py`](scripts/audit/workspace.py) |
| **12** | The dependencies that compile C are exactly `C_BUILDERS`, empty since the rewrite began. A new entry needs a record | **nothing** yet; `cargo tree -i cc` derives the list and the gate will hold it |
| **13** | A dependency's licence is on `deny.toml`'s allow-list, it comes from crates.io, and no dependency is banned or duplicated | the gate runs `cargo deny check licenses bans sources`, and all three pass. **No known advisory** is **nothing**: `deny.toml` leaves advisory scanning off by a decision recorded there, and `cargo deny check advisories` reports 36 (ROADMAP.md section 4) |
| **14** | No secret, no personal data and no absolute path carrying a username is committed | `betterleaks` with [`.betterleaks.toml`](.betterleaks.toml), in the gate and in [`scripts/hooks/pre-commit`](scripts/hooks/pre-commit); the personal rules live outside the repository and a CI run says when it skipped them |
| **15** | No recursion in production code; walk with an explicit stack (`Vec`). Exception: `// Bounded recursion: <the bound>` among the comments above the `fn`, naming what limits the depth | [`source.py`](scripts/audit/source.py), by a call graph built from names: recursion through a closure, a trait object or a method on another receiver is **nothing** |
| **16** | Every loop that iterates toward a condition stops at a maximum from its configuration, and ending without reaching it is a typed result | `clippy::infinite_loop` for a loop with no exit at all. A bound from configuration is **nothing**: review holds it |
| **17** | No `as` cast that can truncate, wrap or lose the sign (use `try_from`), and no `==` between floats | `clippy::cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss` and `float_cmp` in `[workspace.lints]` |
| **18** | No `dbg!`, and no `print!`-family macro outside the module that is the terminal's output | `clippy::dbg_macro`, `print_stdout` and `print_stderr` in `[workspace.lints]`; that module carries an `#[expect]` (Rule 19) |
| **19** | An exception is `#[expect(lint, reason = "…")]`, never `#[allow]`, so it fails once nothing needs it. It may name only a lint of Rules 1, 2, 7 or 17, or a print lint in an application crate. No `rustflags` beyond `ALLOWED_RUSTFLAGS` | `clippy::allow_attributes` and `allow_attributes_without_reason` in `[workspace.lints]`; [`source.py`](scripts/audit/source.py) for which lints, its `EXEMPTABLE` being the list; `workspace.py` for `rustflags` |
| **20** | Every external dependency is declared once in `[workspace.dependencies]` and inherited with `workspace = true`. A new one is approved by the human before it is added | **nothing**. 22 external dependencies are declared on a member directly, 20 of them on the root package |
| **21** | Input or an option the project does not support is a typed error that names it, never a silent default | nothing |
| **22** | Retired: it held the WebAssembly build, which ADR-0011 deleted (ADR-0012's amendment). The number is not reused | nothing |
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
