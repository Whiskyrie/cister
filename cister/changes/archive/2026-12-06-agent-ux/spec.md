# Spec: agent-ux

## Requirement: Guard allows edits at the archive stage
`cister guard` allows a code edit while an open change is at stage 6 (archive), as it already does at implement and verify.

### Scenario: Fix a typo after a passing verify
- Given an open change whose verification passed, so it is at stage 6
- When the agent edits `src/main.rs`
- Then `cister guard` exits 0 with no output

### Scenario: Earlier stages still block
- Given an open change at stage 1, 2 or 3 and no change at stage 4, 5 or 6
- When the agent edits `src/main.rs`
- Then `cister guard` exits 2 and names the change and its stage on stderr

## Requirement: Saved test command
`cister verify` with no command runs the `test_command` from `cister/config.toml`, an array of strings such as `test_command = ["cargo", "test"]`.

### Scenario: Command from config
- Given `cister/config.toml` contains `test_command = ["cargo", "test"]` and a change at stage 5
- When the agent runs `cister verify`
- Then it runs `cargo test` and records it in `verify.md` exactly as `cister verify -- cargo test` would

### Scenario: Explicit command wins
- Given `cister/config.toml` sets `test_command`
- When the agent runs `cister verify -- true`
- Then it runs `true`, not the configured command

### Scenario: No command and no config
- Given no `cister/config.toml`, or one without `test_command`
- When the agent runs `cister verify` with no command
- Then it exits 1, writes nothing, and the error says to pass `-- <command>` or set `test_command` in `cister/config.toml`

### Scenario: Invalid config
- Given `cister/config.toml` is not valid TOML, or `test_command` is not a non-empty array of strings
- When the agent runs `cister verify` with no command
- Then it exits 1, writes nothing, and the error names `cister/config.toml`

### Scenario: next mentions the shortcut
- Given a change at stage 5
- When the agent runs `cister next`
- Then the detail line reads ``Run: cister verify -- <your test command> (or `cister verify` with test_command in cister/config.toml)``

## Requirement: List changes
`cister list` prints the open changes with their stage, then the archived changes, and exits 0.

### Scenario: Open and archived changes
- Given open changes `agent-ux` at stage 2 and `zeta` at stage 4, and an archived change `2026-12-06-add-login`
- When the human runs `cister list`
- Then stdout is exactly:
  ```
  open:
    agent-ux  stage 2 of 6: specify
    zeta  stage 4 of 6: implement
  archived:
    2026-12-06-add-login
  ```

### Scenario: Nothing yet
- Given a project with no open and no archived changes
- When the human runs `cister list`
- Then stdout is `no changes yet (run cister new <name>)` and the exit code is 0

### Scenario: A change with unreadable state
- Given an open change whose `state.toml` is corrupt
- When the human runs `cister list`
- Then its line shows `error: <message naming state.toml>` instead of a stage, the other changes are still listed, and the exit code is 0

## Requirement: Real change name in instructions
`cister next` replaces `<name>` in the stage instructions with the change name.

### Scenario: Name substituted
- Given an open change `agent-ux` at stage 1
- When the agent runs `cister next`
- Then the output contains `cister/changes/agent-ux/brief.md` and does not contain `<name>`

## Requirement: Guard hidden from help
`cister guard` is not listed by `cister --help`, but still works.

### Scenario: Help output
- Given cister is installed
- When the human runs `cister --help`
- Then the output lists init, new, next, approve, verify, archive, validate and list, and does not list guard

### Scenario: Hook still works
- Given the Claude Code hook calls `cister guard`
- When an edit is attempted
- Then `cister guard` behaves exactly as before this change
