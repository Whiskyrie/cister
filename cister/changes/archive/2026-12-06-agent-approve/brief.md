# Brief: agent-approve

## What

The agent may run `cister approve` itself, after the human agrees in the
conversation. `approve` no longer requires a terminal. Also: `cister list`
prints `open: none` instead of an empty `open:` section.

## Why

Asking the human to switch to a terminal twice per change is friction the
user does not want; OpenSpec lets the agent move on once the human agrees.
The human still decides, in the chat, and the approval stays bound to the
content, so editing the file afterwards still drops it.

## Approach

Remove the terminal check from `approve` and its test, and replace that test
with one proving `approve` works without a terminal. Rewrite the stage texts
and the skill from "never run `cister approve`" to "show the file to the
human and run `cister approve` once they agree". Update the design, README,
SECURITY and CONTRIBUTING, including the gates table: approval becomes a
recorded agreement, not a human-only action.

Trade-off: an agent can now approve without asking. Nothing technical
prevents it; the skill and stage texts are the only guard. That replaces the
old "approve needs a terminal" limit in the stated limits.
