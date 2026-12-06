Stage 2, specify. Turn the approved brief into a spec of observable behaviour.

Write `cister/changes/<name>/spec.md`, using this skeleton:

```
## Requirement: <short name>
One sentence stating what the system must do.

### Scenario: <short name>
- Given <starting situation>
- When <action>
- Then <what an observer sees>
```

- Write one or more requirements. Each needs at least one scenario.
- A scenario describes behaviour someone can observe from outside: output, exit code, file content. Do not describe internals.
- Cover the failure cases the human cares about, not only the happy path.

Then show the spec to the human. Once they agree in the conversation, run `cister approve`.

You leave this stage when `cister approve` has recorded the approval.

- Approve only after the human agrees.
- Do not edit `brief.md`: that drops its approval.
- Do not write code yet.
