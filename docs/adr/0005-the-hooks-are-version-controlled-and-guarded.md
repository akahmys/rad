# ADR-0005: The commit hooks are version controlled, and getting round them is guarded

- **Status**: Amended
- **Date**: 2026-10-20

## Context

One hook was installed and it was not part of the repository.
`.git/hooks/pre-commit` ran `betterleaks git --pre-commit --staged`, which is the
right scan, from the one place a clone does not copy. A fresh clone therefore had
no scan at all, there was no `commit-msg` hook, and nothing held
`AGENTS.md`'s "Changing the rules" — a rule could change in a commit that named
no record.

AWU 998's first attempt at this entry in `AGENTS.md` said no hook was installed,
on the strength of `core.hooksPath` being unset. That only means the default
`.git/hooks` is used. The claim was corrected in the same commit that made it.

The gate (ADR-0004) scans the history, so a commit that skipped a hook is found
eventually. "Eventually" is after the secret is in the history, which is the
case rewriting history exists for and the case this record is about avoiding.

## Decision

The hooks live in `scripts/hooks/` and are installed once per clone:

```bash
git config core.hooksPath scripts/hooks
```

`pre-commit` scans the staged change with the repository's rules and with the
personal rules, then runs `paths.py`. `commit-msg` scans the message, which
`pre-commit` never sees, and runs `commit_msg_check.py`: the message is in
English, and a staged change to a rule file carries a record, named in the
message and staged alongside. Both fail closed — a missing `betterleaks` or a
missing personal rules file stops the commit rather than letting it through
unscanned, and each of those two branches was run to confirm it exits non-zero.

The gate checks that `core.hooksPath` points at `scripts/hooks`, so a clone
where the install step was skipped fails the audit rather than committing
unscanned.

`.claude/settings.json` runs `scripts/hooks/claude_guard.py` before every shell
command Claude Code makes. It blocks `--no-verify` on the commands that make a
commit, any change to `core.hooksPath` other than the install step, and
`git push`. It reads only a git invocation, and only after heredoc bodies and
quoted strings are removed, so a commit message that contains the words
`git push` is data rather than a command — 24 cases were run against it, 13 that
must pass and 11 that must not.

**The guard is a guard rail, not a containment boundary.** A command written
another way — `sh -c`, a variable, a shell function — passes it, and so does any
tool that is not Bash. That is the same thing `AGENTS.md` principle 4 says about
the permission lists, and the reason the gate's history scan stays.

## Consequences

- A clone must run the install step. The gate says so when it has not been run,
  which is the only reminder that does not depend on reading the README.
- The hook in `.git/hooks/pre-commit` stops running once `core.hooksPath` is
  set. It is superseded rather than deleted: it is not version controlled, so
  removing it is a change to someone's working copy and not to the project.
- `commit_msg_check.py` cannot check whether the human approved a rule change.
  Nothing can. It checks only that a record exists and is named.
- Setting `core.hooksPath` is a change to a clone's git configuration, outside
  the tracked tree. It is reversible with `git config --unset core.hooksPath`,
  and undoing it fails the gate, which is the intended asymmetry.

## Amendment, 2026-10-20

The `core.hooksPath` pattern blocked reads as well as writes. It was
`core\.hookspath(?!\s+scripts/hooks\s*$)`, so `git config core.hooksPath`
with no value — a read, and the one **the gate itself makes** — matched, because
nothing followed the key for the lookahead to reject. The twenty-four cases this
record cites did not include a bare read, so the tests passed and the guard was
wrong; it surfaced the first time a command of that shape was run after the
guard was wired.

It is now two patterns: one for `--unset` on either side of the key, and one
requiring a value after it, which lets the install step through by the same
lookahead and lets a read through by requiring a non-space character at all. The
case list is twenty-eight, with both shapes of read among the fifteen that must
pass, and `--global` and a relative-path value among the thirteen that must not.

`project_template_rust` has the same pattern and the same behaviour.
