Stage 2, specify. Turn the approved brief into a spec of observable behaviour.

Write `cister/changes/<name>/spec.md` (<name> is the change on the `Change:` line above), using this skeleton:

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

Then ask the human to read the spec and approve it.

You leave this stage when the human has run `cister approve`.

- Never run `cister approve` yourself.
- Do not edit `brief.md`: that drops its approval.
- Do not write code yet.
