Stage 5, verify. Prove the whole change works.

Run the project's full test command through cister, so the result is recorded:

```
cister verify -- <your test command>
```

For example, `cister verify -- cargo test`.

- If the command fails, read the failure, fix the cause, and run it again. Repeat until it passes.
- `cister verify` writes `verify.md` itself. Never write or edit `verify.md` by hand.
- If you change any code after a passing run, run it again: the record must match the final code.

You leave this stage when `cister verify` has recorded a passing run.
