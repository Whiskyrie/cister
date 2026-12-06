# Spec: interactive

## Requirement: Spec wizard writes a valid spec
`cister spec [name]`, in a terminal, asks for requirements and scenarios and writes `spec.md` in the format `validate` accepts.

### Scenario: One requirement, one scenario
- Given a change at stage 2 with no `spec.md`
- When the human answers: requirement `Login`, sentence `The app has a login form.`, scenario `Valid login`, Given `a registered user`, When `they submit valid credentials`, Then `they see the dashboard`, then "no" to another scenario and "no" to another requirement
- Then `spec.md` contains exactly:
  ```
  ## Requirement: Login
  The app has a login form.

  ### Scenario: Valid login
  - Given a registered user
  - When they submit valid credentials
  - Then they see the dashboard
  ```
- And `cister next` shows `spec.md` as valid, waiting for approval

### Scenario: Several requirements and scenarios
- Given the human answers "yes" to another scenario and to another requirement
- When the wizard ends
- Then every requirement and scenario is written in the order given, separated by one blank line

### Scenario: Empty answers are asked again
- Given any question in the wizard
- When the human submits an empty answer
- Then the same question is asked again with a message that an answer is required

## Requirement: Existing spec
When `spec.md` already exists, the spec wizard asks whether to append, start over or cancel.

### Scenario: Append
- Given an existing `spec.md` and the human picks "append"
- When the wizard ends
- Then the old content is kept and the new requirements follow it after one blank line

### Scenario: Start over
- Given an existing `spec.md` and the human picks "start over"
- When the wizard ends
- Then `spec.md` holds only the new requirements

### Scenario: Cancel
- Given an existing `spec.md` and the human picks "cancel"
- Then `spec.md` is unchanged and the command exits 0

### Scenario: Approval warning
- Given `spec.md` is approved
- When the wizard asks append, start over or cancel
- Then it warns that changing the spec drops its approval

## Requirement: Brief wizard
`cister brief [name]`, in a terminal, asks for What, Why and Approach and writes a valid `brief.md`. If `brief.md` exists it asks overwrite or cancel, with the same approval warning when it is approved.

### Scenario: New brief
- Given a change at stage 1 with no `brief.md`
- When the human answers What `x`, Why `y`, Approach `z`
- Then `brief.md` contains exactly `## What\nx\n\n## Why\ny\n\n## Approach\nz\n` and `cister next` shows it waiting for approval

### Scenario: Cancel keeps the brief
- Given an existing `brief.md` and the human picks "cancel"
- Then `brief.md` is unchanged and the command exits 0

## Requirement: Wizards need a terminal
Without a terminal, `cister spec` and `cister brief` write nothing.

### Scenario: Run by an agent
- Given standard input is not a terminal
- When `cister spec` or `cister brief` runs
- Then it exits 1 with `error: <command> is interactive and needs a terminal; write the file directly` and no file is created or changed

## Requirement: Approve selector
In a terminal, `cister approve` with no name and more than one change waiting for approval shows a list of those changes.

### Scenario: Pick and confirm
- Given changes `a` and `b` both wait for approval, in a terminal
- When the human runs `cister approve`, picks `b` and confirms
- Then the file of `b` is printed, `b` is approved, and `a` is not

### Scenario: Decline
- Given the human picks a change and answers "no" to the confirmation
- Then nothing is approved and the command exits 0

### Scenario: Only one waiting
- Given exactly one open change waits for approval, among several open changes, in a terminal
- When the human runs `cister approve`
- Then that file is printed and the confirmation is asked, with no list

### Scenario: Without a terminal
- Given standard input is not a terminal
- When `cister approve` runs with no name and several open changes
- Then it behaves as before this change: exit 1 listing the open changes

## Requirement: Name prompt in new
`cister new` with no name, in a terminal, asks for the name.

### Scenario: Invalid then valid name
- Given a terminal
- When the human runs `cister new`, types `Add Login`, then `add-login`
- Then the first answer is rejected with the naming rule, and `cister/changes/add-login/` is created

### Scenario: Without a terminal
- Given standard input is not a terminal
- When `cister new` runs with no name
- Then it exits 1 with `error: a change name is required (cister new <name>)`
