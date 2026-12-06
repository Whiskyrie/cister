# Tasks: agent-approve

- [x] `approve` works without a terminal. Test: replace `approve_refuses_without_a_terminal` in `tests/cli.rs` with `approve_works_without_a_terminal` (stdin null, valid brief → exit 0, `approved brief.md`, next shows stage 2), written before the code.
- [x] New waiting line in `next`. Test: update `render_awaiting_approval` and `render_one_test_per_detail_variant` in `src/next.rs`, before the code.
- [x] Stage texts and skill say approve after agreement. Test: `approval_texts_say_approve_after_agreement` in `src/flow.rs` (explore, specify and skill mention `cister approve` and "agree", none says "never run `cister approve`"); update `skill_text_forbids_running_approve` in `src/harness.rs` to the new rule, before the text change.
- [x] `list` prints `open: none`. Test: `prints_open_none_when_only_archived` in `src/list.rs`, written before the code.
- [x] Update `docs/design.md`, `README.md`, `SECURITY.md` and `CONTRIBUTING.md`; re-run `cister init --harness claude,hermes` so the repo's own skill files match.
