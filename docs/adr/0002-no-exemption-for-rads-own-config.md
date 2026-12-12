# ADR-0002: `rad`'s own configuration directory has no exemption in the permission gate

- **Status**: Superseded by ADR-0011
- **Date**: 2026-10-19

## Context

`f0d9cea` (2026-07-24) added `is_rad_config`, matching
`canonical_target.to_string_lossy().contains(".rad/")`, to `has_path_permission`
so that an extension could read `rad`'s own configuration, which lives at
`~/.rad/config.json`, outside the workspace. `3fee14d` (2026-07-25) widened it:
the `FileRead`/`ListDir` arm of `check_permissions` gained a shortcut returning
`Ok` for any path containing `.rad/config.json`, `.rad/rad.json` or `.rad`, and
a bare `.rad` disjunct joined `has_path_permission`. Neither commit message
gives a reason; both predate the convention that a commit carries its own.

Substring matching is not directory matching. `.radicle` contains `.rad`, and so
does `not.radical`. AWU 995's tests demonstrated both bypasses by execution
rather than by reading: any path whose text contained `.rad` was readable
whatever `fs_read_allow` said, and inside `has_path_permission` the same
substring satisfied the workspace-containment requirement, so an allow pattern
naming somewhere outside the workspace became writable.

What the exemption was for no longer needs it. Every module reads the filesystem
through WASI preopens and `std::fs` — `agent-loop`, `mcp` and `skills` each
record the move off `FileRead`/`ListDir` in their own source. The one remaining
caller of the `FileRead` RPC is `read_rule_file` in
`ext/rad-orchestrator/src/llm.rs`, which reads `.agents/AGENTS.md` and
`AGENTS.md` inside the workspace, and `rad-orchestrator` is configured with
`fs_read_allow: ["*"]`, which returns true before any containment check.

## Decision

The exemption is removed, not narrowed. `has_path_permission` requires a target
to match an allow pattern **and** to sit under the workspace, as it did before
`f0d9cea`, and the `FileRead`/`ListDir` arm consults the allow list with nothing
ahead of it. The dead `|| pattern == "*"` disjunct goes too: the loop's own
early return already covered it.

Narrowing was the alternative — a path component equal to `.rad`, or an explicit
list of `rad`'s own locations. Removal was chosen because nothing in the tree
needs the exemption, and `PLANNING.md` §4 prefers removing a mechanism to
narrowing one.

## Consequences

- **`*` is the only way to reach outside the workspace.** An allow pattern
  naming a directory outside it grants nothing, because the containment
  conjunct always applies. That is pre-`f0d9cea` behaviour, and it is what
  `f0d9cea` was working around. An extension that must read `rad`'s own config
  and cannot be given `*` has no setting that grants it. `ROADMAP.md` §4 carries
  that as open; `CONFIG.md` §1.5 states it.
- Asserted by `an_allow_pattern_outside_the_workspace_grants_nothing`, which
  also shows `*` granting the same read, so the test discriminates rather than
  merely passing.
- No module is affected, because none uses the `FileRead` or `ListDir` RPC, and
  `rad-orchestrator` is unaffected because of `*`.
- Three tests changed direction rather than being deleted: they asserted the
  bypasses and now assert the refusals.
