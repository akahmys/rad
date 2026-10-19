# Roadmap

Where the work is, what is next, and what is still open. The rules are in the
phase documents; the design is in [ARCHITECTURE.md](ARCHITECTURE.md), and where
it is going in [ARCHITECTURE-NEXT.md](ARCHITECTURE-NEXT.md), which is not
implemented. Completed phases and the AWU index are in
[docs/plans-archive.md](docs/plans-archive.md).

## 1. Status

Overwritten at the end of every unit of work (PLANNING.md §1). It is a snapshot,
not a log; history is in git.

- **Done**: Phase 74 AWU 991–1001. The gate runs, the hooks run on a commit, and CI calls the gate rather than defining checks of its own. The plan state is this file, `AGENTS.md` and
  `PLANNING.md` are rebuilt around the hierarchy of truth, the four crates that
  escaped `clippy::pedantic` are down from 85 findings to 2 (both parked with a
  reason), the path-and-permission boundary has 30 tests where it had none, the
  `.rad` exemption those tests exposed is gone (ADR-0002), and lints are
  inherited from one table on a pinned toolchain (ADR-0003). AWU 991–996 are
  committed; 995's remainder and 997 are in the working tree. Before that,
  Phase 71 stage 9's moves, AWU 985–990: the DAG and the terminal's output half
  are modules, and the host owns no conversation at all.
- **Next**: AWU 1002 and the rule AWUs — one rule per unit, each landing its
  fix and its check together. `let_underscore_must_use` is the largest at 362
  sites, then `print_stdout`/`print_stderr` at 168, `HashMap` at 68 and wildcard
  arms at 43. `CODING.md` section 1 says which rules are still held by nothing.
- **Unresolved problems**: stage 8's `CompleteTask`, which no module owns; the
  release numbering in §5; the known flake in §4.

### Phase 71 — what is left of stage 9

AWU 990 landed, so the host owns no conversation at all: `Orchestrator::dag` and
`DagSubsystemImpl::dag` are gone and a `dag` module is required, with no
fallback. What remains of §9.3's "the Core that remains is the kernel":

- **`src/dag.rs` is a door now, not a store** — about 110 lines of dispatch. It
  could fold into `src/kernel/` once nothing in `src/wasm/` needs it.
- **`src/session.rs`** stays for `load_session`, used by `startup.rs`, which
  runs before a kernel exists, and for `prune_sessions`. The module writes the
  file; the host reads it at boot and tidies old ones.
- **`src/terminal.rs`** keeps its state machine as the fallback for a `rad` with
  no `ui` module. Unlike `dag`, `ui` is *not* required: the REPL's input half
  cannot move until §3.6.1's async lands, so the module is half of `ui-repl` and
  the host is the other half.
- **Stage 8's three files** can move now — the terminal and the DAG they needed
  are both modules. That is the dependency AWU 983 measured running backwards
  against §9.3's ordering, and it is resolved.

What AWU 990 cost, recorded because the next bulk change will want the number:
19 test files name the `dag` module in their config, which couples them to the
`wasm32-wasip2` build. That was the known price of making the module required,
and it was taken knowingly.

### Phase 74 — the harness rebuild

`project_template_rust` is the reference: thin rule documents whose every clause
names what enforces it, a one-command gate, git and Claude Code hooks, and ADRs.
`rad` has the opposite balance — documents without enforcement. §2 holds the
AWUs; the measurements they rest on are below, so no session re-derives them.

Production code is 124 files / 16,683 lines (`src`, `models/src`,
`crates/*/src`, `modules/*/src`, `ext/*/src`, excluding tests and generated
bindings). Counted 2026-10-19 over code only — comments, doc comments and string
literals stripped, and each file cut at its `#[cfg(test)]` module, the way the
template's `source.py` defines production code.

| Rule the template states | Sites in `rad` |
|---|---|
| No `HashMap`/`HashSet` (iteration order varies) | 68 in 25 files |
| No wildcard match arm over an enum | 22 in 18 |
| No truncating `as` cast | 9 in 7 |
| No indexing or slicing on untrusted input | 8 in 4 |
| No `panic!`/`unreachable!`/`todo!` | 5 in 4 |
| A file is under 300 lines (`CODING.md` §2) | 3 |
| No `unwrap`/`expect` in production code | 2 in 1 |
| No `assert!` in production code | 1 in 1 |
| No `unsafe` | 0 |

A first count of the same patterns over raw file text gave 78, 24, 9, 14, 11, 3,
21, 43 and 8. Every excess was a comment, a doc comment, a string literal or a
test module — the `unsafe` row was 8 and is 0. The figures above are the ones
that survived stripping, and the script that derives them takes comments out
before matching.

**Four of the template's rules do not transfer**, and the rebuild restates them
rather than copying them:

- **Pure Rust, nothing pulls `cc`**: `ring`, `tree-sitter`, `tree-sitter-rust`
  and `wasmtime` all compile C. It becomes "these four and no more; a fifth
  needs an ADR".
- **No `rustflags` in a cargo configuration**: `.cargo/config.toml` sets
  `-C link-args=--allow-undefined` for `wasm32-wasip2`, which the component
  build needs. The rule names that one entry and forbids the rest.
- **One version for the whole workspace**: the root package is 0.8.0 and three
  members are 0.1.0, and there is no `[workspace.package]` to inherit from.
- **`unsafe_code = "forbid"`**: no production code uses `unsafe`, but every
  `unsafe` block in the repository is `std::env::set_var` or `remove_var` inside
  a `#[cfg(test)]` module, which edition 2024 made unsafe. A rustc lint does not
  know about `#[cfg(test)]`, so `forbid` would fail the tests. The rule becomes
  `deny` plus a stated exception on those blocks.

**The foundation every lint rule rests on is absent.** There is no
`[workspace.lints]` table and no member declares `[lints] workspace = true`, so
lints are crate attributes today and a new member inherits none of them.
`rust-toolchain.toml`, `clippy.toml` and `rustfmt.toml` do not exist; the
toolchain is unpinned, with `rustc` 1.97.1 running.

**Language.** 610 lines of Japanese sit in 7 tracked text files, 597 of them in
`ARCHITECTURE-NEXT.md`. Commit messages are already clean — none in the last
200. The six small files are translated in AWU 1001. `ARCHITECTURE-NEXT.md` is
an exempt path in the document check until the architecture merge in §4
dissolves it, and the exemption is written next to that queue entry.

## 2. Milestones

Every milestone closes with a retrospective and refactoring (PLANNING.md §7) and
a passing gate (TESTING.md §4) before its version is set.

### Phase 71 — Microkernel Migration: extensions to modules

`ARCHITECTURE-NEXT.md` §9, stages 3–8; stages 3–6 are done and stage 9's moves
landed with AWU 990.

- [ ] Stage 8: `ext/rad-orchestrator`'s three remaining files — `orchestrator.rs`,
      `runner/done.rs`, `reasoning.rs`
- [ ] Stage 9: fold `src/dag.rs` into `src/kernel/`, and settle `src/session.rs`
      and `src/terminal.rs` as §1 describes
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** `ext/` is empty and the Core is the kernel

### Phase 74 — Harness Rebuild

The rule table is written whole, but lands one rule per AWU: a rule `rad`
already satisfies gets its check at once, and a rule with violations lands its
fix and its check in the same commit.

The order below is not the order first planned. Two findings reordered it. The
four crates that escape `clippy::pedantic` have to be brought up to it *before*
`[workspace.lints]` can land, because a table every member inherits cannot be
introduced with 85 findings under it. And a rule document cannot name its
enforcer before the enforcer exists — writing rule 4 — so each rule document now
lands in the same unit as the script that checks it.

- [x] AWU 991: `PLANS.md` → this file; `PLANS-ARCHIVE.md` and `TASKS.md` →
      `docs/`; `docs/adr/` and ADR-0001; `PLANNING.md` §5–§6 rerouted
- [x] AWU 992: `AGENTS.md` and `PLANNING.md` — hierarchy of truth, document
      table, writing rules, the gate, how a rule changes, sizing, spikes,
      finding things out, tools and context
- [x] AWU 993: of the 85, 37 of the 38 mechanical findings —
      `uninlined_format_args`, `semicolon_if_nothing_returned`,
      `redundant_closure_for_method_calls`, `doc_markdown`, `map_unwrap_or`,
      `implicit_clone`, `unnecessary_debug_formatting`, one of the two
      `manual_let_else`. 32 were `MachineApplicable` and went through
      `cargo clippy --fix`; 5 were written by hand. No behaviour changes
- [x] AWU 994: the 21 that want a doc comment written — `missing_errors_doc`
      (17), `must_use_candidate` (4). 19 of the 21 public items had no doc
      comment at all, so each got a summary as well as its `# Errors` section,
      every error condition read out of the body rather than inferred from the
      name (PLANNING.md §9.1). Documentation only
- [ ] AWU 995: the 27 that change code shape — `single_match_else` (8),
      `needless_pass_by_value` (5), `similar_names` (3),
      `items_after_statements` (3), `too_many_lines` (2),
      `cast_possible_wrap`, `implicit_hasher`, `if_not_else`,
      `collapsible_else_if`. Each is a judgement, and some earn an `#[expect]`
      with a stated reason instead of a change. Four of them are inside
      `resolve_and_verify_path` and `check_permissions`, so the unit **opens
      with tests for those two** and reshapes nothing before they exist
      - [x] The tests came first: `src/wasm/permissions/tests.rs` (22 tests)
        and `src/wasm/imports_rpc/tests.rs` (8), each shown to fail against the
        decision it names by 14 mutations of the production code — 10 on
        `check_permissions` and `has_path_permission`, 4 on
        `resolve_and_verify_path`. Every mutation failed exactly the test that
        names it, and the tree was green again after each
      - [x] 25 of the 27 findings. Two move out of this unit, each for a
        stated reason — see the entries in section 4 for `implicit_hasher` and
        for `handle_meta`. The `manual_let_else` AWU 993 converted and then
        reverted is among the 25, landed this time on top of the 8 tests that
        cover the function
- [x] AWU 996: the `.rad` exemption removed from the permission gate, and
      ADR-0002. Taken out of order, ahead of the rest of AWU 995, because the
      tests had just shown it to be two live bypasses. Three tests changed
      direction rather than being deleted
- [x] AWU 997: `[workspace.lints.clippy]` with the five lints the tree already
      satisfies, `[lints] workspace = true` in all 19 members,
      `rust-toolchain.toml` pinning 1.97.1 with `wasm32-wasip2`,
      `rust-version`, `rustfmt.toml`, and ADR-0003. Each of the five was shown
      to fail the build when violated, with no `-W` flag, so the table is not
      inert. The 15 crate-level `#![deny(clippy::pedantic)]` attributes stay —
      see the `pedantic` entry in section 4
- [x] AWU 998: `CODING.md`'s rule table — 23 rules and 4 layout rules, each
      naming what enforces it or saying "nothing" with the count that stands in
      the way — together with `scripts/audit/project.py`, `workspace.py` and
      `lint_filter.py`. `workspace.py` holds Rules 11, 19's `rustflags`, 23 and
      L1, and nine mutations each made it fail. `source.py` is **not** in this
      unit: none of its three checks passes yet, and a script with no active
      check is the same comment-shaped rule the table is built to avoid — see
      section 4
- [x] AWU 999: `TESTING.md` rebuilt with T1–T8 and section 4, its section 2 kept
      byte-identical; `AUDITING.md` rebuilt with a step table derived from the
      gate; `scripts/audit/verify_compliance.sh` (10 steps), `documents.py`,
      `paths.py`, and ADR-0004. The gate ends `=== AUDIT PASSED ===`
- [x] AWU 1000: `scripts/hooks/pre-commit`, `commit-msg`,
      `commit_msg_check.py` and `claude_guard.py`, `.claude/settings.json`, the
      gate's check that the install step was run, and ADR-0005. Twelve cases
      against `commit_msg_check.py`, 28 against the guard, and both hooks shown
      to fail closed with `betterleaks` off the PATH and with no personal rules.
      The guard's first 24 cases missed a bare read of `core.hooksPath`, which
      it blocked and the gate itself makes; ADR-0005's amendment records it
- [x] AWU 1001: `ci.yml` installs what the gate needs and calls it, with one
      `cargo test --workspace` job on macOS beside it. Two things had to change
      first, both in ADR-0004's amendment: the gate was not building the Wasm
      components its tests load, so the test step had been passing against
      August artifacts, two of which were older than their own source; and the
      personal rules cannot reach a runner, so the gate now skips those three
      scans under `CI` and says that it did
- [ ] AWU 1002+: one rule per AWU — `HashMap` (68), wildcard arms (22), `as`
      casts (9), indexing (8), `panic!` (5), `unwrap` (2), `assert!` (1),
      `unsafe` in tests, the three long files
- [ ] **Accepted when** `./scripts/audit/verify_compliance.sh` ends
      `=== AUDIT PASSED ===`, every rule in `CODING.md` and `TESTING.md` names
      its enforcer or says "nothing", and `ci.yml` defines no check of its own
      **except the macOS test run**, which exists because a gate on one runner
      cannot give two platforms (ADR-0004's amendment). The exception was
      written into this line in AWU 1001 rather than left to be read around:
      the line was drafted in AWU 991, before the decision that created it.

      All three hold as of AWU 1001. What does **not** gate acceptance is the
      state of the rule table: 6 of its 40 rows name only a real enforcer, 12
      name one for part of the rule, and 22 say only "nothing". Closing this
      phase is a separate step — PLANNING.md section 7 wants a retrospective
      first, and TESTING.md V2 raises MINOR when it closes — and the human
      decides whether AWU 1002 onward belong to this phase or the next

### Phase 72 — Microkernel Migration: DAG/UI extraction and author tooling

`ARCHITECTURE-NEXT.md` §9, stages 9–10. Blocked on Phase 71.

### Phase 73 — Windows support

`ARCHITECTURE-NEXT.md` §8. Deliberately after the migration, once `proc-spawn`
is the single point of process supervision.

## 3. Open questions and spikes

Each question is answered by a measurement and a record, never in passing by an
implementation (PLANNING.md §2).

| # | Question | Answered by |
|---|---|---|
| 1 | How does a module ask the host a question? `GetDag`, `GetActiveLlmProfile` and `GenerateLlmStream` stayed in the extension because a module has no way to ask (`modules/agent-loop/src/messages.rs`) | §3.6.1's async wasmtime, in stage 8 |
| 2 | Has `SharedState::dag`'s stated expiry arrived? Its doc comment says the field goes when `dag` becomes a module, which AWU 990 did (`src/kernel/shared.rs`) | Reading the remaining callers |
| 3 | Do ADRs replace a place for rationale or add a fifth one? | ADR-0001, and the row PLANNING.md §6 gains |
| 4 | `rad` reads untrusted input — LLM responses, MCP JSON-RPC, skill frontmatter. Does it get fuzz targets, and for which crates? | Phase 74's rule pass, when `CODING.md` reaches indexing and slicing |

No spike has been run. A spike is a throwaway prototype, run only when the human
asks for one.

## 4. Administrative items still open

**Carried forward from the migration, none of it blocking:**

- **Stage 8's three files** (`orchestrator.rs`, `runner/done.rs`,
  `reasoning.rs`) need `WriteStdout` ×22, DAG writes ×10 and `CompleteTask` ×5.
  The first two are modules as of AWU 987 and 990, so what is still missing is
  `CompleteTask` — task lifecycle, which no module owns yet.
- **The `unsafe` note carried from the old plan file was wrong, and is
  corrected here.** It said `ext/rad-orchestrator` has two `unsafe` blocks in
  `orchestrator/reasoning.rs` while `modules/` has none. Both blocks sit after
  that file's `#[cfg(test)]` at line 146, so they are test code, and `src/` has
  six more of exactly the same kind in `src/config/tests.rs`. No production code
  in this repository uses `unsafe`. What the blocks do is call
  `std::env::set_var` and `remove_var`, which edition 2024 made unsafe.
- **Two of those test blocks claim the wrong reason.**
  `orchestrator/reasoning.rs` says "Test execution in single-threaded context",
  which is not true of `cargo test` — it runs test functions on several threads.
  `src/config/tests.rs` makes the defensible claim instead: serialised by
  `CONFIG_TEST_MUTEX`. This is the class of fault `TESTING.md` §2.6 already
  records from `RAD_TEST_PORT`, so it is worth fixing when the `unsafe` rule
  lands rather than left as a comment nobody reads.
- **Cross-thread lock ordering is unaddressed** (AWU 968), and as of AWU 977 it
  is demonstrated rather than theoretical: `tests/kernel_lock_order_tests.rs`
  wedges both directions on purpose. The earlier note said no module pair could
  do it; that was true only because no second forwarding fixture existed. The
  test's own failure message points back at this entry, and says to delete both
  together once the kernel stops holding a module's lock across a nested call.
- **`execute_tool` and `execute_tool_unverified`** (`src/wasm/imports_tool.rs`)
  are dead, probed in AWU 972, and stay only because `wit/rad.wit` declares
  `execute-tool`. They go with the extension world.
- **`report_tool_inventory`** (`src/orchestrator/runner/runtimes.rs`) is
  uncovered; nothing asserts on its `[OK]`/`[FAILED]` wording.
- **`resolve_and_verify_path`** (`src/wasm/imports_rpc.rs`) was uncovered when
  AWU 993 found it. It has 8 tests now, one of them showing that a symlink
  inside the workspace pointing out of it is refused — which is the reason the
  function canonicalises rather than comparing text.
- **`runtimes/tests.rs`'s 53-line test function** is over `CODING.md`'s 40-line
  rule, left alone deliberately.
- **`set_node_semantic_references`** (`models/src/dag.rs`) has no production
  caller; `tests/repo_map_tests.rs` alone keeps it alive.
- **Config-file cleanup stays deferred** until the migration finishes, with the
  exception already taken: `~/.rad/config.json` was brought current in AWU 976
  and 987 because it had stopped booting.

**Found while bringing the four crates up to `clippy::pedantic` (AWU 993–994).**
Each belongs to a rule AWU, recorded here so it is not discovered late.

- **`cargo doc -D warnings` has never passed.** Four public doc comments link to
  private items: `KernelStream::Fallible` and one more in `src/kernel/stream.rs`
  to `PENDING`, `wait` in `src/kernel/proc.rs` to `WAIT_SLICE` and
  `WAIT_PENDING`, and `modules/net/src/lib.rs` to `PENDING`. `ci.yml` does not
  run `cargo doc`, so nothing has ever reported them. The template's Rule 10
  requires it, and the AWU that adopts Rule 10 fixes these first.
- **The one production `assert!` is a test backdoor.**
  `execute_tool_sync` (`ext/rad-orchestrator/src/tool.rs:68`) panics when a
  tool's output contains `CRASH_WASM`, which is how the self-healing tests
  simulate a guest crash — the suite prints that panic and still passes. Rule 2
  bans `assert!` in production, so that AWU has to give the tests another way to
  provoke a crash, not just delete the assert.
- **`kill_process_group` (`src/sys.rs`) returns a `Result` that cannot fail.**
  It always returns `Ok`, and it discards `killpg`'s own error with `let _ =`,
  which is what Rule 9 bans. Settle the signature and the discard together.
- **`load_config` (`src/config/load.rs`) ignores a malformed global config.**
  A read or parse failure in `~/.rad/config.json` is swallowed by `if let Ok`,
  while the same failure in the project file is an error. Documented as it
  stands in AWU 994; whether silence is right here is Rule 21's question.
- **`src/wasm/loader.rs` carries `#[allow(clippy::too_many_arguments)]`**, which
  `CODING.md` already forbids outside generated code. Rule 19 wants `#[expect]`
  with a stated reason, which also fails once it is no longer needed.
- ~~**The permission layer is untested.**~~ Closed by AWU 995's first half:
  `check_permissions` and `has_path_permission` have 22 tests and
  `resolve_and_verify_path` 8, each with a mutation of the production code that
  makes it fail. What those tests pinned down is below.
- ~~**`check_permissions` recurses**, one level.~~ Closed by AWU 995's split:
  the execution decision is `check_execution` now, and `SpawnBashProcess` and
  `OpenProcess` share one match arm that calls it, so neither goes through the
  other. Rule 15 has nothing to state here, and a `command.clone()` went with
  the recursion.

**The two permission bypasses AWU 995's tests found are closed** (AWU 996,
ADR-0002). The `.rad` substring no longer exempts anything: it had made any path
whose text contained it readable whatever `fs_read_allow` said — `.radicle` and
`not.radical` included — and inside `has_path_permission` it had satisfied the
workspace-containment requirement, so a pattern naming somewhere outside the
workspace became writable. The three tests that pinned the bypasses now assert
the refusals.

**What closing them costs, and it is open.** `*` is the only way to reach
outside the workspace. An allow pattern naming a directory outside it grants
nothing, because `has_path_permission` requires a target to match a pattern
*and* to sit under the workspace. That is pre-`f0d9cea` behaviour and it is what
`f0d9cea` was working around, so an extension that must read `rad`'s own config
and cannot be given `*` has no setting that grants it. Asserted, with `*` as its
discriminating half, by `an_allow_pattern_outside_the_workspace_grants_nothing`.
Whether an allow pattern should grant access outside the workspace at all is
undecided; it needs its own record.

**Still pinned:** `check_permissions` ends in `_ => Ok(())`, so a command it does
not name is permitted, and a new `RasRpcCommand` variant would be permitted the
day it is added (`a_command_the_gate_does_not_name_is_permitted`). That is what
Rule 7's ban on a wildcard arm over an enum is for.

**Two of AWU 995's 27 findings move out of it.**

- **`implicit_hasher` in `src/wasm/rpc.rs` waits for the `pedantic` unit, not
  for AWU 997.** The honest form is `#[expect]` with a reason, because the
  `HashMap` it names goes when Rule 6 lands and a generic hasher parameter would
  outlive it. But `#[expect]` for a lint that is not enabled raises
  `unfulfilled_lint_expectation`, which `-D warnings` fails. AWU 997's table
  does not carry `pedantic`, and `src/wasm/rpc.rs` is in the root package, whose
  library has no `pedantic` attribute, so the lint is still off there. The
  attribute becomes available when `pedantic` moves into the table.
- **`too_many_lines` on `handle_meta` needs tests first.**
  `src/wasm/rpc_meta.rs`'s `handle_meta` is 178 lines dispatching 11
  `RasRpcCommand` variants. Its companion file has three tests and all three
  exercise the `active_llm_profile_json` helper, not `handle_meta`, so the
  dispatch is uncovered. Splitting it would repeat AWU 993's mistake with
  `resolve_and_verify_path` — reshaping a multi-branch decision with no check
  that would catch a slip. It gets a unit of its own, tests first.
  `check_permissions`, the other `too_many_lines`, is split inside AWU 995
  because its 22 tests make the split verifiable.

**`src/kernel/net.rs` and `src/wasm/imports_http.rs` carry the same timeout
machinery twice over.** Both hold a connect-timeout block and a
heartbeat-timeout block that are identical apart from the message text and
`body.to_vec()` against `body.to_string()` — four near-copies of the same
fourteen lines. PLANNING.md section 4 says no two mechanisms serve one purpose,
so one of them should be the other's caller. Noticed while converting their
`single_match_else` findings; not done there, because merging two timeout paths
in async code with no test over either is its own unit.

**What AWU 995's reshaping changed beyond the lint counts**, each verified by
the 22 permission tests and a fresh set of mutations, because anchors that moved
during a refactor make the old controls meaningless.

- **`has_path_permission` stopped duplicating `canonicalize_path`.** Its pattern
  branch held that function's 24-line body verbatim, variable name aside, while
  the same function already resolved the target two lines above. One call
  replaced it, and a pattern and a target can no longer be compared after
  different treatment. `src/wasm/permissions.rs` went from 267 lines to 244 and
  `check_permissions` from 127 to 48, with `check_execution` at 31,
  `check_network` at 26 and `has_path_permission` at 24.
- **`url_host` replaced two byte-indexing sites.** The host was cut out of a URL
  with `&domain[..pos]` twice. A URL arrives from a module, so Rule 3's ban on
  indexing untrusted input applies, and `split` says the same thing without an
  index. `check_permissions` at 48 lines is still over `CODING.md`'s own 40-line
  rule, which nothing enforces today.
- **An exit code that does not fit is an error, not a wrapped number.**
  `imports_resources_exec.rs` had `status.exit_code() as i32` on a `u32`. The
  function already returns `Result<i32, String>`, so `i32::try_from` with a
  message replaced the cast rather than a sentinel (Rule 21).
- **Five signatures stopped taking ownership they did not use**, which cascaded
  to two more a layer out once clippy could see the callers only borrowed. One
  of them, `monitor_single_process_tick`, was given a cloned `String` every 50
  ms by its polling loop.

**Move `clippy::pedantic` into `[workspace.lints]`.** It is 15 crate attributes
today and the table is the other mechanism, which `PLANNING.md` section 2 item 4
forbids holding both of; ADR-0003 records the exception and this is the work that
ends it. Denying `pedantic` in the table extends it to the four crates that never
had it and to every test target, which reports **52 findings**: 24 in
`templates/rust/src/lib.rs` (all `same_length_and_capacity`), 23 in test code
across `tests/`, `crates/rad-sdk/tests/` and the companion files, and 9
`too_many_lines` including `handle_meta`. Measured 2026-10-19 with
`cargo clippy --workspace --all-targets -- -W clippy::pedantic`. Doing it also
unblocks the `implicit_hasher` entry below.

**36 known advisories in the dependency tree, and the check for them is off by
an earlier decision.** `cargo deny check licenses`, `bans` and `sources` all
pass; `advisories` reports 36 vulnerabilities. `deny.toml`'s `[advisories]`
section says why scanning was left off — it needs a fetched database, which
would fail an offline build for a reason unrelated to licence compliance — and
calls turning it on "worth turning on deliberately, as its own decision". This
entry is that decision reaching the roadmap, found while AWU 998 checked whether
`CODING.md` Rule 13 could name `cargo deny check` as its enforcer. It cannot,
and the rule now says so.

What the 36 are matters more than the count. Most come from two old pins:
`wasmtime` 29.0.0 and `reqwest` 0.11, the latter pulling `rustls`, `ring` and
`h2`. Several of the `wasmtime` ones are sandbox escapes and host data leaks —
out-of-sandbox loads, data leakage between pooling-allocator instances, host
panics reachable from a guest. `AGENTS.md` principle 4 says the permissions in
`rad.json` are a guard rail and the WebAssembly sandbox is the real boundary, so
these are advisories against the one thing that boundary rests on. Upgrading
`wasmtime` is its own unit, and a large one: the WIT bindings move with it.

**`scripts/audit/source.py` waits for its checks to have something to check.**
The template's version holds three, and AWU 998 measured all three against
`rad`: none passes, so the script was not written. A check that cannot fail
today would be the comment-shaped rule the table exists to prevent.

| What it would check | Sites in `rad` |
|---|---|
| No `assert!` in production (Rule 2) | 1 — the `CRASH_WASM` backdoor above |
| No recursion without a stated bound (Rule 15) | 6, all tree or filesystem walks: `visit_dirs`, `copy_dir_all`, `restore_dir_all`, `merge_json_value`, `render_node`, `kernel::stream::read` |
| `#[expect]` only, and printing only where allowed (Rules 18, 19) | 5 `#[allow]` and no `#[expect]`; 7 `print!`-family calls outside `APPLICATIONS`, 4 of them the `ui` module's own output |

Each row is a rule AWU. The recursion one needs a judgement per function — what
bounds a filesystem walk is the filesystem — and the printing one needs
`project.py` to say that the `ui` module may print, which is a rule change.

**Known flake, unresolved.** One `cargo test --workspace` run during AWU 963
reported `122 passed / 1 failed`; cargo's fail-fast truncated the run, so 122 is
a partial count. It did not reproduce across five subsequent full runs, and the
failing test's name was not captured. Recorded so a recurrence is recognised
rather than investigated from scratch.

**Release numbering is inconsistent with its own record.** `Cargo.toml` says
0.8.0, set on 2026-07-07 by `aa56b99`. The completed-phase list in
`docs/plans-archive.md` labels phases up to `(v0.75.0)`, and those labels were
never written into any manifest. The only tag in the repository is `v0.0.0`,
which points at `c402bb3`, a security commit from 2026-07-04, not a release.
§5 records what exists; what the labels were meant to mean is undecided.

**Merge `ARCHITECTURE.md` and `ARCHITECTURE-NEXT.md`, and fold still-current
rationale out of `docs/plans-archive.md` into the result.** One pass, not three:
once the migration lands, "NEXT" *is* the architecture, and deciding what each
archived decision still explains is the same judgement as deciding what belongs
in the merged document. This pass also removes `ARCHITECTURE-NEXT.md` from the
document check's exempt paths, which is where its 597 lines of Japanese live.

Deliberately after the migration, not before. Stages 8 and 9 still have to
delete `rad-orchestrator`, the old WIT worlds and the old RPC surface, so a good
part of what the archive explains is about to stop being current. Extracting it
now would mean moving rationale for things scheduled for deletion.

Two measurements the pass should not re-derive:

- **`docs/plans-archive.md` cannot be dropped in favour of git.** 31 of its 45
  AWUs have no commit naming them — the `(AWU nnn)` subject convention only
  starts around AWU 948. Unlike the Phase 71 records, deleting these would lose
  them.
- **Twelve AWUs cited by the documents have no record in either plan file.**
  AWU 956–962, 964–967 and 969 are named in `CONFIG.md` and `ARCHITECTURE.md`
  but appear in neither this file nor `docs/plans-archive.md`. The gap predates
  AWU 991's migration, which was checked and lost nothing. Most of them do have
  a commit naming them — 957, 960, 962 and 967 were confirmed — so `git log
  --grep` recovers them; AWU 964 has no such commit, and its only trace is the
  citation. This is the mirror of the entry below: there, records with no
  commit; here, commits with no record. The same pass should decide both.
- **It is not a straight move into `ARCHITECTURE.md` either.** Most of it
  concerns components that no longer exist (`llm-connector`,
  `mcp-tool-provider`, `security-guard`, `skill-tool-provider`) or verification
  results true only at the time. `ARCHITECTURE.md` describes what *is*;
  separating the two needs those lines read and judged one entry at a time.

## 5. Releases

What the manifests and the tags actually say. The phase labels in
`docs/plans-archive.md` are not releases — see §4.

| Version | Date | Set by | Milestones closed |
|---|---|---|---|
| 0.8.0 | 2026-07-07 | `aa56b99` | — |
