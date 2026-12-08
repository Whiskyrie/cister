# Brief: aar

## What

Close the loop after each change with an After Action Review, and harden three
gates that today hold only on paper:

1. **AAR at stage 6.** `archive` needs `aar.md`, with four filled sections:
   `## Expected`, `## Actual`, `## Why` (the gap and its cause) and `## Next`
   (what to do differently). `cister archive` refuses until it is valid, then
   appends the `## Next` section to `cister/lessons.md` under the change's name
   and date. Stage 1 tells the agent to read `cister/lessons.md` first, if it
   exists. No approval: the agent writes it and shows it to the human.
2. **Stale verification.** `cister verify` records a fingerprint of the
   project's files (outside `cister/`). If the files change afterwards, the
   change drops back to stage 5 with "code changed since the last verify".
   A commit with the same content does not count as a change. Outside a git
   repository nothing is recorded and nothing changes from today.
3. **Hermes guard.** `cister guard` also reads the Hermes hook payload
   (`write_file`/`patch`, path in `tool_input.path`). The README shows the
   block to add to `~/.hermes/config.yaml`; `init` does not touch files
   outside the repository.
4. **CI snippet.** The README shows a GitHub Actions job that installs cister
   with `cargo install --git` and runs `cister validate`.

## Why

Today nothing learned in one change reaches the next one: the agent repeats
the same mistakes. The README also lists two limits that can be closed
cheaply: a passing verify survives later code edits, and Hermes has no real
gate. `validate` in CI is the only gate that holds for every harness, but
nothing tells users how to set it up.

## Approach

AAR stays inside stage 6, so there are still six stages. Archived changes
without `aar.md` (the three already in the archive) stay valid; open changes
are checked like `verify.md`. The fingerprint uses git's file list and blob
hashes (tracked plus untracked, not ignored), so it is cheap enough for the
guard and survives commits; a git failure after a fingerprint was recorded
counts as stale, never as a block of the guard itself. Trade-off: outside git
the staleness check does not exist.

Left out, and kept as stated limits: blocking file writes made through the
shell (Bash/`terminal`), since a reliable check would need to parse shell
commands; writing the Hermes config automatically; a `cister aar` wizard;
and generating the CI workflow from `init`.
