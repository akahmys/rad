# Roadmap

Where the work is, what is next, and what is still open. The rules are in the
phase documents; the design is in [ARCHITECTURE.md](ARCHITECTURE.md), and the
rewrite's in its records, ADR-0011 to 0013. Completed phases and the AWU index are in
[docs/plans-archive.md](docs/plans-archive.md).

## 1. Status

Overwritten at the end of every unit of work (PLANNING.md §1). It is a snapshot,
not a log; history is in git.

- **Where the work is**: Phase 78's AWUs are done, each with its result in
  §2's checklist and its commit; the decisions are ADR-0011 to 0014, the
  harness's history ADR-0012's amendments. `rad`'s code is one binary crate
  whose `main` does nothing; the last working `rad` is the tag `v0.10.0`.
  `rad` is GPL-3.0-or-later (ADR-0014).
- **Done**: Phase 78's retrospective (ADR-0012's fourteenth amendment), the
  human taking all four proposals: `selftest.py` checks each case fails for its
  own reason, 29 cases; `documents.py` refuses a present document naming what
  ADR-0011 deleted; `TESTING.md` §1, §5 and §6 and `CODING.md` L1 restated to
  the rewrite; TESTING.md §2.1 asks that a planted defect be confirmed and the
  failure read. This section cut back to a snapshot.
- **Done**: Phase 78 accepted (ADR-0012's fifteenth amendment): the gate
  passed on the clean tree, and `selftest.py` tries every script's check, 42
  cases, the exceptions named in §2.
- **Pushed**: `main` at `03a758a`, 2026-12-13.
- **Phase 79 so far**: AWU 1022 to 1030 are done, each with its result in §2
  and its decisions in ADR-0011, 0012 and 0013's 2026-12-13 amendments. `rad`
  is a library and its binary; the transcript is JSON in the provider's
  format; the loop runs `bash` as Freehand's, against a scripted fake
  provider in the tests; the loop keeps the transcript and its last-good copy as
  Freehand's, an edit's rejection recognised only by HTTP 400 so far, appends
  its events to the journal, traces each call outside the session, and meters each response, its
  totals not yet kept across a restart. The external dependencies are `serde_json`,
  `rustix` and `sha2`, each approved by the human. Not yet: a real provider and the
  tool's schema it sends, and `rad` in `UNTRUSTED_INPUT` with its fuzz target.
- **Next**: the next unit of §2's Phase 79, not yet written as an AWU.
- **Unresolved problems**: how a release is distributed, open in ADR-0008's
  2026-12-12 amendment and needed before 0.11.0. Whether `PLANNING.md`'s
  procedural rules are cut to what a check holds or the human decides
  (ADR-0012, Consequences), not yet proposed row by row. The known flake in
  §4 concerns code Phase 79 deletes.
- **Superseded, in git**: the entries this section held on Phase 71's stage 9,
  Phase 74, Phase 76, AWU 1005–1007 and stage 8's `CompleteTask` are in
  `git show c65246c:ROADMAP.md`; those on AWU 1008 to 1021 and the
  measurements before them, in `git show 1a39ce7:ROADMAP.md`.

## 2. Milestones

Every milestone closes with a retrospective and refactoring (PLANNING.md §7) and
a passing gate (TESTING.md §4), before its version is set if it sets one
(ADR-0008, 2026-12-12 amendment).

### Phase 78 — The rewrite's harness

[ADR-0012](docs/adr/0012-the-rewrites-harness-is-brodos-cut-to-rad.md). One
rule and its check per unit, in this order. The human chose on 2026-12-12 to
delete the old code first, so that no rule needs an exemption for it.

- [x] AWU 1008: the old code deleted, leaving one binary crate whose `main`
      does nothing, and the gate, `project.py`, the documents and `CODING.md`
      restated to it; Rule 22 retired. **DoD**: the gate passes, and fails
      when the crate is given a clippy warning. **Result**: the gate passes
      with 0 tests, and an unused variable in `main` fails its clippy step
- [x] AWU 1009: `[workspace.lints]` and `clippy.toml` as brodo's, with the
      human's choice of Rule 1's length. **DoD**: each lint fires once on a
      planted case and the gate passes without it. **Result**: 50 for
      functions and 300 for files (the latter held in AWU 1010); seventeen
      lints each fired on a planted case; `cargo doc -D warnings` joined the gate
- [x] AWU 1010: `source.py` and `lint_filter.py` (Rules 2, 8, 9, 15, 19, T1).
      **DoD**: each check fails on a planted case. **Result**: 14 planted
      cases each fail naming their rule, and their passing pairs pass
- [x] AWU 1011: `selftest.py`, trying every check so far on a copy of the
      tree. **DoD**: it fails when one check is broken into passing
      everything. **Result**: 17 cases; `source.py`, `workspace.py` and
      `claude_guard.py` broken in turn each failed every case of theirs
- [x] AWU 1012: `tests.py` and `test-list.txt` (T2). **DoD**: a deleted test
      fails the gate, and the `commit-msg` hook asks a record of it.
      **Result**: a planted test deleted failed the gate at its T2 step with no
      test run; the hook refused the line removed without a record
- [x] AWU 1013: `git_guard.py` in place of `claude_guard.py`, with the human's
      choice of what may be pushed. **DoD**: `selftest.py` gives it a call to
      pass and one to block, for each thing it refuses. **Result**: six cases,
      the push in two; with the guard blocking nothing, all six failed
- [x] AWU 1014: `pre-push` and `leak_input.py` — everything a push sends
      scanned with both rule sets, a non-`noreply` email refused, a recorded
      gate pass required. **DoD**: a planted secret, a planted personal match
      and a planted email each refuse a push to a local bare repository.
      **Result**: each refused, as did the same in a tag and a missing pass;
      a clean push and a clean tag went through
- [x] AWU 1015: `commit_msg_check.py` requires `ROADMAP.md` §1 changed by a
      commit that adds a record or ticks a box. **DoD**: such a commit without
      it is refused. **Result**: a tick and a record each refused without it,
      and let through with it
- [x] AWU 1016: `cargo deny`'s advisories on, in every gate, failing when
      the database cannot be fetched. **DoD**: a planted dependency with a
      known advisory fails the gate's `cargo deny` step. **Result**:
      `smallvec` 1.6.0 failed it on RUSTSEC-2021-0003, and an unreachable
      network failed it too
- [x] AWU 1019: `rss_guard.py`, and the gate's tests run under it. **DoD**: a
      planted test that allocates past the limit is killed and fails the gate.
      **Result**: killed at 2178 MiB of 2048, the gate's one failure
- [x] AWU 1020: `mutants.py` (T11). **DoD**: a planted function no test checks
      leaves a missed mutant, which fails the run. **Result**: four mutants
      missed and the run failed; with a checking test, all caught and it passed
- [x] AWU 1021: `fuzz/` outside the workspace and its check (T7), and the
      scratch-directory rule (T15). **DoD**: a crate listed in
      `UNTRUSTED_INPUT` without a target, and a test naming
      `CARGO_TARGET_TMPDIR` outside the scratch helper, each fail the gate.
      **Result**: each failed its step, and the selftest holds both; the
      helper itself waits on §3's question 6
- [x] AWU 1017: `TESTING.md`'s V rows restated to ADR-0008's amendments and
      `CHANGELOG.md` in place of §5, with `workspace.py`'s checks. **DoD**:
      `CHANGELOG.md` and `Cargo.toml` disagreeing fails the gate. **Result**:
      each ahead of the other failed `workspace.py`, as did a PATCH raising
      `rust-version`
- [x] AWU 1018: `SECURITY.md`, and `AGENTS.md`, `AUDITING.md` and
      `PLANNING.md` restated to ADR-0011 to 0013. **DoD**: `documents.py`
      passes and AUDITING.md's step table matches the gate's step lines.
      **Result**: it passes, and the table's 16 rows are the gate's 16 steps
      in order
- [x] Retrospective and refactoring (PLANNING.md §7). **Result**: four
      proposals, all taken (ADR-0012's fourteenth amendment); §1 cut back to a
      snapshot
- [x] **Accepted when** the gate passes on the empty crate and `selftest.py`
      shows every check failing on the defect it exists to find. **Result**:
      the gate passed on the clean tree at `d795e0c`; `selftest.py` gained 13
      cases for the checks it lacked, 42 in all, each failing for its reason.
      Outside it, as its docstring says, each shown to fire once when written
      (ADR-0012's amendments): `tests.py`, which needs the workspace built
      again; `pre-push`, `leak_input.py` and the commit hooks' betterleaks
      calls, which need a repository to push to or the personal rules; and
      the gate's steps that run cargo alone (ADR-0012's fifteenth amendment)

### Phase 79 — The rewrite

[ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md). Blocked on Phase
78. Its close sets 0.11.0, the first version since 0.10.0 (ADR-0008,
2026-12-12 amendment).

The first units, the human's choice on 2026-12-13; the rest are written out as
these near completion (PLANNING.md §1).

- [x] AWU 1022: Freehand's `runtime/agent.py` read in full, with what
      `bash`'s output setting does, at `67a9683`, and what it settles
      recorded in ADR-0013. **DoD**: the record names the commit, each file
      and the characters read, and nothing it rests on is marked as read only
      in summary. **Result**: ADR-0013's 2026-12-13 amendment; the
      interface's files, the human's choice, are read by the unit that builds
      the terminal interface
- [x] AWU 1023: §3's question 6 answered by measurement and a record, and
      `src/scratch.rs` written. **DoD**: a test that writes a file passes
      inside the helper's directory, and T15's check passes. **Result**:
      `tests::scratch_dir_is_the_tests_own` passes, and failed with the
      directory one level too low, shared, or without the crate's name
- [x] AWU 1024: the provider's type, the scripted fake provider, and a loop
      that runs one turn with no tool. **DoD**: an end-to-end test on the fake
      passes, and fails when one character of its script changes. **Result**:
      `turn::tests::a_reply_without_a_tool_call_ends_the_turn` passes, and
      failed with the reply's text or a message's id changed in its script
- [x] AWU 1025: `bash` as Freehand's (ADR-0013's 2026-12-13 amendment): a
      default timeout of 120 s, each command in a session of its own, killed
      with its process group on a timeout or an interrupt, its output in a
      file and cut in the middle past 40,000 characters. **DoD**: a test
      shows a timeout leaves no descendant, and fails with the kill taken out. **Result**:
      `bash::tests::a_timeout_kills_the_group_and_leaves_no_descendant`
      passes, and failed with the leader alone killed and with no group of
      its own
- [x] AWU 1026: the history's first layer, the editable transcript, and its
      last-good copy. **DoD**: a test restores an unreadable transcript from
      the copy. **Result**:
      `transcript::tests::an_unreadable_transcript_is_restored_from_the_last_good_copy`
      passes, and failed with the transcript read in place of the copy; the
      loop does not call the layer yet
- [x] AWU 1027: the loop keeps the transcript as Freehand's `run_turn`: an
      edit taken up before each call and after the tools, with Freehand's
      note; the transcript saved after each response; an edit the service
      rejects with HTTP 400 replaced by the last-good copy, with a note, and
      the call made again. 422 and a rejection inside the stream wait for the
      real provider, which reads the error's code. **DoD**: a test shows a
      rejected edit replaced by the copy with the note, and fails with the
      revert taken out. **Result**:
      `turn::edit::tests::a_rejected_edit_is_reverted_with_a_note` passes, and
      failed with the revert taken out
- [x] AWU 1028: the history's third layer, `log/journal.jsonl`, as
      Freehand's `journal`: one JSON line appended per event, `ts`, `turn`
      and `kind` with the event's fields, for what `rad` does now — a model
      call, the reply, a tool call, `bash`'s result, a tool's failure, a
      transcript's edit and revert, an interrupt. Tokens, cost and the
      person's messages wait for the meter and the interface. **DoD**: a test
      reads a turn's journal in order and a second turn's lines after the
      first's, and fails with the file truncated in place of appended to.
      **Result**: `turn::tests::the_journal_holds_each_turns_events_in_order`
      passes, and failed with the file truncated
- [x] AWU 1029: the history's fourth layer, the call trace, as Freehand's
      `calltrace.py` (read in full, 67a9683): `blobs.jsonl`, each distinct
      JSON value once under the SHA-256 of its JSON, with `sha2`, the human's
      approval (Rule 20); `requests.jsonl`, each request as the items it
      keeps from the last and those it adds, its response, and each edit;
      kept beside the session, outside every directory the model reads. The
      request's frame holds only the items until the real provider. **DoD**:
      a test rebuilds a request from the trace and matches its SHA-256, and
      fails with the kept prefix miscounted. **Result**:
      `trace::tests::a_request_is_rebuilt_from_the_trace` passes, and failed
      with the kept prefix counted one too many
- [x] AWU 1030: the meter, as Freehand's `account` and `status_line`: each
      response's tokens counted and priced from Freehand's table, a request
      past its long-context threshold at the long rates; the status line a
      note after each response that runs on; `max_cost_usd` stopping the
      turn. The settings are passed in until `config.json` exists, and the
      totals are not yet kept across a restart. **DoD**: a test prices a
      scripted call past the threshold and stops the next at the cap, and
      fails with the threshold ignored. **Result**:
      `turn::tests::a_long_call_is_priced_long_and_the_cap_stops_the_turn`
      passes, and failed with the threshold ignored and with the cap unchecked
- [ ] The terminal interface's unit reads Freehand's `ui.py` and `tui.py`
      in full first (the human's choice, 2026-12-13)
- [ ] Providers, `bash` with a default timeout, the history as Freehand's four
      layers — the editable transcript, its last-good copy, the append-only
      journal and the trace outside the model's directories — the meter,
      Freehand's prompt, and the terminal interface with rewind by fork, each
      with a scripted-provider test. Freehand's `runtime/agent.py` is read in
      full first: only its first 39,903 characters were read on 2026-12-12
- [ ] As Freehand has them (ADR-0013): undo of files by snapshots under
      `~/.rad/`, sessions under `~/.rad/`, no project configuration, `rad mcp`
      reached through `bash`, the environment policy, hooks, turn and cost
      caps, the reminder, forking and export
- [ ] The format version of the session's layout and the journal, and a fuzz target for each untrusted
      input: the provider's stream, the history file, skill frontmatter, the
      configuration
- [ ] `ARCHITECTURE.md` and `README.md` rewritten to what is built
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** ADR-0011's parts are there, with ADR-0013's changes

### Phase 80 — Freehand's other interfaces

[ADR-0013](docs/adr/0013-where-freehand-has-decided-rad-follows.md): the web
interface, the desktop app and an ACP server, as Freehand has them. After Phase
79; written out when it starts.

### Phase 71 — Microkernel Migration: extensions to modules

Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md);
kept until Phase 79 deletes its subject.

`ARCHITECTURE-NEXT.md` §9, stages 3–8; stages 3–6 are done and stage 9's moves
landed with AWU 990.

- [ ] Stage 8: `ext/rad-orchestrator`'s three remaining files — `orchestrator.rs`,
      `runner/done.rs`, `reasoning.rs`. `runner/snapshot_targets.rs` moves with
      `done.rs` into `modules/agent-loop`, sharing `PATH_KEYS` with the digest
      there, and gains a test that observes the snapshot request the module
      actually sends. Today only the build holds the call site to it (§1)
- [ ] Stage 9: fold `src/dag.rs` into `src/kernel/`, and settle `src/session.rs`
      and `src/terminal.rs` as §1 describes
- [ ] Retire `kernel.dag`: `SharedState::dag`, its arm in `handle_kernel`, the
      `Arc` written at `src/orchestrator.rs:104` that nothing updates, and the
      duplicated comment block left above that constructor's `Self {`.
      `modules/agent-loop` asks `dag.get` instead. Blocked on the record §3's
      question 2 needs (PLANNING.md §2, item 2)
- [x] AWU 1007: `ARCHITECTURE-NEXT.md` §9.3 says what landed — ✅ on stage 3
      (AWU 956–958), stage 9's moves (AWU 985–990) above stage 8 (in progress,
      AWU 979–984), and why they ran in that order. Stage 9 gets no ✅: its
      criterion is what §3's question 5 asks. §5's tree names the 13 directories
      `ls modules/` lists, `llm-transport-raw` as unbuilt, and `models/`. The
      old names elsewhere in the file are unchanged: 22 lines
      (`grep -c 'ui-repl\|mcp-bridge\|llm-transport-openai' ARCHITECTURE-NEXT.md`)
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** `ext/` is empty and stage 9 holds as [ADR-0009](docs/adr/0009-stage-9-is-accepted-on-what-the-host-keeps.md)
      restates it: the host keeps `process_event_loop`, the REPL's input and
      `load_session`

### Phase 75 — The rules get their checks

Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md); kept
until Phase 79 deletes its subject.

Phase 74 put the harness in place; this one closes the distance between a rule
being written and a rule being held. Of `CODING.md` and `TESTING.md`'s 40 rule
rows, 6 name only a real enforcer, 12 name one for part of the rule, and 22 say
only "nothing" — several of those last permanently, since no script holds "a
structural absence is a type".

One rule per unit, each landing its fix and its check in the same commit
(AGENTS.md, "Changing the rules"). Largest first by what stands in the way,
after the version rules, which ADR-0008 decided and Phase 76's close is waiting
on:

- [x] AWU 1005: one version (ADR-0008). `[workspace.package] version = "0.9.0"`;
      the 18 non-detached members take `version.workspace = true`; the 13
      modules' manifests report `env!("CARGO_PKG_VERSION")`; `TESTING.md` V1
      and V2 restated; `workspace.py` checks V1. The number does not move in
      this unit. **DoD**: `workspace.py` fails on a member given back its own
      `version`, and on the detached template given `version.workspace`; the
      MCP `clientInfo` and `rad --version` report the same version. **Result**:
      the three mutations each fail `workspace.py` with their own V1 message —
      the third only after the check was moved ahead of `cargo metadata`, which
      cannot read a workspace whose version is missing and had been failing
      first, with a traceback and no message. `the_server_is_told_rads_own_version`
      in `tests/mcp_module_tests.rs` records the `initialize` request's
      `clientInfo`; with `modules/mcp` given back `version = "0.1.0"` it fails on
      `"0.1.0"` against `"0.9.0"`. `rad --version` prints `rad 0.9.0`
- [x] AWU 1006: Phase 76's close sets 0.10.0. §5 gains its row, the commit
      carries the local tag `v0.10.0` (V4), and `workspace.py` checks V3.
      **DoD**: `workspace.py` fails when §5's last row and `Cargo.toml`
      disagree, and passes at 0.10.0. **Result**: with the row removed it
      fails "section 5 ends at 0.9.0, Cargo.toml states 0.10.0", with the
      version left at 0.9.0 it fails the reverse, and both files compared
      byte for byte after restoring
- [ ] Rule 9: `let_underscore_must_use`, 362 sites, most of them best-effort
      channel sends — the rule may need restating before it can be held
- [ ] Rule 18: `print_stdout` and `print_stderr`, 168 sites, 4 of them the `ui`
      module's own output, which `project.py` has to be told may print
- [ ] Rule 6: `HashMap` and `HashSet`, 68 sites, and the `clippy.toml` list
      without which `disallowed_types` bans nothing
- [ ] Rule 7: wildcard arms over an enum, 43 sites, one of them in
      `check_permissions`
- [ ] `clippy::pedantic` into `[workspace.lints]`, 52 findings (section 4)
- [ ] Rule 19: the 5 `#[allow]` become `#[expect]` with reasons, which
      `allow_attributes` can then hold
- [ ] Rule 2, Rule 15, Rule 17's remainder, Rule 20, and `source.py`, whose
      three checks all wait on the rows above (section 4)
- [ ] Retrospective and refactoring (PLANNING.md section 7)
- [ ] **Accepted when** no row in either table says only "nothing" except the
      ones a script cannot hold, and each of those says why

### Phase 77 — The decisions are left to the model

Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md); kept
until Phase 79 deletes its subject.

[ADR-0010](docs/adr/0010-the-decisions-are-left-to-the-model.md). Each item is
a unit; their scope and Definition of Done are written out when the phase
starts (PLANNING.md §1).

- [ ] Record: the form of the `bash` tool, on `spawn` or a one-tool MCP server
- [ ] Record: how the model prunes a history that is a DAG
- [ ] A meter after every turn: context size, tokens, cost, elapsed time
- [ ] A runtime prompt that describes the environment and states no rules
- [ ] The `bash` tool, its timeout and detachment the model's to set
- [ ] The model prunes its own history; windowing, the 2000-character tool
      output cut and the digest are deleted, and the L3 backoff becomes the one
      last-resort fallback
- [ ] Delete the circuit breaker, the `policy` module and its gate in
      `modules/mcp`, and `hitl_enabled`
- [ ] `AGENTS.md` and project skills load only from a trusted folder
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** nothing in the list ADR-0010 discards is left in the
      code, and what it adds is there

### Phase 72 — Microkernel Migration: DAG/UI extraction and author tooling

Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md); kept
until Phase 79 deletes its subject.

`ARCHITECTURE-NEXT.md` §9, stages 9–10. Blocked on Phase 71.

### Phase 73 — Windows support, through WSL2

[ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)'s 2026-12-12
amendment: the Linux build under WSL2, no native Windows build. After Phase 79.

- [ ] `README.md` names WSL2 as the way to run `rad` on Windows
- [ ] The scripted-provider tests pass under WSL2, run once by hand before the
      first release that claims it, the result in the commit
- [ ] **Accepted when** both are done

## 3. Open questions and spikes

Each question is answered by a measurement and a record, never in passing by an
implementation (PLANNING.md §2).

| # | Question | Answered by |
|---|---|---|
| 1 | How does a module ask the host a question? `GetDag`, `GetActiveLlmProfile` and `GenerateLlmStream` stayed in the extension because a module has no way to ask (`modules/agent-loop/src/messages.rs`) | **Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)**, which deletes what it asks about. Before: §3.6.1's async wasmtime, which no stage lands. `ARCHITECTURE-NEXT.md` §8 records it with the main loop (ADR-0009) |
| 2 | Has `SharedState::dag`'s stated expiry arrived? Its doc comment says the field goes when `dag` becomes a module, which AWU 990 did (`src/kernel/shared.rs`) | **Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)**, which deletes what it asks about. Before: **Measured.** The callers were read: `handle_kernel`'s `kernel.dag` arm returns `self.call(from, "dag", "dag.get", "{}")` whenever `dag.get` has a provider, and since AWU 990 made the module required that is every production boot. The `self.dag` branch beneath it is reached only by `tests/agent_loop_tests.rs:252,280`, which set the field themselves, and the one write in production (`src/orchestrator.rs:104`) is never followed by another, so what that branch would return is the graph as it stood at boot. The expiry has arrived; the record is what the AWU in §2 waits on |
| 3 | Do ADRs replace a place for rationale or add a fifth one? | ADR-0001, and the row PLANNING.md §6 gains |
| 4 | `rad` reads untrusted input — LLM responses, MCP JSON-RPC, skill frontmatter. Does it get fuzz targets, and for which crates? | **[ADR-0012](docs/adr/0012-the-rewrites-harness-is-brodos-cut-to-rad.md).** A fuzz target for each of the provider's stream, the history file, skill frontmatter and the configuration; the check in Phase 78 (AWU 1021), `fuzz/` with its first target in Phase 79 |
| 6 | Where does the test scratch helper (`TEST_SCRATCH`, TESTING.md T15) put each test's directory? brodo's is under `CARGO_TARGET_TMPDIR`, which cargo does not set for the unit tests in `src/`: measured 2026-12-13, `None` at compile time and at run time in a binary's unit test | **[ADR-0012](docs/adr/0012-the-rewrites-harness-is-brodos-cut-to-rad.md)**, 2026-12-13. `<target>/tmp/<crate>/<test>`, `<target>` three levels above the test binary: it follows `CARGO_TARGET_DIR`, which `CARGO_MANIFEST_DIR` does not, and is where cargo's `CARGO_TARGET_TMPDIR` would be (AWU 1023) |
| 5 | Which stage moves the main loop? §3.6.7 says the kernel's scheduler loop "is `main`" and §3.6.4 draws a flow where `ui-repl` suspends in `term-read-line` while other modules run. Neither exists: `process_event_loop` is the host's, `async_support` is off, and `llm.next` can block ~15 s, so it cannot be pumped from the event-loop thread (AWU 979). No row in §9.3 lands any of it, yet stage 9 is accepted on "the Core that remains is the kernel", and §8 does not record the gap | **Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md)**, which deletes what it asks about. Before: **[ADR-0009](docs/adr/0009-stage-9-is-accepted-on-what-the-host-keeps.md).** Stage 9's criterion is restated to what the host keeps; the loop moving has no stage, and `ARCHITECTURE-NEXT.md` §8 records the gap |

No spike has been run. A spike is a throwaway prototype, run only when the human
asks for one.

## 4. Administrative items still open

**Superseded by [ADR-0011](docs/adr/0011-rad-is-rewritten-as-one-binary.md),
2026-12-12.** Every item below concerns code the rewrite deletes — the
extension world, the kernel, the permission gate, the snapshot path, the old
dependencies and lint sites, and the pass merging the two architecture
documents — and is kept until Phase 79 deletes its subject. What carries into
the new code does so as a rule held from its first line (Phase 78), not as a
site to fix. Two things stay open beyond that: the `~/.rad/config.json` cleanup,
restated below, and the two measurements about `docs/plans-archive.md` at the
end, which describe the archive and not the code.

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
- **Config-file cleanup stays deferred** until Phase 79 closes, when the new
  configuration replaces the file, with the exception already taken: `~/.rad/config.json` was brought current in AWU 976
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

**`scripts/audit/lint_filter.py` is in the repository and nothing runs it.**
It came from `project_template_rust` unchanged in AWU 998, where the template's
gate uses it for two steps `rad` has not adopted: the panic lints over
production code only (Rule 2) and `indexing_slicing` over the crates that read
untrusted input (Rule 3). Both are AWU 1002 onward, and the helper is what
keeps each step's findings to its own lints. Kept rather than deleted for that
reason, and recorded here so it is not mistaken for a check that runs.

**Known flake, unresolved.** One `cargo test --workspace` run during AWU 963
reported `122 passed / 1 failed`; cargo's fail-fast truncated the run, so 122 is
a partial count. It did not reproduce across five subsequent full runs, and the
failing test's name was not captured. Recorded so a recurrence is recognised
rather than investigated from scratch.

~~**Release numbering is inconsistent with its own record.**~~ Closed by
ADR-0008 and AWU 1005–1006: one version, 0.10.0, held by `workspace.py`. The
phase labels up to `(v0.75.0)` in `docs/plans-archive.md` and the `v0.0.0` tag
on `c402bb3`, a security commit from 2026-07-04, stay as history; they were
never releases.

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
