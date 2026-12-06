<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/cister-horizontal-color-on-dark.svg">
    <img src="assets/logo/cister-horizontal-color.svg" alt="cister" width="360">
  </picture>
</p>

# cister

One binary that carries the same way of working into any repository and any coding agent. Every change is a folder of artifacts (what changes, why, the tasks), and when it is done its spec stays with the project. The flow also holds the discipline of exploring before specifying, planning test-first, and only calling work done with evidence.

It is for people who work with coding agents and want a small, deterministic rail that keeps those agents from skipping stages. The CLI makes no model API calls.

Logo usage rules: [assets/logo/GUIDELINES.md](assets/logo/GUIDELINES.md).

## Install

```sh
cargo install --path .
```

## Quick start

```sh
cister init --harness claude,hermes   # creates cister/ and the harness files
cister new add-login                  # creates cister/changes/add-login/
cister next                           # the stage, what is missing, and the instructions
# ...write brief.md as `next` says, show it to the human, and once they agree:
cister approve                        # once the human agrees with brief.md
# ...spec.md, tasks.md, the code, repeating `cister next` at each step
cister verify -- cargo test           # runs the command and records the result
cister list                           # open changes with their stage
cister archive                        # moves the change to archive/, spec to specs/
```

Writing by hand? `cister brief` and `cister spec` ask the questions and write the files in the format `validate` checks.

To save the test command, add `cister/config.toml` with `test_command = ["cargo", "test"]`; then plain `cister verify` runs it.

## The six stages

| # | Stage | Artifact | Ends when |
|---|-------|----------|-----------|
| 1 | explore | `brief.md` | the file is valid **and approved** |
| 2 | specify | `spec.md` | the file is valid **and approved** |
| 3 | plan | `tasks.md` | at least one checkbox task exists |
| 4 | implement | code and tests | every task is checked |
| 5 | verify | `verify.md` | `cister verify` recorded output with exit code 0 |
| 6 | archive | spec in `specs/` | `cister archive` moved the change |

## Commands

| Command | What it does | Exit code |
|---------|--------------|-----------|
| `cister init --harness claude,hermes` | creates `cister/` and writes each harness's files; idempotent, so it also serves as the update | 0 |
| `cister new [name]` | creates `changes/<name>/`; in a terminal, asks for the name when omitted | 0 |
| `cister brief [name]` | writes `brief.md` by asking What, Why and Approach (terminal only) | 0, or 1 without a terminal |
| `cister spec [name]` | writes `spec.md` by asking requirements and scenarios; append, start over or cancel if it exists (terminal only) | 0, or 1 without a terminal |
| `cister next [name]` | shows the stage, what is missing, what blocks it and the stage's instructions | 0 |
| `cister approve [name]` | approves the current stage's artifact (`brief.md` and `spec.md` only); in a terminal with several open changes, lists those waiting, shows the file and asks to confirm | 0, or 1 if refused |
| `cister verify [name] [-- <command>]` | runs the test command and records its output and exit code in `verify.md`; with no command, runs `test_command` from `cister/config.toml` | the command's |
| `cister archive [name]` | moves the change to `archive/` and copies `spec.md` to `specs/<name>.md` | 0, or 1 if the stage is not 6 |
| `cister validate` | checks open and archived changes | 0 clean, 1 with problems |
| `cister list` | open changes with their stage, then archived changes | 0 |
| `cister guard` | entry point for the harness hook (hidden from `--help`) | 0 allows, 2 blocks |

`[name]` is optional when exactly one change is open.

## Where the gates are real

A CLI cannot stop an agent that never calls it. This is where each gate actually holds:

| Point | Holds where | What it guarantees |
|-------|-------------|--------------------|
| Stage derivation | always | `next`, `approve` and `archive` never skip a stage |
| `cister validate` in CI | any harness | nothing was archived without passing the gates, and no later-stage artifact exists before the earlier stage ended. **It does not detect code written before the spec was approved** |
| `cister guard` hook | Claude Code | blocks file edits outside `cister/` while a change is open and none is in `implement`, `verify` or `archive` |
| Skill text | Hermes (first version) | instruction only; the agent can ignore it |

## Stated limits

- An agent with shell access can edit `state.toml` by hand, write a file through the shell to get around the hook, or write a fake `verify.md`. None of this is prevented, and CI cannot tell a human from an agent.
- A verification that passed does not drop when the code changes afterwards. Running `cister verify` again before archiving is the responsibility of whoever archives.
- The agent runs `cister approve` itself once the human agrees in the conversation. Nothing technical stops it from approving without asking; only the skill and stage texts ask it to wait for the human.

## Harnesses

- **Claude Code**: `init` writes `.claude/skills/cister/SKILL.md` and merges a `PreToolUse` hook (`Edit|Write` runs `cister guard`) into `.claude/settings.json` without removing what is already there. The guard is enforced.
- **Hermes**: `init` writes `.hermes/skills/cister/SKILL.md`. The gates are advisory, and the repository must be trusted with `hermes skills trust` for the skill to load.

If `cister` is not on your PATH, the hook fails with a non-blocking error and edits go through unguarded (only exit code 2 blocks).

## Credits

Inspired by [OpenSpec](https://github.com/Fission-AI/OpenSpec) and [superpowers](https://github.com/obra/superpowers), both MIT. The instruction texts are written from scratch.

## Licence

MIT. See [LICENSE](LICENSE).
