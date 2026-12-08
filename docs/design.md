# Design: `cister`, a Rust CLI for spec-driven development with coding agents

Date: 2026-12-06 · Status: approved

## Intent

One binary that carries the same way of working into any repository and any
coding agent. The flow joins two things that live in separate tools today:

- from OpenSpec: every change is a folder of artifacts (what changes, why, the
  tasks), and when it is done its spec stays with the project. In the first
  version `specs/` holds one file per archived change; merging them into a
  single description of the system needs spec merging, which is out of scope;
- from superpowers: the discipline of exploring before specifying, planning
  test-first, and only calling work done with evidence.

I am building it as a portfolio project: it shows how I automate the
development workflow around coding agents, in a tool other people can run.

## Goals

1. A six-stage flow with gates between the stages, whose state lives on disk.
2. The agent asks the CLI what to do (`cister next`). The instructions live in
   the binary, not scattered across per-harness prompts.
3. Supporting a new harness takes only a small adapter: where the skill is
   written, and what the harness can enforce.
4. First version: the whole flow working end to end in Claude Code and Hermes.

## Out of scope for the first version

- Flows that a project can edit (the flow is embedded data, but not configurable).
- Other harnesses (Codex, OpenCode, Cursor and so on).
- Merging specs by delta (ADDED/MODIFIED), as OpenSpec does.
- Any call to a model API. The CLI is deterministic.
- A git hook, `--json` output, publishing to crates.io.

## What would count as failure even if it works

- Becoming a prompt library that rewrites the superpowers skills.
- Presenting the gates as security. They are a rail against skipping a stage
  in a hurry, not a barrier against an agent that wants to get around them.
- Half a framework instead of a small, finished tool.

## Approaches considered

1. **Generator only:** converts a neutral flow into each harness's format.
   Small, but the discipline lives only in text.
2. **Generator plus state (chosen):** the CLI also keeps every change on disk,
   answers what the next stage is, and validates the gates. The generated
   skills stay minimal.
3. **A custom OpenSpec schema, no Rust:** cheapest, but it is configuration
   for someone else's tool rather than a tool of its own.

## The flow

| # | Stage | Artifact | Ends when |
|---|-------|----------|-----------|
| 1 | explore | `brief.md` | the file is valid **and approved** |
| 2 | specify | `spec.md` | the file is valid **and approved** |
| 3 | plan | `tasks.md` | at least one checkbox task exists |
| 4 | implement | code and tests | every task is checked |
| 5 | verify | `verify.md` | `cister verify` recorded output with exit code 0, and the code has not changed since (git only) |
| 6 | archive | `aar.md` | the After Action Review is valid and `cister archive` moved the change |

**The current stage is derived from the files, not stored.** `state.toml`
keeps only what cannot be derived: approvals and the verification record. Less
state means less state that can lie.

Minimum validity of each artifact:

- `brief.md`: sections `What`, `Why` and `Approach` present and not empty.
- `spec.md`: at least one `## Requirement:` with at least one `### Scenario:`.
- `tasks.md`: `- [ ]` / `- [x]` lines.
- `aar.md`: sections `Expected`, `Actual`, `Why` and `Next` present and not
  empty. No approval. On archive, `Next` is appended to `cister/lessons.md`,
  and the explore text tells the agent to read that file first.

"Test first" in every task is required by the instruction text of the `plan`
stage. The CLI cannot validate that and does not pretend to.

## On disk

```
cister/
  lessons.md                the `## Next` of every archived AAR
  specs/
    add-login.md            spec left by the archived change
  changes/
    add-login/
      state.toml            approvals and the verification record
      brief.md
      spec.md
      tasks.md
      verify.md
      aar.md
    archive/
      2026-12-06-add-login/
```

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
| `cister archive [name]` | moves the change to `archive/`, copies `spec.md` to `specs/<name>.md` and appends the AAR's `## Next` to `lessons.md` | 0, or 1 if the stage is not 6 or `aar.md` is not valid |
| `cister validate` | checks open and archived changes (see "What `cister validate` fails") | 0 clean, 1 with problems |
| `cister list` | open changes with their stage, then archived changes | 0 |
| `cister guard` | entry point for the harness hook (hidden from `--help`) | 0 allows, 2 blocks |

`[name]` is optional when exactly one change is open. With more than one, the
command lists the open changes and asks for the name.

What the agent sees:

```
$ cister next
Change: add-login · stage 1 of 6: explore
Waiting: brief.md is valid but not approved (show it to the human; run `cister approve` once they agree)
```

A valid artifact that is not approved yet keeps the change in its own stage.
There is no separate "awaiting approval" state: it is stage 1 or 2 with the
file ready, and that file is what `cister approve` approves.

## The gates: where they are real and where they are only advice

A CLI cannot stop an agent that never calls it. This is where each gate
actually holds:

| Point | Holds where | What it guarantees |
|-------|-------------|--------------------|
| Stage derivation | always | `next`, `approve` and `archive` never skip a stage |
| `cister validate` in CI | any harness | nothing was archived without passing the gates, and no later-stage artifact exists before the earlier stage ended. **It does not detect code written before the spec was approved** |
| `cister guard` hook | Claude Code; Hermes once the user adds it to `~/.hermes/config.yaml` | blocks file edits outside `cister/` while a change is open and none is in `implement`, `verify` or `archive` |
| Skill text | Hermes without the hook | instruction only; the agent can ignore it |

### What `cister validate` fails

In open changes:

- an artifact that exists but is invalid (see "Minimum validity");
- a later-stage artifact present before the earlier stage ended, for example
  `spec.md` while `brief.md` has no valid approval, or `aar.md` before a
  passing verification.

In archived changes:

- an approval hash that does not match `brief.md` or `spec.md`;
- an unchecked task in `tasks.md`;
- a missing verification, or one with a non-zero exit code.

Not a failure: an open change sitting at any stage, approved or not. CI does
not go red during normal work.

### The `guard` rule in full

- **Project root:** the nearest ancestor that contains `cister/changes/`. Commands
  start from the current directory; `guard` starts from the **target file**,
  because the agent's current directory may not be the project root.
- It reads the hook's JSON from standard input and takes the target file path
  from `tool_input.file_path` (Claude Code) or `tool_input.path` (Hermes).
- It **allows** the edit if the target is outside the project root (agent
  memory, temporary files), if it is inside `cister/`, or if no change is
  open. The flow does not force anyone to use it to fix a typo.
- It **blocks** (exit code 2, reason on stderr) if the target is in the
  project, outside `cister/`, a change is open and none is in `implement`,
  `verify` or `archive`. Archive is allowed so a typo found after a passing
  verify can be fixed; run `cister verify` again before archiving.
- With no `cister/changes/` in any ancestor, it allows.

### Who records the approval

- `cister approve` writes the hash of the approved content to `state.toml`. If
  the file changes afterwards, the approval drops and the stage goes back.
- The agent runs `cister approve` after the human agrees in the
  conversation, the way OpenSpec moves on once the human says so. The skill
  and the explore and specify texts tell it to show the file and wait for
  that agreement. An earlier version required a terminal so only a human
  could approve; it was dropped because switching to a terminal twice per
  change was friction the user did not want.

**Stated limits** (the project README must state them in these words):

- An agent with shell access can edit `state.toml` by hand, write a file
  through the shell to get around the hook, or write a fake `verify.md`. None
  of this is prevented, and CI cannot tell a human from an agent.
- Outside a git repository, a verification that passed does not drop when the
  code changes afterwards. Running `cister verify` again before archiving is
  the responsibility of whoever archives.
- Files written through the shell, and Hermes V4A patches, are not checked by
  the guard.
- The agent runs `cister approve` itself once the human agrees in the
  conversation. Nothing technical stops it from approving without asking;
  only the skill and stage texts ask it to wait for the human.

## Project config

`cister/config.toml` is optional; `init` does not create it. Its one key is
`test_command`, an array of strings such as `test_command = ["cargo", "test"]`.
`cister verify` with no command runs it; an explicit `-- <command>` wins. With
no command and no `test_command`, `verify` exits 1 and writes nothing.

## Interactive prompts

`cister brief`, `cister spec`, the name prompt in `cister new` and the picker
in `cister approve` use the `inquire` crate (the sixth dependency) and run
only in a terminal. Without one, the wizards exit 1 and write nothing, and
`new` and `approve` keep their non-interactive behaviour, so agents are not
affected. The prompts only collect answers; the text written to disk comes
from library functions in `wizard.rs`, which the tests call directly.

## Harness adapters

Each adapter declares three things: where the skill is written, which extra
files the harness needs, and whether it can enforce `guard`.

| Harness | Skill | Extra | Enforces `guard` |
|---------|-------|-------|------------------|
| Claude Code | `.claude/skills/cister/SKILL.md` | a `PreToolUse` entry (file edit → `cister guard`) merged into `.claude/settings.json` without removing what is already there | yes |
| Hermes | `.hermes/skills/cister/SKILL.md` | none; `init` says the repository must be trusted and points to the hook block in the README | yes, once the user adds `cister guard` as a `pre_tool_call` shell hook (matcher `write_file|patch`) to `~/.hermes/config.yaml`; `init` does not write files outside the repository |

The Claude Code hook contract, checked against
`https://code.claude.com/docs/en/hooks`:

- Registration: `hooks.PreToolUse[]` with `matcher: "Edit|Write"` (an exact
  list of names, not a regex) and one hook of `type: "command"` with
  `command: "cister guard"`.
- Standard input: JSON with `tool_name`, `tool_input` and `cwd`. For `Edit`
  and `Write` the path is in `tool_input.file_path`, always absolute.
- Blocking: exit code 2, with stderr returned to the agent as the reason.
- Not confirmed in the documentation: whether `NotebookEdit` belongs in the
  `matcher`. It is left out of the first version, and that is a known gap.

The generated skill is the same for both and only a few lines long: before any
change, run `cister next` and follow what it says; run `cister approve` only after the human agrees.
All per-stage instruction text comes from the binary.

## What this adds to OpenSpec

OpenSpec already has `status`, `instructions`, `validate` and customisable
schemas. From my reading of its documentation, `cister` adds:

1. the human's agreement as recorded state, bound to the content that was approved;
2. an enforcement point in the harness (the hook), on top of validation;
3. a verification stage whose evidence is produced by the CLI itself when it
   runs the tests, rather than typed by the agent;
4. a single binary, with no Node.

These four points must be checked against the current OpenSpec release before
they go into the README. Until then they rest on the documentation alone.

## Decisions

- **Language:** commands, stage names, templates and output are in English,
  so the repository reads well for people and agents outside Brazil.
- **The stage is derived from the files** rather than stored.
- **`cister verify` runs the command** rather than accepting a hand-written
  `verify.md`.
- **No spec merging:** `archive` copies the whole `spec.md` to
  `specs/<name>.md`. Changing an existing spec comes later.
- **The agent approves after the human agrees** (changed from "approve requires a terminal" in change agent-approve).
- **The verification is bound to the code in git** (changed in change aar).
  `verify` records a hash of (path, blob id) for every tracked or untracked,
  not ignored, file outside `cister/`, taken from `git ls-files` and
  `git hash-object`, so a commit of the same content keeps it. Outside git
  nothing is recorded.
- **After Action Review at stage 6** (change aar), inside the archive stage so
  the flow keeps six stages. Archived changes from before it need no `aar.md`.
- **Name and logo:** `cister`, free on crates.io when checked on 2026-12-06.
  The logo is a seal with the number 1098 in Cistercian numerals, the year
  Cîteaux Abbey was founded. The files and the usage guide are in
  `assets/logo/`.
- **Hermes hook documented, not installed** (change aar): Hermes shell hooks
  live only in `~/.hermes/config.yaml`, so the README shows the block to add.
- **MIT licence.** The instruction texts are written from scratch. OpenSpec
  and superpowers (both MIT) are credited in the README as inspiration.

## Left to the implementation

These were decided while building; the code is now the reference for them.

- Module layout, the error type, and the exact format of `state.toml` and
  `verify.md`.
- The format of the embedded data that describes the stages. It must allow
  becoming an editable file later without rewriting the engine.
- Dependencies. Expected: `clap`, `serde` with `toml`, `serde_json`, a
  hash crate, and `inquire` for the terminal prompts. Nothing else without a
  reason.
- The instruction text of each stage.

## How to know it works

- Unit tests for stage derivation, one case per row of the flow table.
- An integration test, through the library, that drives a whole change in a
  temporary directory from `init` to `archive`, including: an approval that
  drops when the file changes, `guard` blocking and allowing, and every
  failure listed in "What `cister validate` fails".
- Tests of the binary, including one confirming that `cister approve` works
  without a terminal.
- The `cister` repository uses `cister` itself and runs `cister validate` in CI.
