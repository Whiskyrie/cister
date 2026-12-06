# Tasks: agent-ux

- [x] Guard allows edits at the archive stage. Test: `allows_source_edit_while_change_is_at_archive` in `src/guard.rs`, written before the code; `blocks_source_edit_while_change_is_at_explore` keeps covering the earlier stages.
- [x] `next` substitutes the change name for `<name>`. Test: `render_substitutes_the_change_name` in `src/next.rs`, written before the code.
- [x] `next` mentions the saved test command at stage 5. Test: update `render_one_test_per_detail_variant` to the new NeedsVerify line, before the code.
- [x] Read `test_command` from `cister/config.toml`. Tests in a new `src/config.rs`: `missing_config_has_no_test_command`, `reads_test_command_array`, `invalid_toml_errors_naming_config`, `empty_or_non_string_test_command_errors`, written before the code.
- [x] `cister verify` with no command uses the config. CLI tests in `tests/cli.rs`: `verify_without_command_uses_config`, `verify_explicit_command_wins_over_config`, `verify_without_command_or_config_exits_1_and_writes_nothing`, `verify_with_invalid_config_exits_1_naming_config`, written before the code.
- [x] `cister list`. Tests in a new `src/list.rs`: `lists_open_with_stage_then_archived`, `says_no_changes_yet_when_empty`, `corrupt_state_shows_error_and_keeps_listing`, plus CLI test `list_exits_0`, written before the code.
- [x] Hide `guard` from help. CLI test `help_lists_commands_without_guard`, written before the code; `guard_blocks_with_exit_2_and_reason_on_stderr` keeps covering the hook.
- [x] Update `docs/design.md` and `README.md`: guard allows stage 6, `cister/config.toml` with `test_command`, `cister list`, guard hidden from help.
