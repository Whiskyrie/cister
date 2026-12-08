Stage 1, explore. Understand the change with the human before touching any code.

1. If `cister/lessons.md` exists, read it first. Then talk with the human. Find out what they want and, above all, why. Ask until both are clear.
2. Write `cister/changes/<name>/brief.md`, using this skeleton:

```
## What
One or two sentences: the change, as the human would describe it.

## Why
The problem or need behind it.

## Approach
How you intend to do it, in plain words. Name the main trade-off.
```

3. Show the brief to the human and ask if they agree with it.
4. Once they agree in the conversation, run `cister approve`.

You leave this stage when `cister approve` has recorded the approval.

- Approve only after the human agrees. The decision is theirs.
- Do not write code or `spec.md` yet.
- If the human asks for changes, edit `brief.md` and ask again.
