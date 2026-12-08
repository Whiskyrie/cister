# AAR: aar

## Expected

The brief and spec: an `aar.md` gate at stage 6 that feeds `cister/lessons.md`,
a verification that goes stale when code outside `cister/` changes (git only,
commit-proof), `cister guard` reading the Hermes payload, and README blocks for
Hermes and CI.

## Actual

All of it shipped as specified, in one change. The stale check uses
`git ls-files` (index blob ids, then `hash-object` for modified, untracked and
deleted paths), so it survives commits and costs only when files changed. The
AAR gate blocked this very change at stage 6 until this file was written.
Shell writes and a Hermes config written by `init` stayed out, as planned.

A review after the first passing verify found three things the tests missed:
`hash-object --stdin-paths` could deadlock with thousands of paths (stdin is
now written from a thread, with a 5000-file test); `validate` let an `aar.md`
written at stage 5 through (now it needs a passing verify); and Hermes V4A
`patch` calls carry no `path`, so the README now says they are not checked.
`docs/design.md` was synced too. Editing the code made the recorded verify go
`Stale` live, as specified, and it was run again.

## Why

The first idea, hashing `git diff HEAD`, would have broken on every commit and
missed untracked files; checking it against the stated scenarios (commit after
verify, writes inside `cister/`) before writing the spec caught that. The
first draft also started editing `src/` before opening a change, skipping this
repository's own flow; the review caught it before any code was written.
A misplaced README edit (CI section split the Harnesses text) was fixed by
reading the result.

## Next

- Open the cister change before the first edit to `src/`, even when the user
  asks for code directly; the brief is the cheap place to settle scope.
- Check a design against the spec's edge scenarios (commit, untracked files,
  no git, old state) before writing the spec, not after.
- After scripted edits to prose files, read the edited region back.
- When piping many items to a child process, write and read concurrently, and
  test with a few thousand items.
- Confirm a third-party tool's argument schema before the README promises
  coverage for it.
