# Security

## Reporting a vulnerability

Report it privately through [GitHub's private vulnerability reporting](https://github.com/Whiskyrie/cister/security/advisories/new). Do not open a public issue. You should get a first answer within a week.

Only the latest release on `main` is supported.

## Known limits, not vulnerabilities

cister's gates are a rail against skipping a stage, not a barrier against an agent that wants to get around them. These are stated limits of the design ([docs/design.md](docs/design.md)), not bugs:

- An agent with shell access can edit `state.toml` by hand, write a file through the shell to get around the hook, or write a fake `verify.md`. None of this is prevented, and CI cannot tell a human from an agent.
- A verification that passed does not drop when the code changes afterwards.
- `cister approve` only checks that standard input is a terminal; a program that allocates a pseudo-terminal satisfies it.
- If `cister` is not on your PATH, the Claude Code hook fails with a non-blocking error and edits go through unguarded.

A way to bypass a gate that does not rely on one of these is worth reporting.
