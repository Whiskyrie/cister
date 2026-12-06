# Brief: agent-ux

## What

Five fixes found by using cister as an agent would:

1. `cister guard` also allows code edits at the archive stage, so a typo
   found after a passing verify can be fixed without archiving first.
2. The test command can be saved once. `cister verify` with no command runs
   the `test_command` from `cister/config.toml`; `cister verify -- <cmd>`
   still runs the given command.
3. A new `cister list` shows every open change with its stage, then the
   archived changes.
4. `cister next` prints the real change name in the stage instructions
   instead of the `<name>` placeholder.
5. `cister guard` is hidden from `cister --help`, since only the hook calls it.

## Why

An agent using cister in a real session hits these first. Item 1 blocks a
normal fix after verify. Item 2 makes the agent repeat the test command on
every run. Item 3 leaves no way to see the changes without listing folders.
Items 4 and 5 are small frictions in the text the agent reads.

## Approach

All five are small and touch separate places (`guard.rs`, `verify.rs` and
`main.rs`, a new `list` command, `next.rs`, `main.rs`). The spec and the
README are updated together. Editing code at archive leaves the passing
verification in place; that is already a stated limit, and the README keeps
saying to re-run `cister verify` before archiving. `cister/config.toml` is
optional: `init` does not create it, and `verify` with no command and no
config fails with a message saying how to set it.
