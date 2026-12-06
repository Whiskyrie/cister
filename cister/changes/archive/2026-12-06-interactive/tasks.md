# Tasks: interactive

- [x] Spec text from answers, in a new `src/wizard.rs`. Tests: `render_spec_one_requirement_matches_spec`, `render_spec_keeps_order_with_blank_lines`, `rendered_spec_passes_check_spec`, `append_spec_keeps_old_content_after_one_blank_line`, written before the code.
- [x] Brief text from answers. Tests: `render_brief_matches_spec`, `rendered_brief_passes_check_brief`, written before the code.
- [x] Changes waiting for approval. Tests: `awaiting_lists_only_changes_waiting_with_their_file`, `awaiting_is_empty_when_nothing_waits`, written before the code.
- [x] Without a terminal: `cister spec` and `cister brief` exit 1 and write nothing; `cister new` with no name exits 1 with the required-name error. CLI tests: `spec_wizard_needs_a_terminal`, `brief_wizard_needs_a_terminal`, `new_without_name_and_terminal_exits_1`, written before the code; `next_with_several_open_changes_lists_them_and_exits_0` and the approve tests keep covering the non-interactive paths.
- [x] Interactive prompts with `inquire` in a binary-only `src/prompt.rs`: spec and brief wizards (append / start over / cancel, overwrite / cancel, approval warning, empty answers re-asked), approve selector and confirmation, name prompt in `new`. Test: the prompt logic only collects answers and calls the tested library functions; checked by hand in a terminal (recorded in verify.md notes), since prompts cannot run in `cargo test`.
- [x] Update `README.md` and `docs/design.md`: the four interactive commands, terminal-only, `inquire` as the sixth dependency.
