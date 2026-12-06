Stage 3, plan. Break the approved spec into small tasks.

Write `cister/changes/<name>/tasks.md` (<name> is the change on the `Change:` line above) as a checkbox list. Each task line starts with `- [ ]` at the start of the line:

```
- [ ] Reject an empty name. Test: `empty_name_is_rejected`, written before the code.
- [ ] Print the name on success. Test: `prints_the_name`, written before the code.
```

- Every task names the test that proves it. That test is written before the code.
- Keep tasks small: one behaviour each, finished in a short sitting.
- Order tasks so each builds on the ones before it.
- Together the tasks must cover every scenario in `spec.md`.

You leave this stage when `tasks.md` has at least one checkbox task.

- Do not write code yet.
- Do not edit `brief.md` or `spec.md`: that drops their approval.
