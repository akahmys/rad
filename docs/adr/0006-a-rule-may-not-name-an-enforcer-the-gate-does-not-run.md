# ADR-0006: A rule may not name an enforcer the gate does not run

- **Status**: Accepted
- **Date**: 2026-10-20

## Context

`AGENTS.md` writing rule 4 lets a rule name what enforces it or say "nothing".
Phase 74's retrospective found that the harder half of that rule was the one
nothing held: a cell can name an enforcer that is not run, and such a cell reads
as checked while being exactly as unenforced as one that says "nothing" — worse,
because "nothing" is honest about it.

Three errors of that shape landed and were corrected during the phase itself.
`AGENTS.md` said no git hook was installed while one was. ADR-0004 said the gate
ran every mechanical check and then the tests, while the tests ran against
artifacts the gate never built. `CODING.md` Rule 13 named `cargo deny check`,
which does not pass. None of the three was caught by review; each was caught by
running something.

A check for this was proposed, and its first justification was wrong. The
proposal claimed it would have caught those three. Run against the commits where
they lived, it would have caught none: two were prose rather than table cells,
and the third named a command the gate does contain as a substring. What it does
catch is narrower and still worth having — a cell naming a script that does not
exist, a script the gate does not invoke, or a `cargo` subcommand the gate never
runs.

## Decision

`scripts/audit/documents.py` checks every "Enforced by" cell in `CODING.md` and
`TESTING.md`. A named `scripts/` path must exist and be invoked by the gate; a
named `cargo` subcommand must appear in the gate. A cell containing the word
"nothing" is exempt, because it claims nothing and is free to name a command
illustratively — Rule 12 cites `cargo tree -i cc` as how its list is derived and
Rule 13 cites the `advisories` check as the one deliberately left out.

Matching is coarse deliberately. A cell writes `cargo clippy -D warnings` where
the gate writes the same invocation with four more flags, and the gate reaches
the wasm target through a variable; a verbatim comparison reported four cells
that were perfectly honest. The first two words of a command, and a script path
whole, are what both ends agree on.

A hook under `scripts/hooks/` is an enforcer **git** runs, not the gate. What
backs it is the gate's check that `core.hooksPath` points at the hooks, and that
sub-check looks for the comparison rather than the words: the gate names
`core.hooksPath` twice, once in the check and once in the message telling you to
run it, so the first version passed with the check deleted.

## Consequences

- The check found a mistake in the same edit that added it. Rule 14's cell was
  rewritten to name `scripts/hooks/pre-commit`, and the first version of the
  check rejected it, because the model was "the gate runs it" and a hook is run
  by git. The model was wrong, not the cell.
- A cell may still be wrong in a way no script sees: naming a command that runs
  but does not check what the rule claims, which is what Rule 13 did. That is
  held by review.
- Prose outside the rule tables — `AGENTS.md`'s claims, a record's claims — is
  not covered. Two of the three errors above were of that kind.
- Three other proposals from the same retrospective were put to the human and
  declined: keeping each check's mutation in the repository, deriving the counts
  the documents quote from a script, and checking that every script runs on the
  system interpreter. The first of those would have caught the sub-check
  weakness above on its own.
