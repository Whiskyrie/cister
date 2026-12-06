Stage 1, explore. Understand the change with the human before touching any code.

1. Talk with the human. Find out what they want and, above all, why. Ask until both are clear.
2. Write `cister/changes/<name>/brief.md` (<name> is the change on the `Change:` line above), using this skeleton:

```
## What
One or two sentences: the change, as the human would describe it.

## Why
The problem or need behind it.

## Approach
How you intend to do it, in plain words. Name the main trade-off.
```

3. Show the brief to the human and ask them to approve it.

You leave this stage when the human has run `cister approve`.

- Never run `cister approve` yourself. Approval belongs to the human.
- Do not write code or `spec.md` yet.
- If the human changes their mind, edit `brief.md` and ask again.
