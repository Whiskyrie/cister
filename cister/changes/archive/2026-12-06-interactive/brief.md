# Brief: interactive

## What

Interactive prompts in the terminal, for humans who write the artifacts by
hand: a `cister spec` wizard, a `cister brief` wizard, a selector in
`cister approve`, and a name prompt in `cister new`.

## Why

Writing `brief.md` and `spec.md` by hand means remembering the exact
headings `validate` checks. A guided prompt, like `pnpm approve-builds`,
writes them in the right format and makes cister usable without an agent.

## Approach

Use the `inquire` crate (a sixth dependency, for terminal prompts).

- `cister spec` asks, in a loop, for a requirement name and sentence, then
  scenarios (name, Given, When, Then), asking "another scenario?" and
  "another requirement?". If `spec.md` exists it asks: append, start over or
  cancel, warning that changing the spec drops its approval.
- `cister brief` asks for What, Why and Approach. If `brief.md` exists it
  asks: overwrite or cancel, with the same warning.
- `cister approve` with no name and several changes waiting shows a list to
  pick from, prints the file, and asks for confirmation.
- `cister new` with no name asks for it and re-asks until it is valid.

Long texts are typed as one line each in the prompt. The prompts only run
in a terminal: without one, the wizards exit 1 saying they need a terminal,
and `approve` and `new` keep today's non-interactive behaviour, so agents are
unaffected. The prompt code stays in the binary; the text it writes is
built by library functions that the tests call directly.
