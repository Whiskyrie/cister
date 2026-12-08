# Verification

Command: `sh -c cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
Exit code: 0

```text

running 133 tests
test approve::tests::approve_invalid_brief_errors_and_writes_nothing ... ok
test archive::tests::archive_before_ready_errors ... ok
test approve::tests::approve_valid_brief_moves_to_specify ... ok
test artifact::tests::brief_reports_each_missing_or_empty_section ... ok
test archive::tests::ymd_known_dates ... ok
test artifact::tests::brief_section_continues_through_deeper_headings_and_hash_lines ... ok
test artifact::tests::brief_section_ends_at_a_level_one_heading ... ok
test artifact::tests::crlf_line_endings_are_accepted ... ok
test artifact::tests::aar_needs_four_filled_sections ... ok
test artifact::tests::spec_requirement_ends_at_a_level_one_heading ... ok
test artifact::tests::brief_valid_with_three_filled_sections ... ok
test artifact::tests::tasks_ignores_checkboxes_inside_code_fence ... ok
test artifact::tests::spec_requires_scenario_under_requirement ... ok
test archive::tests::archive_refuses_existing_destination ... ok
test change::tests::init_is_idempotent ... ok
test artifact::tests::tasks_counts_done_and_total ... ok
test artifact::tests::section_returns_the_body_up_to_the_next_heading ... ok
test change::tests::new_change_rejects_duplicate ... ok
test archive::tests::archive_without_valid_aar_errors_and_moves_nothing ... ok
test change::tests::new_change_rejects_bad_names ... ok
test archive::tests::archive_moves_change_and_copies_spec ... ok
test approve::tests::approve_at_plan_stage_errors ... ok
test change::tests::new_change_creates_dir ... ok
test change::tests::resolve_none_with_one_open_returns_it ... ok
test change::tests::resolve_none_with_zero_open_errors ... ok
test change::tests::resolve_explicit_must_be_open ... ok
test config::tests::missing_config_has_no_test_command ... ok
test config::tests::invalid_toml_errors_naming_config ... ok
test archive::tests::lessons_accumulate ... ok
test config::tests::empty_or_non_string_test_command_errors ... ok
test change::tests::resolve_none_with_two_open_errors_listing_both ... ok
test flow::tests::approval_texts_say_approve_after_agreement ... ok
test config::tests::reads_test_command_array ... ok
test flow::tests::every_stage_has_nonempty_instructions ... ok
test flow::tests::skeletons_in_instructions_have_the_required_headings ... ok
test flow::tests::stages_are_in_order_and_only_brief_and_spec_need_approval ... ok
test guard::tests::allows_malformed_json ... ok
test guard::tests::allows_file_outside_any_project ... ok
test guard::tests::allows_input_without_file_path ... ok
test guard::tests::allows_file_inside_cister_dir ... ok
test guard::tests::allows_relative_path_without_cwd ... ok
test guard::tests::allows_when_state_is_corrupt ... ok
test guard::tests::blocks_file_under_a_source_folder_named_cister ... ok
test guard::tests::allows_new_file_in_missing_subdir ... ok
test guard::tests::blocks_relative_path_joined_to_cwd ... ok
test guard::tests::allows_source_edit_while_change_is_at_implement ... ok
test guard::tests::allows_when_any_open_change_is_at_implement ... ok
test guard::tests::blocks_source_edit_while_change_is_at_explore ... ok
test guard::tests::blocks_new_file_in_missing_subdir_at_explore ... ok
test guard::tests::allows_when_no_open_change ... ok
test harness::tests::claude_install_twice_keeps_one_hook_entry ... ok
test harness::tests::claude_install_keeps_key_order ... ok
test harness::tests::claude_install_preserves_existing_settings ... ok
test harness::tests::claude_install_with_invalid_settings_errors_and_leaves_file_untouched ... ok
test guard::tests::allows_source_edit_while_change_is_at_verify ... ok
test guard::tests::allows_source_edit_while_change_is_at_archive ... ok
test harness::tests::harness_parses_and_reports_paths ... ok
test guard::tests::blocks_hermes_write_file_payload ... ok
test harness::tests::skill_text_approves_only_after_agreement ... ok
test harness::tests::hermes_install_does_not_touch_claude_settings ... ok
test harness::tests::claude_install_writes_skill_and_hook ... ok
test harness::tests::hermes_install_writes_skill_and_returns_trust_note ... ok
test next::tests::render_awaiting_approval ... ok
test list::tests::says_no_changes_yet_when_empty ... ok
test next::tests::render_ends_with_instructions_and_one_newline ... ok
test list::tests::prints_open_none_when_only_archived ... ok
test list::tests::corrupt_state_shows_error_and_keeps_listing ... ok
test next::tests::render_one_test_per_detail_variant ... ok
test list::tests::lists_open_with_stage_then_archived ... ok
test next::tests::render_substitutes_the_change_name ... ok
test root::tests::finds_nearest_ancestor_with_cister_dir ... ok
test root::tests::none_when_no_ancestor_has_cister_dir ... ok
test root::tests::source_module_named_cister_is_not_a_project_root ... ok
test root::tests::harness_skill_folder_is_not_a_project_root ... ok
test stage::tests::row1_brief_missing ... ok
test stage::tests::approval_drops_when_file_changes ... ok
test stage::tests::row3_brief_awaiting_approval ... ok
test stage::tests::row2_brief_invalid ... ok
test stage::tests::row10_needs_verify ... ok
test stage::tests::row6_spec_awaiting_approval ... ok
test stage::tests::row11_aar_missing ... ok
test stage::tests::row12_aar_invalid ... ok
test stage::tests::recorded_fingerprint_without_a_project_root_is_stale ... ok
test stage::tests::row13_ready ... ok
test stage::tests::row10_failed_or_unreported_verification_needs_verify ... ok
test state::tests::empty_state_serialises_to_nothing ... ok
test stage::tests::row4_spec_missing ... ok
test stage::tests::row8_tasks_invalid ... ok
test stage::tests::stages_are_numbered_and_ordered ... ok
test stage::tests::row5_spec_invalid ... ok
test stage::tests::row7_tasks_missing ... ok
test state::tests::load_corrupt_file_errors_with_path ... ok
test state::tests::load_missing_file_is_default ... ok
test stage::tests::row9_tasks_unchecked ... ok
test state::tests::sha256_hex_known_value ... ok
test state::tests::state_roundtrip ... ok
test validate::tests::archived_change_with_corrupt_state_fails_naming_file ... ok
test validate::tests::archived_change_with_edited_brief_fails ... ok
test validate::tests::archived_change_with_edited_spec_fails ... ok
test validate::tests::archived_change_with_failed_verification_fails ... ok
test validate::tests::archived_change_with_unreadable_tasks_reports_error ... ok
test validate::tests::clean_project_with_open_unapproved_change_passes ... ok
test validate::tests::archived_change_without_approval_fails ... ok
test validate::tests::archived_change_without_tasks_file_fails ... ok
test validate::tests::archived_change_without_verification_fails ... ok
test validate::tests::archived_change_with_unchecked_task_fails ... ok
test validate::tests::open_change_with_corrupt_state_fails_naming_file ... ok
test validate::tests::open_change_with_aar_before_verify_fails ... ok
test validate::tests::open_change_with_spec_before_brief_approval_fails ... ok
test validate::tests::archived_change_with_missing_brief_and_no_approval_fails ... ok
test validate::tests::open_change_with_invalid_spec_fails ... ok
test validate::tests::open_change_with_tasks_before_spec_approval_fails ... ok
test validate::tests::open_change_with_verify_before_tasks_done_fails ... ok
test verify::tests::verify_before_tasks_done_errors ... ok
test validate::tests::properly_archived_change_passes ... ok
test verify::tests::verify_empty_command_errors ... ok
test wizard::tests::append_spec_keeps_old_content_after_one_blank_line ... ok
test wizard::tests::awaiting_is_empty_when_nothing_waits ... ok
test wizard::tests::awaiting_lists_only_changes_waiting_with_their_file ... ok
test wizard::tests::render_spec_one_requirement_matches_spec ... ok
test wizard::tests::render_spec_keeps_order_with_blank_lines ... ok
test wizard::tests::rendered_brief_passes_check_brief ... ok
test wizard::tests::render_brief_matches_spec ... ok
test wizard::tests::rendered_spec_passes_check_spec ... ok
test validate::tests::open_change_with_invalid_aar_fails ... ok
test verify::tests::verify_unknown_command_errors_and_writes_nothing ... ok
test validate::tests::open_change_with_aar_before_a_passing_verify_fails ... ok
test verify::tests::verify_failure_records_exit_code_and_stays ... ok
test verify::tests::failed_state_save_leaves_no_stale_passing_record ... ok
test verify::tests::verify_md_contains_command_and_output ... ok
test validate::tests::reopened_tasks_after_a_verify_run_are_not_a_problem ... ok
test verify::tests::failing_run_after_a_passing_one_records_the_failure ... ok
test verify::tests::verify_success_records_and_moves_to_archive ... ok

test result: ok. 133 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 28 tests
test new_outside_project_exits_1_with_hint ... ok
test help_exits_0 ... ok
test help_lists_commands_without_guard ... ok
test guard_with_empty_stdin_exits_0_silently ... ok
test init_with_unknown_harness_exits_1_and_creates_nothing ... ok
test list_exits_0 ... ok
test archive_exits_1_before_the_archive_stage ... ok
test brief_wizard_needs_a_terminal ... ok
test init_then_new_creates_change_dir ... ok
test next_with_no_open_change_says_so_and_exits_0 ... ok
test guard_blocks_with_exit_2_and_reason_on_stderr ... ok
test usage_error_exits_1_not_2 ... ok
test new_without_name_and_terminal_exits_1 ... ok
test approve_works_without_a_terminal ... ok
test next_after_new_reports_stage_1_missing_brief ... ok
test next_with_unknown_name_still_exits_1 ... ok
test next_with_several_open_changes_lists_them_and_exits_0 ... ok
test archive_exits_0_on_a_prepared_change ... ok
test spec_wizard_needs_a_terminal ... ok
test validate_prints_ok_on_a_clean_project ... ok
test validate_exits_1_when_spec_exists_before_brief_approval ... ok
test verify_without_command_or_config_exits_1_and_writes_nothing ... ok
test verify_with_invalid_config_exits_1_naming_config ... ok
test verify_explicit_command_wins_over_config ... ok
test verify_failure_prints_the_captured_output_to_stderr ... ok
test verify_without_command_uses_config ... ok
test verify_success_prints_only_the_summary_line ... ok
test verify_runs_command_and_exits_with_its_code ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s


running 4 tests
test full_change_from_init_to_archive ... ok
test commit_and_writes_inside_cister_keep_the_verification ... ok
test verification_goes_stale_when_code_changes ... ok
test fingerprint_handles_many_untracked_files ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

    Checking cister v0.1.0 (/home/whiskyrie/Projetos/cister)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
   Compiling cister v0.1.0 (/home/whiskyrie/Projetos/cister)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.27s
     Running unittests src/lib.rs (target/debug/deps/cister-428ad44e6293527e)
     Running unittests src/main.rs (target/debug/deps/cister-2cdc0db365669650)
     Running tests/cli.rs (target/debug/deps/cli-5db1a05cf7fa8c5b)
     Running tests/flow.rs (target/debug/deps/flow-9c79032c5e04c702)
   Doc-tests cister
```
