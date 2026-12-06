# Spec: agent-approve

## Requirement: Approve without a terminal
`cister approve` works whether or not standard input is a terminal, so an agent's shell tool can run it.

### Scenario: Agent approves a valid brief
- Given a change at stage 1 whose `brief.md` is valid and not approved
- When `cister approve` runs with standard input that is not a terminal
- Then it prints `approved brief.md`, exits 0, and `cister next` shows stage 2

### Scenario: Approval still bound to content
- Given a change whose `brief.md` was approved by `cister approve`
- When `brief.md` is edited afterwards
- Then `cister next` shows stage 1 again, waiting for approval

### Scenario: Nothing to approve still refused
- Given a change at stage 3 or later
- When `cister approve` runs
- Then it exits 1 with `nothing to approve at stage <id>`, as before

## Requirement: Texts tell the agent to approve after agreement
The skill and the explore and specify instructions tell the agent to show the file to the human and run `cister approve` once the human agrees in the conversation.

### Scenario: Stage instructions
- Given a change at stage 1 or 2
- When the agent runs `cister next`
- Then the instructions say to show the file to the human and run `cister approve` once they agree, and do not say "never run `cister approve`"

### Scenario: Waiting line
- Given a valid artifact that is not approved
- When the agent runs `cister next`
- Then the detail line reads ``Waiting: <file> is valid but not approved (show it to the human; run `cister approve` once they agree)``

### Scenario: Skill text
- Given `cister init --harness claude` has run
- When the agent reads `.claude/skills/cister/SKILL.md`
- Then it says to run `cister approve` only after the human agrees, and does not say "never"

## Requirement: List shows when nothing is open
`cister list` prints `open: none` when no change is open but archived changes exist.

### Scenario: Only archived changes
- Given no open changes and an archived change `2026-12-06-agent-ux`
- When the human runs `cister list`
- Then stdout is exactly:
  ```
  open: none
  archived:
    2026-12-06-agent-ux
  ```

## Requirement: Documentation matches
The design, README, SECURITY and CONTRIBUTING describe approval by the agent after the human agrees, and state its limit.

### Scenario: Stated limit
- Given a reader opens README.md or SECURITY.md
- When they read the stated limits
- Then one limit says an agent can run `cister approve` without asking, and only the skill text asks it not to
- And no text says `approve` needs a terminal
