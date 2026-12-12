# Security

## Reporting a vulnerability

Report a vulnerability privately, through GitHub's private vulnerability reporting:
[open a report](https://github.com/akahmys/rad/security/advisories/new) from the
repository's Security tab. Do not report one in a public issue.

Say which version, and give the steps that show it and what happened. One person
maintains `rad`: a report is answered once it is read, and no time is promised.

## What `rad` does not protect you from

`rad` is being rewritten (ADR-0011); until Phase 79 builds it, the binary does nothing.
What follows is what the rewrite is, by the records that decide it.

**`rad` has no sandbox and no approval prompt.** The model's one tool is `bash`, which
runs with your rights, in your working directory, with your whole environment: `rad`'s
own provider keys, and any other credential in it, included (ADR-0011, ADR-0013). The
model can read whatever you can read, change whatever you can change, and reach whatever
your network can reach. Undo restores the working tree's files only; nothing it sent or
changed elsewhere comes back.

**The threat is what the model reads.** A file, a web page, a command's output or a
repository's `AGENTS.md` can hold text written to direct the model: to send a key or a
file away, or to run a command you would not. The model may follow it. `rad` does not
try to tell such text from your own instructions, and cannot.

**The defence is where you run it.** Run `rad` in a container or a virtual machine that
holds only the files, credentials and network access the task needs. An environment
policy can keep variables such as `*KEY*`, `*SECRET*` and `*TOKEN*` from `bash`
(ADR-0013); it keeps them from the environment only, not from a file the model can read.

## What is in scope

A report is in scope when `rad` does less than it says:

- it loads `AGENTS.md` or a project skill from a folder you have not trusted;
- it passes `bash` a variable its environment policy excludes;
- input it cannot trust — a provider's stream, a session's history, skill frontmatter
  or its configuration — makes it panic, hang, or use memory or time out of all
  proportion (TESTING.md T7).

Out of scope: anything the model does through `bash` with your rights, which is what
`rad` is for, including a command an injected instruction led it to run.

## Supported versions

The latest release alone is fixed, by a PATCH of it (TESTING.md V2). No release since
0.10.0 holds the rewrite; its first is 0.11.0.
