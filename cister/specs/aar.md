# Spec: aar

## Requirement: AAR closes stage 6
At stage 6 a change needs `aar.md` with four non-empty sections, `## Expected`, `## Actual`, `## Why` and `## Next`, before `cister archive` runs. It needs no approval.

### Scenario: Verified change without an AAR
- Given an open change whose verification passed and no `aar.md`
- When the agent runs `cister next`
- Then it shows stage 6 of 6, `Missing: aar.md`, and the archive instructions with the AAR skeleton

### Scenario: Invalid AAR
- Given a verified change whose `aar.md` lacks `## Why` or has an empty `## Next`
- When the agent runs `cister next`
- Then it shows `Invalid: aar.md:` with one reason per missing or empty section

### Scenario: Archive refuses without a valid AAR
- Given a verified change with no valid `aar.md`
- When the agent runs `cister archive`
- Then it exits 1, the error names `aar.md`, and nothing moves

### Scenario: Archive with a valid AAR
- Given a verified change with a valid `aar.md`
- When the agent runs `cister archive`
- Then it archives as before, `aar.md` moves with the change, and `cister/lessons.md` gains a `## <name> (YYYY-MM-DD)` heading followed by the text of the `## Next` section

### Scenario: Lessons accumulate
- Given `cister/lessons.md` already has entries
- When another change is archived
- Then its entry is appended after the existing ones, which stay unchanged

### Scenario: Explore reads the lessons
- Given any change at stage 1
- When the agent runs `cister next`
- Then the instructions tell it to read `cister/lessons.md` first, if it exists

## Requirement: validate knows the AAR
`cister validate` checks `aar.md` in open changes like the other artifacts, and does not require it in archived changes.

### Scenario: AAR before verify
- Given an open change at stage 4 with an `aar.md` and no verification recorded
- When `cister validate` runs
- Then it reports that `aar.md` exists before implement is done and exits 1

### Scenario: Invalid AAR in an open change
- Given an open change at stage 6 with an `aar.md` missing a section
- When `cister validate` runs
- Then it reports `aar.md is invalid` and exits 1

### Scenario: Old archived changes
- Given archived changes without `aar.md`
- When `cister validate` runs
- Then it reports no problem for the missing `aar.md`

## Requirement: A verification goes stale when the code changes
In a git repository, `cister verify` records a fingerprint of the content of every tracked or untracked, not ignored, file under the project root, except `cister/`. When the current fingerprint differs from the recorded one, the change is at stage 5 again.

### Scenario: Code edited after a passing verify
- Given a change verified in a git repository
- When a file outside `cister/` is edited, added or deleted
- Then `cister next` shows stage 5 with `Stale: code changed since the last verify; run it again`

### Scenario: Commit after verify
- Given a change verified in a git repository
- When the changes are committed without editing them
- Then the change stays at stage 6

### Scenario: Writing inside cister/
- Given a change verified in a git repository
- When `aar.md` or any file under `cister/` is written
- Then the change stays at stage 6

### Scenario: Not a git repository
- Given a project outside git
- When `cister verify` passes
- Then no fingerprint is recorded and later edits do not move the change back

### Scenario: Old state files
- Given a `state.toml` whose verification has no fingerprint
- When cister reads it
- Then it loads, and the verification counts as it does today

### Scenario: Guard during a stale verify
- Given a change at stage 5 because its verification went stale
- When the agent edits `src/main.rs`
- Then `cister guard` allows it, as at stage 5 today

## Requirement: Guard reads the Hermes payload
`cister guard` takes the edited path from `tool_input.file_path` (Claude Code) or `tool_input.path` (Hermes `write_file` and `patch`), and blocks with exit code 2 in both cases.

### Scenario: Hermes write before implement
- Given an open change at stage 2
- When the hook receives `{"tool_name":"write_file","tool_input":{"path":"src/main.rs"},"cwd":"<root>"}`
- Then `cister guard` exits 2 and names the change and its stage on stderr

### Scenario: Unknown payload
- Given hook JSON with neither `file_path` nor `path`
- When `cister guard` runs
- Then it exits 0, as today

## Requirement: README documents the new gates
The README describes the AAR in the stage table and commands, the stale verification, the Hermes hook block for `~/.hermes/config.yaml`, and a GitHub Actions job that installs cister with `cargo install --git` and runs `cister validate`. The stated limits no longer say a passing verification survives code changes inside git, and still say shell writes are not blocked.

### Scenario: Reading the README
- Given the README after this change
- When a user looks for how to enforce cister in CI or in Hermes
- Then each has a copyable block
