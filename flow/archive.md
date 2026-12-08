Stage 6, archive. The change is verified. Review it, then close it.

1. Write `cister/changes/<name>/aar.md`, an After Action Review, using this skeleton:

```
## Expected
What the brief and spec said would happen.

## Actual
What happened: what went as planned and what did not.

## Why
The cause of each gap. Facts about the work, not blame.

## Next
What the next change should do differently. Short and concrete.
```

2. Show it to the human. Then run `cister archive`.

The spec goes to `cister/specs/<name>.md`, the `## Next` section is added to `cister/lessons.md`, and the change folder moves to `cister/changes/archive/`.

- Do not edit the other artifacts. If you change code, run `cister verify` again first.
