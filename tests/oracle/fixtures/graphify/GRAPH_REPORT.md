# Graph Report - graphify  (2026-12-15)

## Corpus Check
- Large corpus: 1418 files · ~2,495,472 words. Semantic extraction will be expensive (many Claude tokens). Consider running on a subfolder.

## Summary
- 26365 nodes · 61283 edges · 1105 communities (961 shown, 144 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 1076 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- engine.py
- extract.py
- test_extract.py
- test_serve.py
- pathlib
- test_detect.py
- test_languages.py
- cli.py
- extract
- networkx
- to_json
- _read_text
- graphify/__main__.py
- test_build.py
- test_watch.py
- detect.py
- test_llm_backends.py
- test_dedup.py
- test_install.py
- test_analyze.py
- os
- extract_js
- watch.py
- test_chunking.py
- _rebuild_code
- build_from_json
- test_js_import_resolution.py
- serve.py
- _edge_labels
- _build_server
- FileSlice
- test_extract_cli.py
- test_cli_export.py
- llm.py
- gen.py
- test_multilang.py
- test_ruby_resolution.py
- test_skill_auto_refresh.py
- classify_file
- affected_nodes
- test_cache.py
- build_merge
- test_serve_http.py
- to_obsidian
- test_security.py
- extract_cpp
- graphify/cluster.py
- extract_python
- pytest
- _labels
- _call_llm
- test_dotnet.py
- json
- normalize_id
- test_hooks.py
- test_image_vision.py
- test_skillgen.py
- save_cached
- load_cached
- cache.py
- _get_extractor
- _resolve_single_node
- _load_graphifyignore
- _parse_llm_json
- to_wiki
- test_php_language_construct_calls.py
- extract_objc
- test_java_member_calls.py
- test_vbnet_extractor.py
- api.py
- test_path_cli.py
- main
- test_claude_md.py
- networkx_readwrite
- test_yaml_extraction.py
- subprocess
- parametrize
- test_hook_guard.py
- load_platforms
- dedup.py
- extract_bash_source
- watch
- build
- _invoke
- _extract
- test_ts_receiver_member_calls.py
- test_global_graph.py
- write_text_atomic
- test_codebuddy.py
- theme_gate.py
- test_python_parse_release.py
- generate
- test_opencode_plugin_refresh.py
- test_language_overrides.py
- test_mcp_ingest.py
- detect_incremental
- test_multigraph_diagnostics.py
- test_export_control_characters.py
- parametrize
- test_labeling.py
- god_nodes
- set_language_overrides
- ingest.py
- test_pascal_singleton_resolution.py
- reflect.py
- test_reflect.py
- terse.py
- test_cobol_extractor.py
- test_devin.py
- test_query_cli.py
- test_build_merge_hyperedges_and_prune.py
- extract_rust
- time
- test_lost_saved_semantic_nodes.py
- hooks.py
- _extract_with_adaptive_retry
- test_solidity_extractor.py
- test_unverified_semantic_shrink.py
- test_cross_repo_member_calls.py
- _edges_with_relation
- test_go_qualified_resolution.py
- file_hash
- test_indirect_dispatch.py
- extract_solidity
- install
- test_manifest_ingest.py
- finalize_raw_graph_endpoints
- extract_php
- test_terraform.py
- test_update_no_change_gate.py
- test_extract_twice_failing_file_carries_error_marker
- test_install_references.py
- test_kotlin_grammar.py
- test_stat_index_portability.py
- extract_scala
- _Collector
- raw/analyze.py
- HttpClient
- test_pascal.py
- _rewire_unique_stub_nodes
- test_rust_self_member_calls.py
- test_slice_checkpoint_completeness.py
- test_transcribe.py
- tempfile
- test_explain_cli.py
- test_python_underscore_resolution.py
- test_terse_commands.py
- _markdown_reconcile_fixture
- test_pg_introspect.py
- ingest_scip_json
- test_code_only_scope_4923.py
- test_c_include_resolution.py
- extract_pdf_text
- _shortest_path_text
- _emitted_hook_run
- test_rust_use_trees.py
- skipif
- test_tree_html.py
- test_src_layout_import_resolution.py
- test_type_only_import_cycles.py
- Response
- liquid.py
- test_minhash.py
- test_csharp_verbatim_interpolation.py
- test_terraform_modules.py
- _estimate_file_tokens
- test_sql_tsql_procedures.py
- test_alias_folding.py
- _reconcile_existing_graph
- resolve_interface_dispatch
- _file_stem
- _load_graph
- test_csharp_object_creation.py
- test_go_receiver_member_calls.py
- test_scip_ingest.py
- write_callflow_html
- introspect_cargo
- test_compact_graph_json.py
- test_cpp_conditional_initializers.py
- test_php_member_call_gaps.py
- extract_json
- test_uninstall_purge_safety.py
- test_query_induced_edges.py
- _check_shrink
- test_theme_gate.py
- client.py
- _unreported_fixture
- test_hook_compact.py
- test_cpp_alias_member_resolution.py
- test_incremental.py
- test_js_dynamic_imports.py
- test_python_import_resolution.py
- _llm_tiebreak
- test_graphdb_push_indexes.py
- extract_ejs
- reflect
- test_symbol_resolution.py
- test_csharp_qualified_receiver_calls.py
- skipif
- test_java_interface_dispatch.py
- _theme
- DataProcessor
- test_docx_to_markdown.py
- with
- test_csharp_contextual_keyword_names.py
- test_indirect_call_block_scoped_shadow.py
- _StoredSourcePaths
- _rebuild_lock
- TestDart
- _vault_extract
- test_rust_crate_use_scope.py
- extract_svelte
- test_louvain_exact.py
- test_querylog.py
- test_affected_overrides.py
- test_extract_code_only_cli.py
- test_hooks_rewrite.py
- exceptions.py
- test_obsidian_vault_migration.py
- google_workspace.py
- _detect_default_branch
- test_ext_tagged_id_clash.py
- test_indirect_call_function_expression_shadow.py
- test_java_overloads.py
- test_unc_probe_guard.py
- validate_extraction
- index.ts
- csharp.py
- test_dedup_survivor_richness.py
- CsharpNameResolver
- test_csharp_extension_resolution.py
- test_export_direction.py
- test_liquid_extractor.py
- test_read_hook.py
- test_scala_context_bounds.py
- test_skillgen_input_path_injection.py
- test_swift_cross_file_calls.py
- sample_import.ps1
- test_python_local_import_memo.py
- test_provider_registry.py
- test_agents_platform.py
- test_indirect_call_file_scope_callback_shadow.py
- test_install_roundtrip.py
- _make_symbol_doc
- transport.py
- test_callflow_html.py
- test_markdown_code_spans.py
- _label_batch_with_retry
- resolver_registry.py
- scip_ingest.py
- resolve_bash_source_edges
- test_partial_extraction_warning.py
- test_csharp_extension_calls.py
- test_cpp_template_members.py
- test_file_id_collision_4854.py
- test_jsconfig_baseurl.py
- cli
- drive_watch
- test_ocaml.py
- test_shopify_theme_json_extractor.py
- render_all
- test_shrink_guard_dedup_merge_4940.py
- test_objc_field_table_remap.py
- callflow_html.py
- generate_section_flowchart
- test_dedup_remaps_hyperedges.py
- test_ignore_file_encoding.py
- extract_astro
- test_swift_switch_modifier_idents.py
- test_css_extractor.py
- extract_robot
- prs.py
- test_prs.py
- test_cpp_inherited_member_resolution.py
- _extract
- test_go_same_file_receiver_calls.py
- _corpus
- test_word_count_cache.py
- multigraph_compat.py
- test_csharp_interface_dispatch.py
- io
- test_skill_no_backtick_substitution.py
- test_affected_seed_reference_forms.py
- test_csharp_member_nodes.py
- warnings
- test_search_hook.py
- Cookies
- sanitize_semantic_fragment
- test_rust_use_module_path_scaling.py
- extract_vue
- sample.rs
- test_r_extractor.py
- csharp_extension_harness.py
- test_affected_path_file_node.py
- test_cpp_objc_cross_file_calls.py
- test_csharp_underscore_collisions.py
- _make_git_dir
- types
- test_ollama_native_chat.py
- test_prune_sweeps_orphans.py
- test_source_file_encoding.py
- Demo.ViewModels
- _is_file_node_label
- test_external_stub_endpoints.py
- cross_repo_calls.py
- test_workers_by_work_size.py
- test_evidence_binding.py
- test_semantic_cleanup.py
- test_cpp_qualified_type_refs.py
- _bash_5574_theme
- test_hollow_chunks_arm_shrink_guard.py
- test_incomplete_build_guard.py
- test_js_dynamic_import_affected.py
- test_kotlin_java_call_edges_4935.py
- test_lookup_exit_codes.py
- test_python_decorators.py
- test_inferred_confidence_rubric.py
- sample.kt
- publish
- steps
- CppTypeLookup
- test_non_regular_files.py
- extract_commonlisp
- markdown.py
- save_query_result
- test_pascal_base_class_resolution.py
- attach_graph_impact
- typescript_advanced.ts
- test_charmap_encoding.py
- test_code_only_update_all_hosts.py
- test_cpp_forward_declarations.py
- test_csharp_explicit_interface.py
- test_python_local_import_call_shadowing_5421.py
- test_rust_scoped_call_resolution.py
- test_ts_import_type_arguments.py
- test_ts_typed_property_receivers.py
- test_unmapped_at_alias_resolution.py
- convert_office_file
- _normalize_ts_import_types
- extract_markdown
- test_backend_extras.py
- test_frontmatter_and_ssrf_hardening.py
- _run_rg
- test_incremental_type_stub_ids.py
- test_cluster_ambiguous_scale.py
- test_csharp_method_owner_labels.py
- test_elixir_qualified_calls.py
- test_go_builtin_call_targets.py
- test_go_embedded_method_promotion.py
- test_install_line_endings.py
- test_js_extends_require_4688.py
- test_python_inherited_method_calls.py
- test_python_member_call_language_gate.py
- test_rust_use_self_module.py
- test_sourceless_call_targets.py
- test_swift_protocol_dispatch.py
- manifest.json
- test_settings_merge.py
- sample.php
- select_diagram_nodes
- _norm
- test_inherited_field_receivers.py
- extract_c
- _resolve_python_member_calls
- extract_pascal
- _extract_pascal_regex
- resolve_ruby_member_calls
- test_query_names_its_graph.py
- test_sql_oracle_packages.py
- test_cpp_type_alias.py
- test_cross_extension_reexport_self_cycle.py
- test_csharp_enclosing_nested_types.py
- test_csharp_member_chain_calls.py
- test_elixir_import_resolution.py
- test_failed_ast_replacement.py
- test_install_upgrade.py
- unittest_mock
- test_java_type_resolution.py
- test_language_override_lifecycle.py
- test_lua_import.py
- test_php_static_call_resolution.py
- test_python_builtin_call_shadowing_4989.py
- _run
- test_rust_case_collisions.py
- test_undirected_mutual_call.py
- test_update_partial_manifest.py
- test_serve_reload_off_loop.py
- attributes
- pr-management.yml
- extract_julia
- shopify_theme_json.py
- extract_terraform
- _parse_ci
- _god_node_article
- test_4874_jvm_resolution.py
- test_build_merge_ghost_fold_4955.py
- test_csharp_enum_members.py
- test_csharp_overloads.py
- _mention_node
- _built
- test_graph_invariance.py
- test_imported_export_forwarding.py
- test_issue_3405_python_resolution.py
- test_python_package_reexport_module_call.py
- test_ts_inheritance.py
- scope_semantic_result
- ignored_predicate
- test_pascal_parse_recovery.py
- _VbCallIndex
- resolve_python_import_guided_calls
- _batch_triggers_rebuild
- test_wiki_link_filename_parity.py
- _build
- TDM
- test_cpp_forward_receiver_completion.py
- test_dedup_shrink_refuses_force_write.py
- test_go_type_alias.py
- test_indirect_call_external_import_shadow.py
- test_indirect_dispatch_module_attr.py
- test_js_member_collisions.py
- test_objc_category_interfaces.py
- test_pin_hash_seed.py
- test_rust_impl_method_collisions.py
- test_ts_decorators.py
- Window
- TDataProcessor
- sample.go
- welcome.yml
- label_communities_by_hub
- Path
- extract_r
- extract_sql
- test_install_hook_identity.py
- test_ollama_ctx_sizing.py
- fetch_worktrees
- DataProcessor
- test_erlang_extractor.py
- test_cpp_member_declaration_identity.py
- _calls
- test_elixir_unqualified_call_scope.py
- test_go_interface_methods.py
- test_js_incremental_barrel_retarget.py
- test_no_dedup_flag.py
- test_package_json_subpath_imports.py
- test_php_class_const_initializer_refs.py
- test_php_member_collisions.py
- test_python_parse_handoff.py
- test_semantic_similarity.py
- test_ts_indexed_access_properties.py
- test_typescript_enum_members.py
- AsyncHTTPTransport
- DataProcessor
- UserControl
- Window
- _semantic_id_remap
- pick_text
- typescript_tags.py
- _resolve_java_member_calls
- extract_lazarus_form
- graphify/__init__.py
- compute_pr_impact
- _make_scip_node_id
- test_astro_import_ids.py
- test_cpp_std_stubs.py
- test_csharp_extension_metadata.py
- _find
- test_dts_extensionless_import.py
- _parse_html_fragment
- test_extract_incremental_dynamic_import_stubs.py
- test_global_add_tag_inference.py
- test_go_interface_dispatch.py
- test_graph_equals_form_cli.py
- test_hook_chain_survives_skip.py
- test_loose_sibling_import_resolution.py
- test_minimax_install.py
- test_objc_method_collisions.py
- test_objc_property_ivar_receivers.py
- test_php_receiver_member_calls.py
- test_python_enclosing_scope_shadow.py
- test_python_external_import_calls.py
- test_python_type_alias.py
- test_resolution_collision_index.py
- test_shrink_guard_replaced_sources.py
- Path
- test_repeated_python_calls_keep_all_sites_and_real_missing_callers
- test_ts_object_alias_methods.py
- test_ts_typed_template_and_annotation.py
- AccountService
- test_extract_js_resolution_inputs.py
- feature_request.yml
- bench_extract.py
- _bash_invokes_search
- test_csharp_partial_classes.py
- _park_unresolved_member_call
- extract_fortran
- resolve_solidity_inherited_calls
- extract_vbnet
- _install_kilo_plugin
- _write_version_stamp
- test_js_incremental_shadowing_module.py
- DataProcessor
- sample.json
- test_cloud_cta.py
- test_cpp_preprocess.py
- test_cross_repo_shared_types.py
- test_csharp_field_generic_args.py
- _find
- test_csharp_receiver_type_names.py
- test_csharp_var_call_return_type.py
- test_extract_cache_location.py
- test_file_node_id_spec.py
- test_import_cycles_shortest_first.py
- fake_bundle
- test_merge_chunks_validation.py
- test_msbuild_dir_evidence.py
- test_out_dir_evidence.py
- test_php_type_resolution.py
- test_python_injected_factory_calls.py
- test_python_pytest_fixture_receivers.py
- test_python_typed_receiver_calls.py
- test_sql_comma_joins_and_dblink.py
- test_stat_index_multi_root.py
- fake_inner
- test_wheel_packaging.py
- Geometry
- test_python_subscript_type_refs.py
- _theme_index
- _norm_ident
- fetch_pr_files
- test_truncation_full_answer.py
- test_confidence_score_output.py
- Any
- parse_python_import_aliases
- test_incremental_added_import_target.py
- sample.zig
- conftest.py
- test_csharp_generic_callsites.py
- test_csharp_static_property_receiver.py
- _path_dropped_input
- test_go_package_type_fold.py
- test_go_same_name_receiver_across_packages.py
- _RecordingGraph
- test_incremental_unscanned_placeholders.py
- test_indirect_call_arrow_single_param_shadow.py
- test_indirect_call_catch_binding_shadow.py
- test_java_method_references.py
- test_js_incremental_reexports.py
- test_kotlin_function_references.py
- test_lua_method_calls.py
- test_node_id_canonical.py
- test_objc_enum_declarations.py
- test_python_property_reads.py
- test_qualified_type_competition.py
- test_scala_type_definition.py
- test_skill_codex_semantic_merge.py
- _unescape_bash_dq
- test_solidity_inherited_calls.py
- test_ts_namespace.py
- _plant_skill_tree
- test_wiki_case_only_relabel.py
- sample.razor
- geometry
- test_architecture_doc.py
- _needs_zig
- Animal
- HttpClient
- sample.dmf
- ScopedCallsUnit
- test_cpp_anonymous_namespace_receivers.py
- test_csharp_extension_keyword_types.py
- test_csharp_foreach_loop_variable.py
- test_cycles_cli.py
- parametrize
- test_delphi_form_resolution.py
- test_extraction_spec_ids.py
- test_go_sibling_receiver_with_outside_reference.py
- test_incremental_added_module_cache.py
- test_js_require_in_expression.py
- _md_heading_labels
- test_objc_member_calls.py
- test_phantom_external_import.py
- test_python_module_instance_calls.py
- test_python_package_init_module_call.py
- test_ruby_bare_self_send_calls.py
- test_sql_go_batches.py
- test_swift_import_resolution.py
- test_ts_import_require.py
- test_ast_ownership_does_not_evict_fail_closed_preserved_node
- raw/models.py
- body
- _ts_emit_decorator_edges
- _ruby_const_full_name
- test_walk_python_tree_iterative.py
- _mask_sql_comments
- test_injection_sentinel_coverage.py
- _parse_apm_fallback
- importlib
- hooks
- barrel_reexport.ts
- test_cluster_exclude_hubs.py
- test_code_stub_not_yaml_key.py
- test_cpp_receiver_parameters.py
- textwrap
- test_elixir_keyword_def_calls.py
- test_extract_cost_ledger.py
- _inferred_uses
- _python_call_pairs
- test_indirect_dispatch_getattr.py
- test_install_strings.py
- test_js_callback_calls.py
- test_js_exported_fn_call_resolution.py
- test_js_namespace_import_call_edges.py
- test_js_this_member_expressions.py
- test_jsx_component_usage_calls.py
- test_cluster_only_keeps_label_on_majority_membership_overlap
- _metafield_theme
- test_objc_callable_markers.py
- test_php_object_creation.py
- test_pnpm_workspace_globs.py
- test_rust_macro_argument_calls.py
- test_rust_type_alias_union.py
- test_scala_top_level_binding.py
- test_ts_generators.py
- test_typescript_module_extensions.py
- derive_sections_from_communities
- _custom_element_defines
- parse_memory_doc
- ExtendedService
- Worker
- TMainForm
- test_cjs_module_extension.py
- test_cpp_underscore_ids.py
- test_csharp_directive_encoding.py
- test_csharp_member_calls.py
- _refs
- test_csharp_static_chain_extension.py
- test_duplicate_annotation_edges.py
- test_go_method_value_indirect_calls.py
- test_grammar_cache_key.py
- test_incremental_id_collision.py
- test_indirect_dispatch_assign_return.py
- test_java_underscore_ids.py
- test_js_facts_parallel.py
- test_kotlin_interface_dispatch.py
- test_kotlin_object_literal.py
- Path
- test_lua_underscore_ids.py
- test_pascal_call_scoping.py
- test_pascal_record_methods.py
- test_python_bare_call_not_enclosing_method.py
- test_python_lambda_call_shadowing.py
- test_python_module_call_exact_name.py
- test_python_overload_impl_location.py
- test_python_param_call_shadowing.py
- test_python_pep695_type_params.py
- test_ruby_underscore_ids.py
- test_rust_in_file_call_binding.py
- test_scala_underscore_ids.py
- test_swift_underscore_ids.py
- test_ts_decorator_chains.py
- test_ts_factory_call_ownership.py
- cargo_introspect.py
- _csharp_pick_overload
- _resolve_csharp_member_calls
- extract_zig
- load_memory_docs
- dynamic_import.ts
- TSampleF
- test_dart_underscore_ids.py
- test_decl_def_merge_edge_scope.py
- test_elixir_underscore_ids.py
- _self_attr_call_targets
- test_go_import_repoint.py
- test_god_nodes_cli.py
- test_java_enum_members.py
- test_java_lombok_getter.py
- test_java_scoped_type_fqn.py
- test_kotlin_underscore_ids.py
- _setting_edges
- test_objc_category_portable_ids.py
- test_pascal_resolution.py
- test_phantom_cross_package_call.py
- test_py_incremental_shadowing_module.py
- test_python_import_never_resolves_to_itself.py
- test_python_imported_call_caller_collision.py
- test_resolve_memoization.py
- _run
- test_ts_local_alias_calls.py
- test_tsconfig_declaration_targets.py
- sample.ex
- sample.csproj
- resolve_dfm_handlers
- _resolve_typescript_member_calls
- Vec3
- compilerOptions
- Widget
- TXForm
- TBaseGadget
- ApiClient
- sample_calls.py
- test_build_located_semantic_identity.py
- test_cpp_member_call_by_receiver_type.py
- test_cpp_method_declarations.py
- test_cross_language_call_resolution.py
- test_merge_does_not_delete_an_unrelated_node_sharing_a_half_id
- test_dedup_prefix_derived_words.py
- test_extract_reports_skipped_media.py
- test_falkordb_integration.py
- test_file_truncation_warning.py
- test_go_package_var_type_refs.py
- test_import_self_loops.py
- test_incremental_partner_collision_closure.py
- test_java_parameter_shadowing.py
- test_js_destructured_export.py
- test_js_nested_function_enclosing_locals.py
- test_pi_guard_install.py
- test_python_aliased_call_in_method.py
- test_python_cross_file_uses_scan.py
- test_python_forward_ref_file_id.py
- test_python_import_scope_leak_5421.py
- test_resolve_memo_shared.py
- test_rust_prelude_trait_edges.py
- test_scala_abstract_methods.py
- test_skill_code_only_incremental_update.py
- test_sql_plpgsql_body_reads.py
- test_swift_computed_properties.py
- test_ts_new_expression_calls.py
- format_node_refs
- _resolve_csharp_extension_calls
- package.json
- _path_match
- lessons_fresh
- load_validated_semantic_fragment
- iter_raw_calls
- _attach_files
- TPanel
- test_antigravity_install.py
- test_c_macro_block_calls.py
- test_cpp_incremental_type_resolution.py
- test_cross_repo_external_call_guards.py
- _store_call
- test_dart_generic_type_params.py
- test_elixir_defdelegate.py
- test_incremental_import_salted_target.py
- test_java_anonymous_class.py
- test_java_lang_annotation_stubs.py
- test_js_module_level_anonymous_calls.py
- test_js_nested_function_scope.py
- _md_link_fixture
- _used
- test_no_cluster_run_only_keys.py
- test_ollama_retry_cap.py
- test_python_reexport_type_binding.py
- test_rust_type_parameter_references.py
- test_skill_version_warning.py
- test_sql_oracle_editionable.py
- test_swift_macro_declarations.py
- graph_path
- _assert_wiki_complete
- Headers
- _unquote_git_path
- fetch_pr
- HttpClient
- SampleSpec
- Foo
- sample_php_listen.php
- test_home_sandbox.py
- test_hyperedge_roundtrip.py
- test_js_require_external_package_call.py
- test_label_cli_drops_sentinel_and_bare_key_echoes
- _atx_headings
- test_js_liquid_keeps_liquid_references_handles_windows_separators
- test_go_method_declaration_emits_refs_only_when_name_present
- test_python_nested_class_identity.py
- test_qualified_annotation_stub_bind.py
- test_ts_this_field_memo.py
- test_ingest_capture_race.py
- sample_doctest.cpp
- SamplePackage
- contact_links
- generate_overview_cards
- _resolve_go_member_calls
- walk_manifest
- _scan_sql
- resolve_pascal_inherited_calls
- _topology_signature_for_compare
- sample.sh
- sample_php_container.php
- test_csharp_delegate_declarations.py
- test_partial_halves_within_one_csproj_still_merge
- test_save_manifest_reuses_prior_hash_for_unchanged_rows
- test_ignored_dir_pruned_walk_never_lists_contents
- test_backup_same_day_retries_missing_sidecar
- test_extract_js_destructured_require_named_symbols
- test_extract_parallel_returns_false_on_broken_pool
- test_extract_parallel_still_spawns_pool_for_multiple_workers
- test_go_package_var_calls.py
- test_js_dynamic_import_query.py
- test_long_path_hashing.py
- test_nested_type_owners.py
- test_owned_type_sources.py
- test_tree_html_malformed.py
- test_rebuild_code_sidecar_writes_are_atomic_and_labels_first
- _drop_shadowed_csharp_partial_bases
- importlib_util
- main.liquid
- Logger
- Logger
- TOtherGadget
- TGuarded
- TSqlBuilder
- TStranger
- TChildForm
- TChildForm
- sample.luau
- RateLimiter
- ColorResolver
- TVec
- sample.sln
- test_export_json_non_finite.py
- test_extract_memory_release.py
- test_go_type_refs_go_definitions.py
- test_js_require_binding_shadow.py
- test_kotlin_generic_type_params.py
- test_kotlin_typealias_declarations.py
- _graph_json
- test_pascal_enum_type_and_values_are_extracted
- test_skill_when_to_build.py
- TestSwiftProtocolRequirements
- _two_parse_graph
- test_ts_generic_type_params.py
- test_incremental_rebuild_preserves_call_to_unchanged_typescript_target
- _env_command_args
- _detached_launch
- _pin_hash_seed_if_needed
- shapes
- Server
- SAMPLE
- App
- Transformer
- test_scan_ignore_cost_is_per_directory_not_per_file
- test_3252_repoint_visits_only_the_importing_files_edges
- test_extract_warns_sql_grammar_failed_to_load
- _append_duplicate_config_entries
- test_worktree_guard_runs_on_primary_skips_linked
- test_pascal_no_duplicate_method_edges_tree_sitter
- test_extract_resolves_colliding_scopes_independently
- headings
- _section
- App.csproj
- _NoFileRedirectHandler
- Dup
- Dup
- AccountTrigger
- sample.dmi
- Foo
- Foo
- test_qualified_or_aliased_base_is_not_dropped_as_shadowed
- test_stdin_caller_first_extraction_skips_the_pool
- test_python_aliased_call_survives_warm_cache
- test_python_unresolved_member_calls_do_not_bind_to_bare_function
- test_extract_bash_missing_grammar_returns_error
- test_python_external_calls_survive_real_incremental_context
- test_checkout_hook_skips_same_head_noop_at_runtime
- test_toplevel_anchor_runs_from_the_top_when_git_starts_the_hook_in_a_subdir
- test_watch_rebuild_timeout_arms_a_timer_without_sigalrm
- test_watch_rebuild_timeout_runs_off_the_main_thread
- test_ingest_non_dict_input_returns_empty
- test_no_empty_id_node_or_edge
- test_importers_exact_file_name_wins_over_a_longer_name_with_that_stem
- _posix_skill_layout
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\env.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0002_add_preview_columns.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0003_make_siege_date_nullable.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0004_add_post_priority_config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0005_add_description_to_post_priority_config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0006_power_level_and_drop_sort_value.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0007_fix_group_number_max.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0008_add_matched_condition_id_to_position.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0009_add_discord_id_to_member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0010_add_last_seen_changelog_at_to_member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0011_add_post_suggest_preview.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\attack_day.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\auth.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\autofill.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\board.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\buildings.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\changelog.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\comparison.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\discord_sync.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\health.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\images.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\lifecycle.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\members.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\notifications.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\post_priority_config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\post_suggestions.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\posts.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\reference.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\siege_members.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\sieges.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\validation.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\version.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\base.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\seeds.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\session.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\dependencies\\auth.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\dependencies\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\main.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\middleware.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building_group.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building_type_config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\enums.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\member_post_preference.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\notification_batch.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\notification_batch_result.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\position.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_active_condition.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_condition.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_priority_config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\siege_member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\siege.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\rate_limit.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\attack_day.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\autofill.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\board.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\building.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\changelog.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\common.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\comparison.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post_condition.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post_suggestions.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\siege_member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\siege.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\validation.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\version.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\attack_day.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\autofill.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\board.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\bot_client.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\building_capacity.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\buildings.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\comparison.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\discord_sync.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\image_gen.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\lifecycle.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\members.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\notification_message.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\post_suggestions.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\posts.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\reference.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\siege_members.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\sieges.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\validation.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\telemetry.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\scripts\\seed_demo.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\scripts\\seed.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\conftest.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_attack_day.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_auth.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_auth_rate_limit.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_autofill.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_board.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_bot_client.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_buildings.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_changelog.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_comparison.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_config_endpoint.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_cors.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_discord_sync.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_enums.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_health.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_image_gen.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_lifecycle_integration.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_lifecycle.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_member_changelog_column.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_members.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_notification_message.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_notifications.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_post_suggestions_integration.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_post_suggestions.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_posts.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_reference.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_schema.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_seed_canonical.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_seed_demo.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_sieges.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_telemetry.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_validation.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_version.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\config.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\discord_client.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\http_api.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\telemetry.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\conftest.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\__init__.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_discord_client.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_get_guild_member.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_http_api.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_telemetry.py
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\board.spec.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\siege-lifecycle.spec.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\smoke.spec.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\eslint.config.js
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\playwright.config.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\postcss.config.js
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\board.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\changelog.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\client.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\config.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\members.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\notifications.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\App.tsx
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\main.tsx
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\vite-env.d.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\tailwind.config.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\vite.config.ts
- I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\vitest.config.ts
- _package_members
- test_same_namespace_receiver_resolves_without_using
- test_local_shadowing_field_of_different_type_poisons_name
- test_null_conditional_field_receiver_resolves
- test_null_conditional_this_field_receiver_resolves
- test_null_conditional_bare_this_receiver_resolves
- test_inherited_method_resolves_through_base_chain
- test_per_method_locals_resolve_independently
- test_same_method_shadow_still_poisons
- test_file_scoped_namespace_receiver_resolves
- test_out_declared_receiver_resolves
- test_static_local_function_param_survives_out_var_reuse
- test_sibling_pattern_rebind_conflict_poisons
- test_primary_constructor_parameter_resolves_member_calls
- test_uv_tool_probe_present_in_emitted_detect
- test_hook_probes_snap_confined_uv_tool_dirs
- test_hook_skips_head_on_exe
- test_install_fallback_is_loud_not_silent
- test_hook_check_no_additionalContext
- test_rebuild_bodies_are_shell_quote_safe
- test_rebuild_bodies_with_graphify_root_are_valid_python
- test_probes_use_find_spec_not_full_import
- test_shebang_read_is_null_byte_safe
- test_probe_prefers_sibling_python_exe_on_windows_layouts
- test_reference_definition_section_does_not_license_bare_mention
- test_bare_function_with_parentheses_still_resolves
- test_bare_function_survives_when_a_class_in_its_file_is_cited
- test_pascal_case_in_a_lowercase_convention_language_needs_evidence
- test_ingest_symbol_trailing_hash_no_display_name_has_non_empty_label
- test_relationship_target_unknown_emits_stub_node
- test_non_string_relative_path_falls_back_to_default
- test_non_string_language_falls_back
- test_documents_field_non_list_returns_empty
- test_occurrence_negative_line_falls_back_to_zero
- test_unique_cross_document_symbol_still_resolves
- test_relationship_truthy_string_flag_is_ignored
- test_relationship_int_flag_is_ignored
- test_relationship_boolean_true_routes_correctly
- test_ingest_multiple_symbols_in_one_document
- test_ingest_multiple_documents
- test_ingest_documents_empty_list
- test_ingest_edge_source_location_from_first_occurrence
- test_ingest_single_symbol_no_relationships
- test_ingest_duplicate_symbols_in_same_file_are_deduplicated
- test_ingest_document_item_not_a_dict_is_skipped
- test_ingest_symbol_without_symbol_id_is_skipped
- test_ingest_document_without_symbols_key
- test_ingest_symbol_without_kind_defaults_to_unknown
- test_ingest_document_relative_path_overrides_source_file_param
- test_ingest_symbol_with_short_range_uses_first_element_as_line
- test_ingest_symbol_with_documentation_becomes_description
- test_ingest_symbol_with_empty_documentation_skips_description
- test_ingest_edge_with_zero_sourceline_has_empty_location
- test_sanitize_drops_hyperedge_with_only_unknown_refs
- test_sanitize_boundary_sentence_threshold
- test_sanitize_rationale_only_propagates_through_rationale_for_edges
- test_sanitize_keeps_members_keyed_hyperedge
- crate_a
- crate_b
- graphifyy
- TXForm

## God Nodes (most connected - your core abstractions)
1. `extract()` - 1647 edges
2. `build_from_json()` - 408 edges
3. `_read_text()` - 382 edges
4. `_rebuild_code()` - 311 edges
5. `_make_id()` - 288 edges
6. `detect()` - 195 edges
7. `dispatch_command()` - 178 edges
8. `deduplicate_entities()` - 162 edges
9. `build_merge()` - 148 edges
10. `to_json()` - 146 edges

## Surprising Connections (you probably didn't know these)
- `test_hook_command_has_no_backslashes()` --calls--> `_resolve_graphify_exe()`  [INFERRED]
  tests/test_search_hook.py → graphify/install.py
- `_run_extract()` --calls--> `main()`  [EXTRACTED]
  tests/test_extract_cli.py → graphify/__main__.py
- `_run()` --calls--> `main()`  [EXTRACTED]
  tests/test_extract_cli.py → graphify/__main__.py
- `_run()` --calls--> `main()`  [EXTRACTED]
  tests/test_extract_cli.py → graphify/__main__.py
- `run()` --calls--> `main()`  [EXTRACTED]
  tests/test_failed_ast_replacement.py → graphify/__main__.py

## Import Cycles
- 1-file cycle: `tests/fixtures/sample.sv -> tests/fixtures/sample.sv`

## Communities (1105 total, 144 thin omitted)

### Community 0 - "engine.py"
Cohesion: 0.01
Nodes (271): _import_c(), _import_csharp(), _import_kotlin(), _c_collect_type_refs(), _cpp_call_name(), _cpp_class_fields(), _cpp_class_lookup_facts(), _cpp_collect_type_refs() (+263 more)

### Community 1 - "extract.py"
Cohesion: 0.01
Nodes (228): _augment_js_reexport_edges(), _cpp_conditional_tokens(), _cpp_expression_conditional_groups(), _csharp_contextual_name_offsets(), _csharp_overload_index(), _csharp_used_as_name(), _csharp_word_byte(), _drop_java_lang_annotation_stubs() (+220 more)

### Community 2 - "test_extract.py"
Cohesion: 0.01
Nodes (164): by_label_by_id(), test_3252_alias_and_inheritance(), test_3252_aliased_import_repoints_references(), test_3252_cross_language_same_name_definition(), test_3252_exact_import_beats_global_ambiguity(), test_3252_inheritance_repoints_inherits_edge(), test_3252_metadata_preservation(), test_3252_relative_imports() (+156 more)

### Community 3 - "test_serve.py"
Cohesion: 0.01
Nodes (217): _tool_import_cycles(), _communities_from_graph(), _community_header(), _filter_graph_by_context(), _find_node(), _has_chinese(), _import_cycles_text(), _int_arg() (+209 more)

### Community 4 - "pathlib"
Cohesion: 0.01
Nodes (119): _augment_cpp_string_tests(), _emit_rescued_import(), _extract_js_rationale(), _add_doc_ref(), _add_rationale(), _extract_python_rationale(), _add_rationale(), _get_docstring() (+111 more)

### Community 5 - "test_detect.py"
Cohesion: 0.01
Nodes (147): clear_resolved_key_memo(), detect(), _is_sensitive(), as_posix_list(), _detected(), _git(), _git_init(), _git_workspace_with_worktree() (+139 more)

### Community 6 - "test_languages.py"
Cohesion: 0.01
Nodes (122): extract_csharp(), extract_groovy(), _julia_dispatch(), node_id_label(), _references(), _relations(), test_apex_contains_and_method_relations(), test_apex_method_return_type_fix_does_not_match_initializers_or_control_flow() (+114 more)

### Community 7 - "cli.py"
Cohesion: 0.02
Nodes (119): load_graph(), resolve_seed_outcome(), format_import_cycles_text(), _abs_identity(), _alias_index(), _backfill_origin(), _explained(), _kept() (+111 more)

### Community 8 - "extract"
Cohesion: 0.02
Nodes (143): _attach_cpp_out_of_line_methods(), _canonicalize_csharp_namespace_nodes(), _check_tree_sitter_version(), extract(), _decompose(), _learn(), _portable_out_of_root_sf(), _remapped() (+135 more)

### Community 9 - "networkx"
Cohesion: 0.02
Nodes (91): _accumulate_by_level(), _accumulate_by_node(), _betweenness_centrality(), _cross_community_surprises(), _node_community_map(), suggest_questions(), edge_datas(), attach_hyperedges() (+83 more)

### Community 10 - "to_json"
Cohesion: 0.02
Nodes (117): cluster(), _cypher_escape(), _cypher_label(), _cypher_provenance(), _dedup_node_filenames(), _graphify_version(), _sorted_by_json_key(), _strip_diacritics() (+109 more)

### Community 11 - "_read_text"
Cohesion: 0.02
Nodes (127): _get_c_func_name(), _import_java(), _walk_scoped(), _import_js(), _import_php(), _import_scala(), _import_swift(), _resolve_name() (+119 more)

### Community 12 - "graphify/__main__.py"
Cohesion: 0.03
Nodes (86): _agents_install(), _agents_platform_install(), _agents_platform_uninstall(), _agents_uninstall(), _always_on(), _amp_install(), _amp_legacy_cleanup(), _amp_uninstall() (+78 more)

### Community 13 - "test_build.py"
Cohesion: 0.01
Nodes (95): dedupe_edges(), dedupe_nodes(), _execution_wins(), load_extraction(), test_absolute_derived_semantic_ids_rekeyed(), test_absolute_derived_semantic_ids_rekeyed_backslash(), test_alias_node_gets_nonempty_norm_label(), test_alias_node_ghost_merges_into_ast_twin() (+87 more)

### Community 14 - "test_watch.py"
Cohesion: 0.02
Nodes (84): check_update(), _notify_only(), _2406_calls(), _2406_graph(), _2406_nid(), _2406_seed(), _2437_seed(), _2438_indirects() (+76 more)

### Community 15 - "detect.py"
Cohesion: 0.02
Nodes (83): clear_run_md5(), _auto_follow_symlinks(), _checkout_prefix(), classify_manifest_deletions(), _collapse_manifest_duplicates(), _active_patterns(), _ignored_for_scan(), _folded_anchor_parts() (+75 more)

### Community 16 - "test_llm_backends.py"
Cohesion: 0.02
Nodes (114): _azure_client(), _call_azure(), _call_claude(), _call_openai_compat(), extract_files_direct(), _extraction_system(), _get_backend_api_key(), _mark_hollow() (+106 more)

### Community 17 - "test_dedup.py"
Cohesion: 0.02
Nodes (91): deduplicate_entities(), _doc(), _make_edges(), _make_nodes(), test_dedup_handles_non_dict_entries_with_single_valid_node(), test_dedup_skips_non_dict_nodes_edges_and_hyperedges(), test_absolute_source_path_still_defines_id(), test_active_plan_survives_archived_copy_order_independent() (+83 more)

### Community 18 - "test_install.py"
Cohesion: 0.02
Nodes (103): _agents_install(), _agents_uninstall(), _cli_dispatched_commands(), _deny_writes_to(), _hook_commands(), _install(), _kilo_install(), _kilo_uninstall() (+95 more)

### Community 19 - "test_analyze.py"
Cohesion: 0.02
Nodes (108): _cross_file_surprises(), _cross_language(), _descending_order(), _file_category(), find_import_cycles(), graph_diff(), _collect_edges(), edge_dir() (+100 more)

### Community 20 - "os"
Cohesion: 0.02
Nodes (91): deduplicate_by_label(), _norm_label(), _bash_commands(), _bash_read_target(), _gc_hook_session_markers(), _graph_hint(), _hint_text(), _hook_strict_enabled() (+83 more)

### Community 21 - "extract_js"
Cohesion: 0.02
Nodes (85): extract_js(), test_runtime_comparison_import_is_not_a_type_import(), test_runtime_import_survives_type_import_of_same_package(), test_type_import_does_not_emit_runtime_edge_or_package_path(), test_barrel_local_exports_still_extracted(), test_barrel_reexport_confidence_extracted(), test_barrel_reexport_context_tagged(), test_barrel_reexport_emits_imports_from() (+77 more)

### Community 22 - "watch.py"
Cohesion: 0.02
Nodes (78): disambiguate_file_labels_in_nodes(), qualify_csharp_method_labels_in_nodes(), label_still_applies(), members_by_community(), classify_manifest_files(), is_resolution_input(), refresh_terraform_paths(), _apply_resource_limits() (+70 more)

### Community 23 - "test_chunking.py"
Cohesion: 0.02
Nodes (75): _downgrade_non_ast_extracted_confidence(), extract_corpus_parallel(), _checkpoint_chunk(), _out_of_scope(), _resolve_against_root(), _save_checkpoint(), _is_rationale_stub(), _is_vision_image() (+67 more)

### Community 24 - "_rebuild_code"
Cohesion: 0.02
Nodes (69): _rebuild_code(), test_hook_reconciles_corpus_only_changes(), rebuild(), _add_caller_of_fa(), built(), _cli(), _corpus(), _cross_file_calls() (+61 more)

### Community 25 - "build_from_json"
Cohesion: 0.03
Nodes (79): build_from_json(), edge_data(), _mint_external_stub(), test_build_from_json_preserves_first_direction_on_bidirectional_pair(), test_edge_data_multidigraph(), test_edge_data_multigraph_with_parallel_edges(), test_edge_data_simple_graph(), test_edge_missing_source_file_backfilled_from_node() (+71 more)

### Community 26 - "test_js_import_resolution.py"
Cohesion: 0.06
Nodes (111): _file_node_id(), _barrel_fixture(), _deal_barrel_fixture(), _dist_only_exports_package(), _extract_for(), _has_edge(), _has_no_symbol_to_symbol_edge(), _has_symbol_edge() (+103 more)

### Community 27 - "serve.py"
Cohesion: 0.03
Nodes (74): _ambiguity_message(), _ApiKeyMiddleware, _complete_induced_edges(), _compute_idf(), _enclosed_by(), find_node_ambiguity(), _find_node_tiers(), _flatten_attr_text() (+66 more)

### Community 28 - "_edge_labels"
Cohesion: 0.02
Nodes (88): extract_java(), extract_kotlin(), _edge_labels(), test_apex_interface_extends(), test_fortran_abstract_extends_also_emits_inherits_edge(), test_fortran_derived_type_extends_emits_inherits_edge(), test_fortran_generic_interface_is_a_callable_node(), test_fortran_parameter_and_return_type_contexts() (+80 more)

### Community 29 - "_build_server"
Cohesion: 0.03
Nodes (82): _git_head(), _split_frontmatter(), format_section(), _headings(), is_section_node(), read_section(), _resolve_inside(), resolve_section_query() (+74 more)

### Community 30 - "FileSlice"
Cohesion: 0.04
Nodes (69): _best_cut(), bisect_slice(), expand_oversized_files(), FileSlice, is_complete_slice_coverage(), is_splittable_text(), make_full_slice(), _pdf_text() (+61 more)

### Community 31 - "test_extract_cli.py"
Cohesion: 0.03
Nodes (59): _clear_backend_keys(), _code_only_corpus(), _failing_sql(), ignored_nested_repo(), _make_corpus(), _manifest_row(), _node_sources(), _ok_sql() (+51 more)

### Community 32 - "test_cli_export.py"
Cohesion: 0.04
Nodes (73): surprising_connections(), score_all(), _calls(), _dispatch_graphdb_push(), _init_git_repo(), _make_graph(), _rename(), _run() (+65 more)

### Community 33 - "llm.py"
Cohesion: 0.02
Nodes (58): backend_detection_env_vars(), backend_disabled_by_env(), _backend_env_keys(), _backend_supports_vision(), _balanced_object(), _bedrock_inference_config(), _call_ollama_native(), _claude_cli_available() (+50 more)

### Community 34 - "gen.py"
Cohesion: 0.02
Nodes (54): test_always_on_roundtrip_is_byte_faithful(), test_git_show_validators_skip_cleanly_without_origin_v8(), _always_on_constants(), always_on_roundtrip(), bless(), check(), _enum_lines(), _expected_path() (+46 more)

### Community 35 - "test_multilang.py"
Cohesion: 0.03
Nodes (77): _call_pairs(), _confidences(), _edge_labels(), _edges_with_relation(), _extract_sql_or_skip(), _labels(), _normalize_symbol_label(), test_cache_hit_returns_same_result() (+69 more)

### Community 36 - "test_ruby_resolution.py"
Cohesion: 0.05
Nodes (81): extract_ruby(), _call_edges_matching(), _find_raw_call(), _has_call_edge(), _labels(), _method_edges(), _mixes_in(), _node_labels() (+73 more)

### Community 37 - "test_skill_auto_refresh.py"
Cohesion: 0.04
Nodes (63): _copy_skill_file(), _platform_skill_destination(), _skill_lock(), _skill_lock_path(), _try_skill_lock(), _check_skill_version(), _refresh_one_skill(), _refresh_stale_skills() (+55 more)

### Community 38 - "classify_file"
Cohesion: 0.03
Nodes (60): classify_file(), FileType, _shebang_file_type(), _shebang_interpreter(), _strip_interpreter_version(), is_package_manifest_path(), test_classify_attention_paper(), test_classify_google_workspace_shortcuts() (+52 more)

### Community 39 - "affected_nodes"
Cohesion: 0.03
Nodes (57): affected_nodes(), AffectedHit, _as_repo_relative(), _bare_name(), format_affected(), _format_location(), _java_params(), _may_be_same_param() (+49 more)

### Community 40 - "test_cache.py"
Cohesion: 0.03
Nodes (49): _body_content(), check_semantic_cache(), prompt_fingerprint(), cache_root(), _graph_ids(), _portability_corpus(), _reset_stat_index(), test_body_content_dash_text_line_is_not_close_delimiter() (+41 more)

### Community 41 - "build_merge"
Cohesion: 0.04
Nodes (55): build_merge(), _in_new_graph(), _isolated_sourceless(), _sweep_orphans(), _hashable(), _is_external_stub(), test_fuzzy_dedup_incoming_bridge_case(), test_fuzzy_dedup_incoming_merges_into_protected_as_canonical() (+47 more)

### Community 42 - "test_serve_http.py"
Cohesion: 0.05
Nodes (61): _build_http_app(), _MCPASGIApp, _call(), mcp(), _project(), _rpc(), _session(), test_affected_absolute_path_uses_the_shared_graph_root() (+53 more)

### Community 43 - "to_obsidian"
Cohesion: 0.04
Nodes (59): _obsidian_tag(), to_obsidian(), _owned_write(), _yaml_str(), _component_name_max(), stem_filename_budget(), write_text_atomic_if_changed(), test_to_canvas_preserves_existing_when_replace_fails() (+51 more)

### Community 44 - "test_security.py"
Cohesion: 0.03
Nodes (78): _build_opener(), _max_graph_file_bytes(), redact_secrets(), safe_fetch(), _sanitize_metadata_string(), _sanitize_metadata_value(), validate_graph_path(), validate_url() (+70 more)

### Community 45 - "extract_cpp"
Cohesion: 0.03
Nodes (60): _blank_cpp_comment_keeping_splices(), _blank_cpp_export_decl_macro(), _blank_keeping_newlines(), _cpp_comment_and_literal_spans(), extract_cpp(), _normalize_cpp_cli(), _normalize_cpp_directive_comments(), _normalize_cpp_export_macros() (+52 more)

### Community 46 - "graphify/cluster.py"
Cohesion: 0.04
Nodes (53): _coerce_weight_with_flag(), cohesion_score(), _effective_weight(), _has_conflicting_reciprocal_edges(), _induced_rows(), _load_cached_partition(), _native_leiden(), _partition() (+45 more)

### Community 47 - "extract_python"
Cohesion: 0.04
Nodes (56): extract_python(), _redact_rationale_labels(), test_calls_deduplication(), test_calls_edges_emitted(), test_calls_no_self_loops(), test_extract_python_finds_class(), test_extract_python_finds_methods(), test_extract_python_no_dangling_edges() (+48 more)

### Community 48 - "pytest"
Cohesion: 0.03
Nodes (45): _corrupt(), test_affected_load_graph_corrupt_raises_runtimeerror(), test_build_merge_corrupt_graph_raises_runtimeerror(), test_diagnostics_read_corrupt_raises_runtimeerror(), _php_grammar_available(), test_php_cache_get_avoids_route_false_positive(), test_php_closures_produce_no_duplicate_nodes(), test_php_file_scope_arg_closure_call_resolves_to_the_closure() (+37 more)

### Community 49 - "_labels"
Cohesion: 0.03
Nodes (71): extract_swift(), _labels(), test_apex_class_extraction(), test_apex_enum_extraction(), test_apex_file_node_present(), test_apex_interface_extraction(), test_apex_method_extraction(), test_apex_trigger_extraction() (+63 more)

### Community 50 - "_call_llm"
Cohesion: 0.04
Nodes (52): _call_claude_cli(), _call_llm(), _claude_cli_args(), _claude_cli_envelope(), _claude_cli_error(), _claude_cli_supports_json_schema(), _no_window_kwargs(), _resolve_api_timeout() (+44 more)

### Community 51 - "test_dotnet.py"
Cohesion: 0.04
Nodes (57): extract_csproj(), extract_slnx(), extract_xaml(), _project_xml_is_safe(), _xaml_inferred_viewmodel_names(), _event_targets(), _labels(), _relations() (+49 more)

### Community 52 - "json"
Cohesion: 0.05
Nodes (48): read_package_version(), sync_manifests(), _run(), test_cargo_flag_with_a_manifest_still_adds_crate_nodes(), test_cargo_flag_without_a_manifest_still_writes_the_graph(), _env(), _run(), test_allows_and_nudges_with_graph() (+40 more)

### Community 53 - "normalize_id"
Cohesion: 0.04
Nodes (48): _alias_lang_compatible(), _resolve_endpoint(), extract_elixir(), add_edge(), add_node(), _call_keyword(), _call_scope_for(), _def_name() (+40 more)

### Community 54 - "test_hooks.py"
Cohesion: 0.06
Nodes (53): install(), status(), uninstall(), _make_git_repo(), _set_hookspath(), _status_line(), test_baked_viz_limit_yields_to_an_explicit_per_run_override(), test_both_hooks_configured() (+45 more)

### Community 55 - "test_image_vision.py"
Cohesion: 0.04
Nodes (55): _anthropic_content(), _anthropic_response_text(), _bedrock_content(), _bedrock_response_text(), _build_image_refs(), _call_bedrock(), _image_notes(), _ImageRef (+47 more)

### Community 56 - "test_skillgen.py"
Cohesion: 0.03
Nodes (42): _claude_artifacts(), _platform_artifacts(), test_agents_renders_its_own_agents_md_hooks_wording(), test_always_on_renders_six_blocks(), test_amp_has_no_pretooluse_caveat_anywhere(), test_amp_renders_native_agents_md_integration_v8_faithfully(), test_audit_allowlist_documents_only_consolidations(), test_claude_flavored_hosts_keep_their_hooks_text_unchanged() (+34 more)

### Community 57 - "save_cached"
Cohesion: 0.03
Nodes (40): cache_dir(), _grammar_fingerprint(), prune_semantic_cache(), _salted_key(), save_cached(), test_cache_entry_round_trips_past_windows_max_path(), _import_result(), test_hit_is_a_miss_once_a_recorded_import_target_is_gone() (+32 more)

### Community 58 - "load_cached"
Cohesion: 0.04
Nodes (43): _group_has_partial_marker(), load_cached(), save_semantic_cache(), group_skipped(), _recover_group_path(), resolved_source_path(), test_mark_semantic_cache_partial_forces_next_run_miss(), test_node_only_and_node_edge_semantic_results_cached() (+35 more)

### Community 59 - "cache.py"
Cohesion: 0.05
Nodes (43): _absolutize_source_files_in(), _cache_entry_path(), cached_files(), cached_word_count(), cached_word_count_and_hash(), _cleanup_stale_ast_entries(), _content_digest(), _ensure_stat_index() (+35 more)

### Community 60 - "_get_extractor"
Cohesion: 0.04
Nodes (45): _get_extractor(), _ast_owned(), _apply_standard_change(), built_corpus(), _caller_is_reconcile(), _for(), _header_nodes(), _make_corpus() (+37 more)

### Community 61 - "_resolve_single_node"
Cohesion: 0.05
Nodes (50): _resolve_path_endpoint(), _resolve_single_node(), _class_id(), _ctor_ids(), _graph(), test_call_form_query_is_unchanged(), test_constructors_move_one_tier_down(), test_csharp_class_name_resolves_to_the_class() (+42 more)

### Community 62 - "_load_graphifyignore"
Cohesion: 0.03
Nodes (46): _find_vcs_root(), _has_build_output_markers(), _has_coverage_artifacts(), _has_msbuild_markers(), _has_venv_markers(), _is_ignored(), _is_noise_dir(), _load_graphifyignore() (+38 more)

### Community 63 - "_parse_llm_json"
Cohesion: 0.04
Nodes (47): _coerce_hyperedge_member_refs(), _coerce_id(), _parse_llm_json(), _sanitize_fragment(), test_sanitize_fragment_coerces_dict_members_to_strings(), _fenced(), test_ambiguous_response_retries_or_leaves_file_uncached(), extract() (+39 more)

### Community 64 - "to_wiki"
Cohesion: 0.05
Nodes (44): to_wiki(), _inline_links(), _make_graph(), test_article_navigation_footer(), test_audit_trail_counts_parallel_edges_individually(), test_community_article_handles_null_source_file(), test_community_article_has_audit_trail(), test_community_article_has_cross_links() (+36 more)

### Community 65 - "test_php_language_construct_calls.py"
Cohesion: 0.07
Nodes (54): _calls(), _extract(), test_explicit_this_chain_and_implicit_field(), test_forward_declaration_is_not_a_competing_definition(), test_incremental_caller_uses_persisted_header_fields(), test_inner_binding_is_the_only_target(), test_lowercase_smart_pointer_type_uses_the_declared_receiver(), test_namespace_ambiguity_does_not_pick_a_same_named_class() (+46 more)

### Community 66 - "extract_objc"
Cohesion: 0.04
Nodes (40): extract_dart(), _find_matching_paren(), _is_dart_generic_declaration(), _parse_dart_type_params(), _cpp_declarator_name(), _cpp_field_types(), _cpp_local_var_types(), _cpp_parameter_types() (+32 more)

### Community 67 - "test_java_member_calls.py"
Cohesion: 0.09
Nodes (63): _call_owners(), _calls(), _find(), _owner_of(), test_ambiguous_receiver_type_emits_no_edge(), test_ancestor_outside_the_corpus_leaves_inherited_call_unresolved(), test_bare_call_declared_by_two_interfaces_binds_nothing(), test_bare_call_reaches_a_method_inherited_from_another_file() (+55 more)

### Community 68 - "test_vbnet_extractor.py"
Cohesion: 0.09
Nodes (63): _call_edges(), _caller(), _calls(), _edge_labels(), _extract_files(), _graph_calls(), _node_id(), _project() (+55 more)

### Community 69 - "api.py"
Cohesion: 0.05
Nodes (32): handle_delete(), handle_enrich(), handle_get(), handle_list(), handle_search(), handle_upload(), batch_parse(), parse_and_save() (+24 more)

### Community 70 - "test_path_cli.py"
Cohesion: 0.04
Nodes (38): _arrow_line(), _cross_file_symbol_graph(), _diamond_graph(), _file_to_symbol_only_graph(), _flipped_marker_graph(), _no_such_node_graph(), _normalizing_decoy_graph(), _run() (+30 more)

### Community 71 - "main"
Cohesion: 0.04
Nodes (49): resolve_seed(), main(), _affected_sources(), _class_theme_graph(), test_affected_absolute_seed_outside_root_misses_cleanly(), test_affected_absolute_seed_resolves_via_graph_root_off_cwd(), test_affected_absolute_seed_with_graph_not_under_out_dir(), test_affected_cli_forces_directed_on_undirected_graph() (+41 more)

### Community 72 - "test_claude_md.py"
Cohesion: 0.03
Nodes (34): _isolated(), test_install_agents_md_is_idempotent(), test_install_appends_to_existing_claude_md(), test_install_contains_expected_rules(), test_install_creates_claude_md(), test_install_creates_settings_json(), test_install_idempotent_message(), test_install_ignores_user_level_claude_md() (+26 more)

### Community 73 - "networkx_readwrite"
Cohesion: 0.07
Nodes (41): _estimate_tokens(), _hr(), print_benchmark(), _query_subgraph_tokens(), run_benchmark(), _safe(), _make_graph(), _graph_payload() (+33 more)

### Community 74 - "test_yaml_extraction.py"
Cohesion: 0.06
Nodes (38): extract_yaml(), add_edge(), add_node(), walk(), _by_label(), test_cloudformation_intrinsic_tag_still_does_not_execute_python_tag(), test_cloudformation_intrinsic_tags_do_not_fail_the_whole_file(), test_composite_action_outside_github_dir() (+30 more)

### Community 75 - "subprocess"
Cohesion: 0.06
Nodes (36): test_detection_tests_pass_with_every_backend_variable_exported(), test_help_survives_reader_closing_pipe_early(), test_small_buffered_output_survives_reader_that_reads_nothing(), test_help_aligns_the_uninstall_and_diagnose_description_columns(), test_help_lists_every_install_platform(), test_help_lists_project_query_defaults_and_depth_range(), test_help_lists_prs_provider_and_export_formats(), test_help_places_clones_own_options_after_clone_not_merge_graphs() (+28 more)

### Community 76 - "parametrize"
Cohesion: 0.04
Nodes (38): _dep_entry(), _single_file_call_pairs(), test_an_empty_or_blank_version_keeps_the_bare_name_and_makes_no_ref_or_link(), test_call_on_another_receiver_is_not_claimed_by_the_callers_class(), test_cpp_two_bases_declaring_the_name_bind_nothing(), test_csharp_base_class_named_like_an_interface_is_a_base(), test_csharp_class_does_not_inherit_the_members_of_an_interface(), test_csharp_two_classes_of_one_name_leave_a_base_unresolved() (+30 more)

### Community 77 - "test_hook_guard.py"
Cohesion: 0.07
Nodes (59): _cli(), _ctx(), _env(), _fresh_stamp(), _invoke(), _invoke_with_graph(), _read_payload(), _search_payload() (+51 more)

### Community 78 - "load_platforms"
Cohesion: 0.04
Nodes (31): _part_a_calls(), test_part_a_passes_an_explicit_root(), test_relocating_only_the_cache_does_not_rename_part_a_nodes(), _powershell_platform_keys(), test_agents_audit_baseline_is_amps_v8_body(), test_agents_body_matches_amp_modulo_hooks_wording(), test_all_progressive_hosts_check_and_audit_clean(), test_amp_audit_coverage_passes_against_its_own_v8() (+23 more)

### Community 79 - "dedup.py"
Cohesion: 0.05
Nodes (34): _collision_rank(), _defines_id(), _disambiguate_defining_collisions(), key(), _extension_qualified_id(), _full_stem(), _id_prefixes(), _is_code() (+26 more)

### Community 80 - "extract_bash_source"
Cohesion: 0.06
Nodes (41): _bash_assignment_base(), _bash_inline_script_dir_path(), _bash_source_suffix(), extract_bash_source(), add_edge(), add_node(), _anchorable_base_str(), _apply_unset() (+33 more)

### Community 81 - "watch"
Cohesion: 0.04
Nodes (26): _is_read_only_event(), _observer_accepts_event_filter(), _rebuild_timeout(), watch(), add_tree(), _watch_event_filter(), on_any_event(), remove_tree() (+18 more)

### Community 82 - "build"
Cohesion: 0.05
Nodes (33): build(), _coerce_non_string_ids(), test_full_build_protected_ids_none_retains_global_dedup(), _assert_reference_lands_on_the_other_file(), _protocol_reference_input(), test_build_calls_dedup(), test_build_dedup_preserves_semantic_attributes(), test_build_from_subdirectory_moves_edges_to_renamed_node() (+25 more)

### Community 83 - "_invoke"
Cohesion: 0.12
Nodes (51): _assert_stale(), _project(), test_basename_or_suffix_collision_is_not_extraction_evidence(), test_custom_output_manifest_is_used(), test_decomposed_filename_matches_normalized_manifest_key(), test_legacy_hash_schema(), test_needs_update_wins_over_matching_hash(), test_newer_unchanged_file_uses_real_extraction_hash() (+43 more)

### Community 84 - "_extract"
Cohesion: 0.06
Nodes (35): _extract(), _node(), _references(), test_ambiguous_bare_name_yields_no_edge(), test_bare_function_mention_in_a_sibling_section_needs_its_own_evidence(), test_bare_function_mention_survives_when_symbol_itself_cited_with_parentheses(), test_bare_function_mention_survives_when_the_document_cites_another_symbol_from_its_file(), test_bare_function_resolves_when_class_is_cited_after_it_in_document() (+27 more)

### Community 85 - "test_ts_receiver_member_calls.py"
Cohesion: 0.07
Nodes (57): _caller_hits(), _calls(), _class_pairs(), _cross_file_edges(), _hits(), _parked(), test_a_class_declared_in_an_sfc_script_block_still_answers(), test_a_class_from_another_language_neither_answers_nor_blocks_parking() (+49 more)

### Community 86 - "test_global_graph.py"
Cohesion: 0.07
Nodes (39): prefix_graph_for_global(), prune_repo_from_graph(), _save_extract_manifest(), _file_hash(), global_add(), global_list(), global_path(), global_remove() (+31 more)

### Community 87 - "write_text_atomic"
Cohesion: 0.05
Nodes (30): _write_graph_json_atomic(), _dump_item(), _write(), _write_items(), _atomic_replace(), os_replace_with_fallback(), write_json_atomic(), _write_json_payload() (+22 more)

### Community 88 - "test_codebuddy.py"
Cohesion: 0.05
Nodes (31): codebuddy_install(), _codebuddy_install_user(), _codebuddy_md_path(), _settings_path(), _skill_path_user(), test_codebuddy_in_platform_config(), test_codebuddy_install_hook_has_bash_matcher(), test_codebuddy_install_hook_has_read_glob_matcher() (+23 more)

### Community 89 - "theme_gate.py"
Cohesion: 0.09
Nodes (35): _blank(), _callers(), cases_a(), cases_b(), cases_c(), cases_d(), cases_e(), cases_f() (+27 more)

### Community 90 - "test_python_parse_release.py"
Cohesion: 0.05
Nodes (31): _java_declaration_query(), _java_declarations(), _java_import_rows(), _parse_python_tree(), _python_reference_queries(), _resolve_cross_file_imports(), resolve_import(), _text() (+23 more)

### Community 91 - "generate"
Cohesion: 0.07
Nodes (39): _is_contains_only_ast_node(), generate(), _learning_section(), load_report_token_cost(), _portable_root_label(), _safe_community_name(), _valid_score(), make_inputs() (+31 more)

### Community 92 - "test_opencode_plugin_refresh.py"
Cohesion: 0.06
Nodes (32): _opencode_plugin_is_v1_only(), _release_skill_lock(), _opencode_loads_current_plugin(), _refresh_v1_opencode_plugins(), pending(), _old_install(), _refresh_enabled(), test_a_config_with_comments_gets_the_hint_once() (+24 more)

### Community 93 - "test_language_overrides.py"
Cohesion: 0.06
Nodes (42): _load_graphifyrc(), load_graphifyrc(), _normalise_ext(), parse_language_value(), test_graphifyrc_parsing(), _counts(), _edges(), _no_overrides_leak() (+34 more)

### Community 94 - "test_mcp_ingest.py"
Cohesion: 0.08
Nodes (39): _add_edge(), _add_node(), _detect_package_from_args(), _emit_server(), extract_mcp_config(), is_mcp_config_path(), _make_id(), _strip_version() (+31 more)

### Community 95 - "detect_incremental"
Cohesion: 0.05
Nodes (28): detect_incremental(), _rewrite_manifest_keys_nfd(), test_detect_incremental_cross_subfolder_shared_manifest(), test_detect_incremental_exclusion_stable_across_runs(), test_detect_incremental_legacy_float_reextracts_on_backwards_mtime(), test_detect_incremental_legacy_float_skips_when_mtime_matches(), test_detect_incremental_portable_across_paths(), test_detect_incremental_propagates_follow_symlinks() (+20 more)

### Community 96 - "test_multigraph_diagnostics.py"
Cohesion: 0.09
Nodes (44): _canonical_edge(), _count_extra(), diagnose_extraction(), diagnose_file(), _edge_list(), _exact_signature(), format_diagnostic_json(), format_diagnostic_report() (+36 more)

### Community 97 - "test_export_control_characters.py"
Cohesion: 0.07
Nodes (34): _cap_filename(), _obsidian_safe_stem(), _strip_xml_illegal(), to_graphml(), _graphml_safe(), _parse_pom(), _graph(), _svg() (+26 more)

### Community 98 - "parametrize"
Cohesion: 0.04
Nodes (26): _is_rotating_prefix(), _pinned_python(), _extract_root_resolution(), _launcher_payload(), test_hooks_anchor_to_the_top_level_after_the_worktree_guard(), test_hooks_do_not_use_nohup(), test_hooks_honor_skip_env(), test_hooks_limit_windows_workers_by_default() (+18 more)

### Community 99 - "test_labeling.py"
Cohesion: 0.07
Nodes (34): _community_label_lines(), label_communities(), _run_batch(), _graph(), _many_communities(), _peak_tracker(), test_empty_communities_returns_placeholders(), test_generate_community_labels_degrades_on_error() (+26 more)

### Community 100 - "god_nodes"
Cohesion: 0.06
Nodes (28): god_nodes(), test_god_nodes_excludes_json_noise(), test_god_nodes_filter_is_case_insensitive(), _make_extraction(), test_ambiguous_edges_score_at_most_04(), test_extracted_edges_have_score_1(), test_inferred_edges_score_in_range(), test_report_inferred_tag_with_score() (+20 more)

### Community 101 - "set_language_overrides"
Cohesion: 0.06
Nodes (36): _lang_is_case_insensitive(), _names_own_builtin_base(), activate_language_overrides(), set_language_overrides(), reset_overrides(), test_declared_native_suffix_can_supply_an_additional_directory_index(), test_declared_package_initializer_is_not_a_namespace_package(), test_declared_packages_preserve_absolute_and_explicit_relative_import_scope() (+28 more)

### Community 102 - "ingest.py"
Cohesion: 0.07
Nodes (24): _detect_url_type(), _download_binary(), _fetch_arxiv(), _fetch_html(), _fetch_tweet(), _fetch_webpage(), _free_capture_path(), _host_is() (+16 more)

### Community 103 - "test_pascal_singleton_resolution.py"
Cohesion: 0.06
Nodes (24): _basename(), _corpus_path_matcher(), match(), _is_pascal(), _raw_path_of(), resolve_pascal_singleton_calls(), _unit_stem(), _calls() (+16 more)

### Community 104 - "reflect.py"
Cohesion: 0.07
Nodes (25): _build_id_label_maps(), build_learning_overlay(), _add(), _code_fingerprint(), _content_hash(), _decay(), _dedupe_by_question(), _doc_community() (+17 more)

### Community 105 - "test_reflect.py"
Cohesion: 0.09
Nodes (29): aggregate_lessons(), render_lessons_md(), _days_before(), _doc(), test_aggregate_counts_each_outcome(), test_community_grouping_uses_plurality_community(), test_contested_node_renders_once_under_contested(), test_corroboration_counts_distinct_docs_not_citations() (+21 more)

### Community 106 - "terse.py"
Cohesion: 0.11
Nodes (33): _basename(), _caller_rows(), cmd_callees(), cmd_callers(), walk(), cmd_chain(), cmd_def(), cmd_importers() (+25 more)

### Community 107 - "test_cobol_extractor.py"
Cohesion: 0.07
Nodes (28): _copybook(), _copybook_performs(), _edge_labels(), _go_to_edges(), _program(), test_cobol_data_copybook_is_still_read_as_data(), test_cobol_data_copybook_with_a_statement_lookalike_stays_data(), test_cobol_fixed_format_with_sequence_numbers() (+20 more)

### Community 108 - "test_devin.py"
Cohesion: 0.05
Nodes (26): _devin_install_user(), _rules_path(), _skill_path_project(), _skill_path_user(), test_devin_in_main_help_text(), test_devin_in_platform_config(), test_devin_install_project_creates_rules_file(), test_devin_install_project_creates_skill_file() (+18 more)

### Community 109 - "test_query_cli.py"
Cohesion: 0.07
Nodes (30): _capture_query_settings(), test_bad_project_settings_warn_once_and_discard_all_defaults(), test_explain_cli_lone_help_flag_prints_usage(), test_explain_cli_node_containing_help_text_still_runs(), test_graph_errors_precede_settings_loading(), test_query_cli_doc_demotion_flags(), test_query_cli_explicit_context_filter(), test_query_cli_heuristic_context_filter() (+22 more)

### Community 110 - "test_build_merge_hyperedges_and_prune.py"
Cohesion: 0.07
Nodes (26): _infer_merge_root(), _he_ids(), _seed_full_graph(), _seed_two_file_graph(), test_deleted_file_hyperedges_are_pruned(), test_deleted_file_member_is_pruned_from_surviving_hyperedges(), test_genuine_deletion_still_prunes(), test_graphify_root_marker_with_a_utf8_bom_still_resolves() (+18 more)

### Community 111 - "extract_rust"
Cohesion: 0.06
Nodes (29): extract_rust(), add_edge(), add_node(), emit_param_return_refs(), ensure_named_node(), file_item_nid(), impl_member_nid(), _scan_local_types() (+21 more)

### Community 112 - "time"
Cohesion: 0.08
Nodes (20): _GraphContextCache, _bench(), _build_random_graph(), _legacy_score_and_pick(), _legacy_traversal_count(), _load_real_graph(), main(), _optimized_score_and_pick() (+12 more)

### Community 113 - "test_lost_saved_semantic_nodes.py"
Cohesion: 0.10
Nodes (34): _doc_twin_remap(), _file_node_label_index(), _lost_saved_semantic_nodes(), test_file_mentions_do_not_rescan_all_file_nodes(), _ast(), _ast_file(), _mention(), _mixed_saved_graph() (+26 more)

### Community 114 - "hooks.py"
Cohesion: 0.06
Nodes (24): _builtin_hooks_dir(), _comparable_block(), _git_root(), _has_merge_attr(), _hooks_dir(), _hooks_path_allowed(), _install_hook(), _is_within() (+16 more)

### Community 115 - "_extract_with_adaptive_retry"
Cohesion: 0.06
Nodes (31): _chunk_partial_files(), _run_one(), _extract_with_adaptive_retry(), _merge_two(), _mark_partial(), _merged_partial_files(), _partial_source_files(), _ok() (+23 more)

### Community 116 - "test_solidity_extractor.py"
Cohesion: 0.11
Nodes (39): _calls_by_line(), _calls_to(), _edge_labels(), _function_calls(), test_solidity_call_on_a_type_conversion_binds_through_the_base_contract(), test_solidity_call_on_a_typed_parameter_local_or_return_variable_binds(), test_solidity_call_on_a_typed_state_variable_binds_the_interface_method(), test_solidity_contract_members_and_calls_are_extracted() (+31 more)

### Community 117 - "test_unverified_semantic_shrink.py"
Cohesion: 0.08
Nodes (25): _resolve_prompt_fp(), _ast_node(), _boot_corpus(), _cache_entry(), _clear_partial_flag(), _doc_result(), _mock_extract(), _run_cli() (+17 more)

### Community 118 - "test_cross_repo_member_calls.py"
Cohesion: 0.21
Nodes (42): link_cross_repo_member_calls(), _added_calls(), _caller(), _declaration(), _graph(), _method(), _overload(), _overload_graph() (+34 more)

### Community 119 - "_edges_with_relation"
Cohesion: 0.05
Nodes (38): _calls(), _edges_with_relation(), test_cl_custom_definer_in_call_graph(), test_cl_emits_calls(), test_cpp_import_edges_have_import_context(), test_cuda_host_call_edges(), test_dm_ambiguous_member_call_left_unresolved(), test_dm_call_edges_have_call_context() (+30 more)

### Community 120 - "test_go_qualified_resolution.py"
Cohesion: 0.09
Nodes (25): _by_label(), _case_only_sibling_corpus(), _extract(), _gin_corpus(), _ids(), _owners(), test_case_only_sibling_all_exported_are_both_extracted(), test_case_only_sibling_does_not_bind_to_another_package() (+17 more)

### Community 121 - "file_hash"
Cohesion: 0.06
Nodes (25): file_hash(), stash_preread_bytes(), take_preread_bytes(), test_ast_cache_schema_rejects_same_version_legacy_collision(), test_cached_files_includes_deep_namespace(), test_file_hash_changes(), test_file_hash_consistent(), test_legacy_unversioned_ast_entries_not_served() (+17 more)

### Community 122 - "test_indirect_dispatch.py"
Cohesion: 0.10
Nodes (33): _build(), _extract(), _extract_dir(), _extract_js_dir(), _rels(), test_affected_includes_indirect_callers(), test_class_ref_is_not_indirect_call(), test_cross_file_affected_includes_importing_dispatcher() (+25 more)

### Community 123 - "extract_solidity"
Cohesion: 0.09
Nodes (28): _callable_signature(), _callee_text(), _collision_groups(), _element_type(), extract_solidity(), add_edge(), add_member(), add_node() (+20 more)

### Community 124 - "install"
Cohesion: 0.12
Nodes (30): install(), _skill_registration(), uninstall_all(), test_gemini_install_writes_gemini_md_without_newline_translation(), test_register_always_on_block_writes_without_newline_translation(), _tracking_write_text(), test_uninstall_all_removes_the_global_opencode_plugin(), _claude_md() (+22 more)

### Community 125 - "test_manifest_ingest.py"
Cohesion: 0.09
Nodes (30): _coerce_deps(), extract_package_manifest(), _load_toml_module(), _parse_apm(), _parse_cargo(), _parse_pyproject(), _pep508_name(), _pkg_nodes() (+22 more)

### Community 126 - "finalize_raw_graph_endpoints"
Cohesion: 0.08
Nodes (24): finalize_raw_graph_endpoints(), _is_std_angle_include(), test_class_segment_less_method_alias_still_resolves_a_qualified_method(), _extraction(), _run(), _shape(), _stub(), test_carried_stub_without_an_alias_is_kept() (+16 more)

### Community 127 - "extract_php"
Cohesion: 0.06
Nodes (29): extract_php(), _php_blank_unparsed_casts(), _php_mask_to_script_blocks(), test_php_config_helper_target_matches_first_segment(), test_php_constructor_property_promotion_contexts(), test_php_container_bind_links_contract_to_implementation(), test_php_enum_cases_have_case_of_edge(), test_php_event_listener_links_event_to_listener() (+21 more)

### Community 128 - "test_terraform.py"
Cohesion: 0.09
Nodes (29): _redact_value(), _labels(), _rel_pairs(), test_a_local_named_provider_is_not_misread_as_a_provider_reference(), test_aliased_providers_of_the_same_type_get_distinct_nodes(), test_bare_provider_reference_resolves_to_the_unaliased_block(), test_cross_file_references_resolve_after_merge(), test_depends_on_edge() (+21 more)

### Community 129 - "test_update_no_change_gate.py"
Cohesion: 0.11
Nodes (27): _inputs_unchanged(), _scan_digest(), _write_build_state(), built(), _corpus(), _snapshot(), _spy_extract(), test_a_rebuild_that_never_finishes_its_outputs_is_not_skipped_next_run() (+19 more)

### Community 130 - "test_extract_twice_failing_file_carries_error_marker"
Cohesion: 0.05
Nodes (9): test_extract_bpp_fallback_skips_already_completed_files(), test_extract_falls_back_to_sequential_when_parallel_returns_false(), fake_parallel(), wrapped_sequential(), test_extract_falls_back_when_worker_future_breaks_pool(), test_extract_legitimately_empty_result_keeps_no_error_marker(), test_extract_parallel_retries_failed_future_sequentially(), test_extract_skips_pool_up_front_on_unusable_main() (+1 more)

### Community 131 - "test_install_references.py"
Cohesion: 0.06
Nodes (20): _build_wheel_names(), _first_unbuilt_progressive_host(), _install(), test_amp_user_install_carries_references(), test_built_wheel_ships_the_full_skill_payload(), test_check_skill_version_ignores_permission_error(), test_check_skill_version_warns_on_missing_references(), test_claude_install_ships_lean_core_and_references() (+12 more)

### Community 132 - "test_kotlin_grammar.py"
Cohesion: 0.13
Nodes (32): _edges(), _extract(), _find(), test_kotlin_aliased_import_resolves_to_original_symbol(), test_kotlin_annotated_explicit_type_property_still_references(), test_kotlin_annotated_inferred_property_keeps_the_file(), test_kotlin_annotation_builtin_class_literal_is_filtered(), test_kotlin_annotation_class_literal() (+24 more)

### Community 133 - "test_stat_index_portability.py"
Cohesion: 0.08
Nodes (21): _flush_stat_index(), _dirty(), _fresh_index(), test_a_corpus_deleted_mid_run_stays_deleted(), test_a_redirected_cache_root_that_vanished_is_not_recreated(), test_the_index_is_still_written_for_a_live_run(), _count_read_bytes(), _fail_compute() (+13 more)

### Community 134 - "extract_scala"
Cohesion: 0.07
Nodes (34): extract_scala(), _node_by_label(), _normalize_symbol_label(), test_java_annotation_references_are_not_duplicated(), test_scala_constructor_parameter_field_context(), test_scala_enum_definition_cases_and_methods(), test_scala_finds_class(), test_scala_finds_methods() (+26 more)

### Community 136 - "raw/analyze.py"
Cohesion: 0.08
Nodes (19): test_partition_passes_canonical_weighted_edges_to_native_leiden(), leiden(), _cross_community_surprises(), _cross_file_surprises(), _file_category(), god_nodes(), graph_diff(), _is_concept_node() (+11 more)

### Community 137 - "HttpClient"
Cohesion: 0.07
Nodes (23): AuthedHttpClient, token_, main(), Connection, resource, HttpClient, main(), main() (+15 more)

### Community 138 - "test_pascal.py"
Cohesion: 0.09
Nodes (29): extract_lazarus_package(), extract_delphi_form(), _labels(), _relations(), test_dfm_binary_returns_empty_not_crash(), test_dfm_contains_edges_form_hierarchy(), test_dfm_event_edges_have_event_context(), test_dfm_finds_component_classes() (+21 more)

### Community 139 - "_rewire_unique_stub_nodes"
Cohesion: 0.07
Nodes (27): _is_top_level_function_definition(), _node_label_key(), _rewire_unique_stub_nodes(), crate_of(), _cross_language_candidate(), _declared_external_modules(), in_stub_crate(), keep() (+19 more)

### Community 140 - "test_rust_self_member_calls.py"
Cohesion: 0.10
Nodes (19): _resolve_rust_self_member_calls(), _calls(), _find(), test_generic_self_call_counts_collapsed_same_file_declarations(), test_generic_self_call_does_not_cross_unrelated_same_named_families(), test_generic_self_call_invalidates_markerless_ast_cache(), test_generic_self_call_resolves_across_alpha_renamed_impls(), test_generic_self_call_without_a_declaration_fails_closed() (+11 more)

### Community 141 - "test_slice_checkpoint_completeness.py"
Cohesion: 0.11
Nodes (26): _looks_like_context_exceeded(), _looks_like_timeout(), test_looks_like_context_exceeded_ignores_unrelated_errors(), test_looks_like_context_exceeded_matches_common_messages(), test_looks_like_timeout_ignores_unrelated_errors(), test_looks_like_timeout_matches_concrete_classes(), _big_doc(), _endpoint() (+18 more)

### Community 142 - "test_transcribe.py"
Cohesion: 0.07
Nodes (19): build_whisper_prompt(), download_audio(), _get_whisper(), _get_yt_dlp(), is_url(), _model_name(), transcribe(), transcribe_all() (+11 more)

### Community 143 - "tempfile"
Cohesion: 0.08
Nodes (29): test_to_json_defaults_missing_confidence_score(), _extract_source(), test_tuple_element_names_are_not_type_references(), test_user_defined_tuple_element_types_are_still_referenced(), _alias_extraction(), _make_report(), test_build_canonical_nodes_wins_over_alias(), test_build_dedups_alias_members_preserving_order() (+21 more)

### Community 144 - "test_explain_cli.py"
Cohesion: 0.09
Nodes (25): _run(), _run_expect_exit(), test_callee_shows_callers_as_inbound(), test_caller_shows_callee_as_outbound(), test_explain_ambiguous_answer_does_not_depend_on_node_order(), test_explain_ambiguous_label_lists_every_candidate(), test_explain_connection_shows_call_site_line(), test_explain_double_colon_label_not_hijacked_by_a_coincidental_path_match() (+17 more)

### Community 145 - "test_python_underscore_resolution.py"
Cohesion: 0.12
Nodes (22): _labels_to_ids(), _rationale_free_nodes(), test_call_edge_resolves_to_the_salted_private_method(), test_class_and_class_case_collision_both_extracted(), test_class_and_function_case_collision_both_extracted(), test_class_and_function_case_collision_is_order_independent(), test_class_underscore_collision_public_class_keeps_plain_id(), test_collision_in_one_class_does_not_salt_unrelated_class() (+14 more)

### Community 146 - "test_terse_commands.py"
Cohesion: 0.09
Nodes (35): _outline(), _outline_graph(), run(), test_callees(), test_callees_class_method(), test_callers_ambiguous_fails_closed(), test_callers_depth_groups_children_under_their_own_caller(), test_callers_depth_indents() (+27 more)

### Community 147 - "_markdown_reconcile_fixture"
Cohesion: 0.09
Nodes (21): _ast_reference(), _markdown_reconcile_fixture(), _semantic_doc(), test_markdown_reconcile_code_only_update_keeps_links(), test_markdown_reconcile_distinguishes_same_basename_paths(), test_markdown_reconcile_does_not_resurrect_a_deleted_target(), test_markdown_reconcile_does_not_suffix_match_top_level_target(), test_markdown_reconcile_does_not_suffix_match_unresolved_target() (+13 more)

### Community 148 - "test_pg_introspect.py"
Cohesion: 0.08
Nodes (15): introspect_postgres(), _quote_ident(), _make_mock_psycopg(), _pg_viewdef_nested_joins(), _q(), test_pg_introspect_composite_fk(), test_pg_introspect_connection_error(), test_pg_introspect_fk_edges_survive_unparseable_function_stubs() (+7 more)

### Community 149 - "ingest_scip_json"
Cohesion: 0.05
Nodes (20): ingest_scip_json(), test_ambiguous_duplicate_target_across_docs_creates_stub(), test_documentation_with_non_string_entries_is_ignored(), test_ingest_default_source_file_is_empty_string(), test_ingest_dict_without_documents_key(), test_ingest_document_with_symbols_not_a_list(), test_ingest_many_symbols(), test_ingest_node_id_differs_by_source_file() (+12 more)

### Community 150 - "test_code_only_scope_4923.py"
Cohesion: 0.11
Nodes (29): _current_build_state(), _extractor_epoch(), _cfg(), code_only_repo(), _corpus(), _doc_nodes(), _docs(), _extract_code_only() (+21 more)

### Community 151 - "test_c_include_resolution.py"
Cohesion: 0.10
Nodes (19): _real(), test_angle_bracket_system_includes_not_bound_locally(), test_angle_include_with_directory_resolves_to_corpus_header(), test_angle_include_without_directory_is_not_path_resolved(), test_angle_standard_header_not_bound_to_same_named_project_file(), test_cache_consistency_when_header_added_and_removed(), test_case_insensitive_fallback_when_no_exact_match(), test_collision_disambiguated_header_and_c_source() (+11 more)

### Community 152 - "extract_pdf_text"
Cohesion: 0.08
Nodes (20): extract_pdf_text(), _file_within_size_cap(), _zip_within_caps(), test_converters_return_empty_for_bomb(), test_file_within_size_cap(), test_legit_multi_member_passes_streaming(), test_legit_zip_passes(), test_non_zip_rejected() (+12 more)

### Community 153 - "_shortest_path_text"
Cohesion: 0.09
Nodes (24): _path_confidence_line(), _shortest_path_text(), _e(), _hub_vs_real_graph(), _node(), _report_graph(), test_all_extracted_without_scores_names_first_hop(), test_both_routes_through_hubs_still_resolves() (+16 more)

### Community 154 - "_emitted_hook_run"
Cohesion: 0.11
Nodes (23): _changed_dump(), _emitted_hook_run(), _git(), _head(), _repo_with_code_commits(), _repo_with_graph_only_commit(), _stub_python(), test_checkout_hook_rebuilds_when_graphify_out_is_renamed() (+15 more)

### Community 155 - "test_rust_use_trees.py"
Cohesion: 0.14
Nodes (26): _build(), _decl(), _edges(), _extract(), _imports(), _parity(), test_a_cache_entry_from_before_child_mod_names_is_not_served(), test_a_cache_entry_from_before_the_bindings_is_not_served() (+18 more)

### Community 156 - "skipif"
Cohesion: 0.06
Nodes (16): _rebuild_lock_holder_for_test(), _run_watch_with_fake_observer(), test_installed_watchdog_observer_declares_event_filter(), test_rebuild_code_deleted_cwd_uses_graphify_repo_root(), test_rebuild_code_deleted_cwd_without_repo_root_returns_false(), test_rebuild_code_incremental_rename_preserves_symlink_source_path(), test_rebuild_code_prunes_deleted_file_nodes(), test_rebuild_lock_unlink_does_not_let_a_third_caller_in_while_a_waiter_holds() (+8 more)

### Community 157 - "test_tree_html.py"
Cohesion: 0.12
Nodes (27): build_tree(), _common_root(), _by_name(), _graph(), _merged_graph(), test_build_tree_accepts_src_and_file_aliases(), test_build_tree_caps_directories_with_full_hidden_totals(), test_build_tree_caps_merged_repo_and_untagged_directories() (+19 more)

### Community 158 - "test_src_layout_import_resolution.py"
Cohesion: 0.07
Nodes (18): _calls(), _import_edges(), test_ambiguous_absolute_from_import_does_not_bind_symbols_or_calls(), test_ambiguous_import_placeholder_id_is_independent_of_checkout_path(), placeholders(), test_ambiguous_namespace_submodule_does_not_bind_calls(), test_ambiguous_package_alias_is_not_repointed(), test_ambiguous_star_import_does_not_bind_calls() (+10 more)

### Community 159 - "test_type_only_import_cycles.py"
Cohesion: 0.10
Nodes (23): _cycles(), _extract(), _module_edges(), _names(), _stamped_by_line(), test_a_cycle_with_one_type_only_leg_is_not_a_cycle(), test_a_default_binding_named_type_is_a_runtime_import(), test_a_mixed_specifier_list_stays_a_runtime_edge() (+15 more)

### Community 160 - "Response"
Cohesion: 0.10
Nodes (4): AsyncClient, BaseClient, Client, Response

### Community 161 - "liquid.py"
Cohesion: 0.08
Nodes (18): _blank_pseudos(), css_selector_id(), css_selectors(), _add_js_symbols(), _css_class_index(), add(), extract_liquid(), _find_end_tag() (+10 more)

### Community 162 - "test_minhash.py"
Cohesion: 0.11
Nodes (20): _make_minhash(), _shingles(), _lsh_integrate(), _mh_coeffs(), MinHash, MinHashLSH, _optimal_lsh_params(), test_shingles_produces_trigrams() (+12 more)

### Community 163 - "test_csharp_verbatim_interpolation.py"
Cohesion: 0.09
Nodes (20): _blank_csharp_preprocessor(), blank(), close(), keep(), _csharp_branch_balanced(), _csharp_branch_member_sigs(), _csharp_broken_escape_offsets(), _csharp_string_opener() (+12 more)

### Community 164 - "test_terraform_modules.py"
Cohesion: 0.15
Nodes (29): prepare_terraform(), _assert_integrity(), _assert_outside_preparation(), _extract(), _module_edges(), _node(), test_cache_recomputes_topology_and_ids_are_portable(), test_copied_ast_cache_preserves_module_topology() (+21 more)

### Community 165 - "_estimate_file_tokens"
Cohesion: 0.08
Nodes (17): _estimate_file_tokens(), _get_tokenizer(), test_estimate_file_tokens_falls_back_to_chars_when_no_tokenizer(), test_estimate_file_tokens_handles_tiktoken_special_token(), test_estimate_file_tokens_uses_tiktoken_when_available(), _actual_tokens(), _make_pdf(), pdfs() (+9 more)

### Community 166 - "test_sql_tsql_procedures.py"
Cohesion: 0.11
Nodes (32): _extract_project(), _name(), _raw_labels(), test_bracketed_and_plain_names_resolve_to_the_defined_table(), test_cte_inside_a_procedure_is_not_a_table(), test_cte_target_is_not_a_write(), test_delete_from_does_not_read_its_own_target(), test_delete_from_is_a_write_not_a_read() (+24 more)

### Community 167 - "test_alias_folding.py"
Cohesion: 0.08
Nodes (23): _fold_confidence(), _fold_edge_aliases(), _fold_node_aliases(), _repair_extraction_field_types(), test_build_from_json_normalizes_drifted_confidence_without_warning(), test_build_from_json_normalizes_node_confidence(), test_build_from_json_normalizes_without_validation_warnings(), test_edge_relation_wins_over_relationship() (+15 more)

### Community 168 - "_reconcile_existing_graph"
Cohesion: 0.07
Nodes (21): _has_independent_semantic_evidence(), _is_file_node(), _is_remote_source(), _reconcile_existing_graph(), _edge_evicted(), _referenced_unscanned(), _reverse_leg_evicted(), _reconcile_markdown_links() (+13 more)

### Community 169 - "resolve_interface_dispatch"
Cohesion: 0.09
Nodes (12): _is_go_interface(), resolve_go_interface_dispatch(), required(), declared_in(), _dispatch_confidence(), _implementing_pairs(), method_label(), _overload_pairs() (+4 more)

### Community 170 - "_file_stem"
Cohesion: 0.06
Nodes (23): _kw_id(), _file_stem(), test_extract_bash_skip_builtins_in_calls(), _md_extract(), test_cpp_string_tests_punctuation_only_names_stay_distinct(), test_markdown_frontmatter_lands_on_page_node(), test_markdown_heading_id_is_stable_regardless_of_frontmatter(), test_markdown_horizontal_rule_is_not_frontmatter() (+15 more)

### Community 171 - "_load_graph"
Cohesion: 0.10
Nodes (24): _load_graph(), _traversal_view(), _fresh(), test_cached_shortest_path_answers_like_a_fresh_one(), test_cached_view_answers_like_a_fresh_one_in_any_order(), test_path_search_graphs_are_built_once_per_direction(), test_reloaded_graph_gets_its_own_path_graph(), test_reloaded_graph_gets_its_own_view() (+16 more)

### Community 172 - "test_csharp_object_creation.py"
Cohesion: 0.15
Nodes (33): _ctor(), _extract(), _find(), test_ambiguous_type_name_produces_no_edge(), test_argument_position_links_to_constructed_type(), test_base_initializer_links_the_base_constructor_in_another_file(), test_base_initializer_with_an_out_of_corpus_base_gives_no_edge(), test_construction_inside_a_same_named_method_is_no_self_loop() (+25 more)

### Community 173 - "test_go_receiver_member_calls.py"
Cohesion: 0.14
Nodes (33): _calls(), _greet_edge(), _greet_targets(), test_a_chain_not_rooted_at_the_methods_receiver_resolves_to_nothing(), test_a_composite_literal_binding_types_the_receiver(), test_a_constructor_return_resolves_to_nothing(), test_a_package_qualified_type_resolves_to_nothing(), test_a_parameter_binds_only_inside_its_own_function() (+25 more)

### Community 174 - "test_scip_ingest.py"
Cohesion: 0.06
Nodes (17): test_document_entry_non_dict_is_skipped(), test_duplicate_local_symbol_resolves_to_same_document(), test_duplicate_same_document_definition_does_not_create_false_ambiguity(), test_ingest_document_without_language_defaults_to_function_param(), test_ingest_documents_not_a_list_is_skipped(), test_ingest_empty_doc_returns_empty_lists(), test_ingest_node_metadata_control_chars_stripped(), test_ingest_node_metadata_html_escaped() (+9 more)

### Community 175 - "write_callflow_html"
Cohesion: 0.08
Nodes (17): build_section_node_map(), CallflowOptions, classify_edges(), detect_lang(), html_comment_text(), infer_project_name(), load_labels(), load_report() (+9 more)

### Community 176 - "introspect_cargo"
Cohesion: 0.12
Nodes (19): introspect_cargo(), test_cargo_discovery_resolves_inherited_workspace_dependencies_from_manifest_dir(), test_cargo_inherited_dependency_can_target_root_package(), test_cargo_inherited_dependency_requires_matching_local_path(), test_cargo_inherited_rename_uses_workspace_dependency_identity(), test_cargo_introspect_degenerate_manifests_return_empty_or_skip_bad_deps(), test_cargo_introspect_discovers_a_manifest_in_a_subdirectory(), test_cargo_introspect_discovery_does_not_search_past_the_depth_cap() (+11 more)

### Community 177 - "test_compact_graph_json.py"
Cohesion: 0.11
Nodes (21): _prune_graph_json_sources(), backup_if_protected(), _assert_one_line(), _corpus(), _graph_file(), _node(), _run(), test_extract_no_cluster_output_is_one_line() (+13 more)

### Community 178 - "test_cpp_conditional_initializers.py"
Cohesion: 0.12
Nodes (25): _cpp_conditional_groups(), _stamp_cpp_condition_provenance(), _coverage(), _extract(), test_alternatives_are_parsed_separately_and_keep_call_provenance(), test_argument_conditionals_recover_calls_without_flattening(), test_branch_view_limit_fails_before_trying_variants(), test_comments_strings_and_raw_strings_do_not_create_directives() (+17 more)

### Community 179 - "test_php_member_call_gaps.py"
Cohesion: 0.11
Nodes (24): _resolve_php_member_calls(), declared_from(), provided_by(), _calls(), _extract(), _node(), _owner_of(), _repeat_sites() (+16 more)

### Community 180 - "extract_json"
Cohesion: 0.15
Nodes (27): extract_json(), add_edge(), add_node(), _key_text(), paths_base(), _val_node(), walk_object(), _is_config_json() (+19 more)

### Community 181 - "test_uninstall_purge_safety.py"
Cohesion: 0.10
Nodes (23): _unsafe_purge_reason(), _out_from_env(), _assert_project_intact(), _assert_refused(), env(), _purge_with_env(), test_absolute_graphify_out_is_kept(), test_blank_graphify_out_falls_back_to_default() (+15 more)

### Community 182 - "test_query_induced_edges.py"
Cohesion: 0.13
Nodes (21): _bfs(), _complete_induced_edges_indexed(), _degree_data(), _dfs(), _traversal_index(), _add(), _induced(), _link() (+13 more)

### Community 183 - "_check_shrink"
Cohesion: 0.07
Nodes (17): _check_shrink(), _accounted(), _masked_semantic_loss(), _shrink_payload(), test_check_shrink_allows_deleted_code_file_when_semantic_ids_remain(), test_check_shrink_allows_explicit_deletions(), test_check_shrink_allows_force_override(), test_check_shrink_allows_growth() (+9 more)

### Community 184 - "test_theme_gate.py"
Cohesion: 0.18
Nodes (26): _a_theme(), _d_theme(), _edge(), _file_node(), _graph(), _measure(), test_category_a_call_to_a_missing_file_needs_an_unresolved_node_with_the_expected_path(), test_category_a_counts_also_seen_line_and_ignores_dynamic_and_commented_calls() (+18 more)

### Community 185 - "client.py"
Cohesion: 0.09
Nodes (8): Auth, BasicAuth, BearerAuth, DigestAuth, NetRCAuth, Limits, Timeout, Request

### Community 186 - "_unreported_fixture"
Cohesion: 0.08
Nodes (17): drop_unreported_chunk_sources(), from_unread(), full(), key(), _step_body(), _substituted(), test_a_partly_read_file_is_cached_as_a_miss_so_the_next_update_retries_it(), test_an_unreported_file_is_retried_instead_of_cached_as_complete() (+9 more)

### Community 187 - "test_hook_compact.py"
Cohesion: 0.15
Nodes (25): _claude_sessionstart_hooks(), _install_claude_hook(), _uninstall_claude_hook(), _env(), _guard(), _kind(), _markers(), _ours() (+17 more)

### Community 188 - "test_cpp_alias_member_resolution.py"
Cohesion: 0.17
Nodes (31): _calls(), _extract(), test_a_conditional_alias_hides_an_outer_alias_without_becoming_configured(), test_a_conventional_header_guard_allows_an_alias(), test_a_later_class_alias_blocks_an_outer_alias_in_an_inline_body(), test_a_named_struct_typedef_is_still_a_receiver_type(), test_a_qualified_prefix_blocks_fallback_to_an_outer_namespace(), test_a_shadowed_std_namespace_is_not_a_standard_pointer_wrapper() (+23 more)

### Community 189 - "test_incremental.py"
Cohesion: 0.09
Nodes (16): _edges(), _make_docs_corpus(), _run(), test_extract_no_cluster_incremental_changed_file_preserves_unchanged_files(), test_extract_no_cluster_incremental_code_only_preserves_doc_nodes(), test_extract_no_cluster_incremental_noop_preserves_existing_graph(), test_incremental_md_reference_target_canonicalizes(), test_incremental_mode_detected_via_manifest() (+8 more)

### Community 190 - "test_js_dynamic_imports.py"
Cohesion: 0.12
Nodes (18): _edges_to(), test_ast_captured_dynamic_import_still_gets_a_file_level_edge(), test_declared_npm_dependency_keeps_its_import_edge(), test_doubly_nested_dynamic_import_edges(), test_identifier_ending_in_import_is_not_matched(), test_line_commented_dynamic_import_is_not_matched(), test_module_scope_dynamic_import_edges(), test_module_scope_dynamic_import_is_still_one_fact() (+10 more)

### Community 191 - "test_python_import_resolution.py"
Cohesion: 0.19
Nodes (28): _has_edge(), _missing_import_targets(), _node_id(), test_absolute_from_import_keeps_namespace_package_submodule_edge(), test_absolute_import_does_not_resolve_above_scan_root(), test_absolute_package_import_targets_package_init(), test_external_module_fallback_rejects_from_only_import(), test_external_module_fallback_rejects_receiver_shadow() (+20 more)

### Community 192 - "_llm_tiebreak"
Cohesion: 0.07
Nodes (17): _content_token_swap(), _crossfile_fileanchored_blocked(), _crossfile_join(), _crossfile_union(), _get_prot(), _union_with_prot(), _is_variant_pair(), _llm_tiebreak() (+9 more)

### Community 193 - "test_graphdb_push_indexes.py"
Cohesion: 0.11
Nodes (16): _distinct_node_labels(), push_to_falkordb(), push_to_neo4j(), _safe_label(), _safe_rel(), _null_attr_graph(), test_distinct_node_labels_handles_none_file_type(), test_push_handles_empty_string_file_type_and_relation() (+8 more)

### Community 194 - "extract_ejs"
Cohesion: 0.11
Nodes (16): _ejs_mask_non_script(), extract_ejs(), _edges(), _labels(), test_extract_ejs_comment_and_escape_tags_are_not_code(), test_extract_ejs_dynamic_import_in_scriptlet(), test_extract_ejs_end_to_end_links_partial_file_node(), test_extract_ejs_include_resolves_to_the_real_partial() (+8 more)

### Community 195 - "reflect"
Cohesion: 0.10
Nodes (16): load_learning_overlay(), reflect(), test_learning_overlay_ignores_non_object_root(), test_learning_overlay_keeps_valid_entries_beside_malformed_source(), _overlay_corpus(), _overlay_graph(), test_ambiguous_or_unresolved_citation_is_skipped(), test_flat_layout_does_not_match_same_named_file_one_dir_up() (+8 more)

### Community 196 - "test_symbol_resolution.py"
Cohesion: 0.10
Nodes (19): build_label_index(), build_python_symbol_index(), node_is_resolvable_symbol(), normalise_callable_label(), resolve_cross_file_raw_calls(), test_build_label_index_collects_unique_symbols(), test_build_label_index_excludes_non_code_nodes(), test_build_python_symbol_index_uses_module_stem_and_label() (+11 more)

### Community 197 - "test_csharp_qualified_receiver_calls.py"
Cohesion: 0.22
Nodes (28): _caller(), _extract(), _mixer(), _node(), _run_targets(), test_alias_qualified_receiver_resolves(), test_callers_own_nested_type_named_like_the_head_gives_no_edge(), test_file_scoped_namespace_caller_resolves() (+20 more)

### Community 198 - "skipif"
Cohesion: 0.09
Nodes (16): _assert_harness_can_reject(), _broken_uv_machine(), _detect_run(), _extract_case_pattern(), _sh_single_quote(), _shell_verdict(), test_file_path_allowlist_accepts_windows_backslash_path(), test_python_detect_allowlists_still_reject_shell_metacharacters() (+8 more)

### Community 199 - "test_java_interface_dispatch.py"
Cohesion: 0.14
Nodes (29): _extract(), _find(), _fixture_files(), _reachable(), _sends(), test_a_constructor_named_like_the_interface_method_is_not_a_target(), test_a_csharp_implementer_of_a_java_interface_is_not_linked(), test_a_csharp_pair_is_untouched_by_the_java_pass() (+21 more)

### Community 200 - "_theme"
Cohesion: 0.09
Nodes (29): _ce_edges(), _class_edges(), test_asset_edges_survive_the_build_when_siblings_share_a_stem(), test_class_index_recomputes_when_a_file_is_swapped_or_keeps_an_old_mtime(), test_css_class_defined_in_a_stylesheet_block_of_another_liquid_file(), test_css_class_defined_in_two_files_links_to_both(), test_css_class_in_comment_schema_and_data_attribute_makes_nothing(), test_css_class_multiline_attribute_with_quotes_inside_a_liquid_tag() (+21 more)

### Community 201 - "DataProcessor"
Cohesion: 0.10
Nodes (15): Foundation, CacheManager, createProcessor(), NetworkError, connectionFailed, failed, timeout, unauthorized (+7 more)

### Community 202 - "test_docx_to_markdown.py"
Cohesion: 0.09
Nodes (20): count_words(), _docx_blocks(), _docx_cell_markdown(), _docx_children(), _docx_inside(), _docx_paragraph_text(), docx_to_markdown(), test_count_words_does_not_read_binary_media() (+12 more)

### Community 203 - "with"
Cohesion: 0.09
Nodes (31): jobs, pi-guard, security-scan, skillgen-check, test, python-version, name, on (+23 more)

### Community 204 - "test_csharp_contextual_keyword_names.py"
Cohesion: 0.11
Nodes (17): _escape_csharp_contextual_names(), _calls(), _changed_lines(), _extract(), _has_error(), _methods(), test_declaration_and_uses_share_one_spelling(), test_each_word_in_a_form_the_grammar_rejects() (+9 more)

### Community 205 - "test_indirect_call_block_scoped_shadow.py"
Cohesion: 0.10
Nodes (17): _normalize_ts_export_type_star(), _extract_js_dir(), _indirect(), test_block_scoped_const_does_not_shadow_a_reference_outside_the_block(), test_c_style_for_let_still_shadows_a_reference_inside_its_own_loop(), test_for_of_binding_does_not_shadow_a_closure_that_outlives_the_loop(), test_for_of_binding_does_not_shadow_a_reference_after_the_loop(), test_for_of_binding_still_shadows_a_reference_inside_its_own_loop() (+9 more)

### Community 206 - "_StoredSourcePaths"
Cohesion: 0.12
Nodes (10): _incremental_partners(), _StoredSourcePaths, _build(), _partner_finder(), find(), names(), _path_work(), test_partner_path_work_scales_with_files_not_nodes() (+2 more)

### Community 207 - "_rebuild_lock"
Cohesion: 0.08
Nodes (17): _rebuild_lock(), _win_try_lock(), _bounded_sleep(), test_rebuild_code_empty_change_set_does_not_claim_queued(), test_rebuild_code_full_request_queues_marker_on_contention(), test_rebuild_code_queues_on_lock_contention(), test_rebuild_lock_blocking_does_not_spin_when_filesystem_cannot_lock(), test_rebuild_lock_blocking_still_waits_while_msvcrt_lock_is_contended() (+9 more)

### Community 209 - "_vault_extract"
Cohesion: 0.09
Nodes (16): test_markdown_dotted_link_without_note_stays_skipped(), test_markdown_dotted_wikilink_literal_file_keeps_precedence(), test_markdown_inline_link_keeps_relative_semantics(), test_markdown_link_destination_with_spaces(), test_markdown_link_forms_keep_their_existing_targets(), test_markdown_wikilink_dotted_note_name(), test_markdown_wikilink_fallback_path_qualified(), test_markdown_wikilink_fallback_root_wins() (+8 more)

### Community 210 - "test_rust_crate_use_scope.py"
Cohesion: 0.17
Nodes (27): _crate(), _edges_between(), _imports_between(), _run(), test_a_crate_less_binding_is_flagged_inferred_not_extracted(), test_a_crate_restricted_reexport_does_not_leak_out_of_its_crate(), test_a_crate_use_ignores_another_crates_test_module_import(), test_a_crate_use_with_no_match_in_its_crate_stays_unbound() (+19 more)

### Community 211 - "extract_svelte"
Cohesion: 0.13
Nodes (15): extract_svelte(), _import_targets(), _labels(), test_extract_svelte_comment_after_unterminated_statement(), test_extract_svelte_dynamic_import_in_template(), test_extract_svelte_lang_ts_parses_type_syntax(), test_extract_svelte_line_comment_does_not_swallow_next_script(), test_extract_svelte_markup_only_component_does_not_crash() (+7 more)

### Community 212 - "test_louvain_exact.py"
Cohesion: 0.12
Nodes (17): _aggregate(), _degrees(), louvain_communities(), _modularity(), _nx_matches_port(), _nx_version_tuple(), _one_level(), _singleton_modularity() (+9 more)

### Community 213 - "test_querylog.py"
Cohesion: 0.12
Nodes (25): _log_path(), log_query(), _log_responses(), nodes_from_result(), _clear_log_env(), test_disable_env(), test_disable_env_true(), test_explicit_nodes_returned_takes_precedence() (+17 more)

### Community 214 - "test_affected_overrides.py"
Cohesion: 0.17
Nodes (21): _extract_graph(), _graph(), _hits(), _node(), test_a_generic_supertype_override_keeps_its_caller(), test_a_primitive_overload_is_not_an_override_of_a_reference_one(), test_a_variadic_overrides_the_array_form_but_not_the_empty_one(), test_affected_indexes_base_members_once_per_walk() (+13 more)

### Community 215 - "test_extract_code_only_cli.py"
Cohesion: 0.10
Nodes (16): _mixed_repo(), _run(), _run_relative_out(), test_code_only_force_preserves_existing_semantic_layer(), test_code_only_force_prunes_removed_semantic_files(), test_code_only_force_rescan_re_resolves_tsconfig_paths_and_preserves_semantics(), test_code_only_succeeds_without_key(), test_exclude_setting_persists_across_flagless_extract() (+8 more)

### Community 216 - "test_hooks_rewrite.py"
Cohesion: 0.21
Nodes (16): _built_repo(), repo(), Repo, _settle(), test_abandoned_range_pick_does_not_silence_later_commits(), test_amend_rebuilds_exactly_once(), test_conflicted_rebase_continues_and_rebuilds_once(), test_control_plain_commit_rebuilds_once() (+8 more)

### Community 217 - "exceptions.py"
Cohesion: 0.09
Nodes (15): CloseError, ConnectTimeout, DecodingError, NetworkError, PoolTimeout, ProtocolError, ProxyError, ReadError (+7 more)

### Community 218 - "test_obsidian_vault_migration.py"
Cohesion: 0.12
Nodes (19): _adopt_pre_manifest_notes(), _is_graphify_note(), _export(), _graph(), _notes(), pre_manifest_vault(), test_a_fresh_directory_still_works(), test_a_note_merely_mentioning_graphify_is_not_adopted() (+11 more)

### Community 219 - "google_workspace.py"
Cohesion: 0.11
Nodes (18): convert_google_workspace_file(), _extract_file_id_from_url(), _extract_resource_key(), google_workspace_enabled(), read_google_shortcut(), _run_gws_export(), _safe_yaml_str(), _sidecar_path() (+10 more)

### Community 220 - "_detect_default_branch"
Cohesion: 0.09
Nodes (5): _detect_default_branch(), _gh(), TestDetectDefaultBranch, TestGhCwdOutsideRepo, TestSubprocessStdinIsolation

### Community 221 - "test_ext_tagged_id_clash.py"
Cohesion: 0.14
Nodes (16): _assert_unique_ids(), _edges(), _node(), _run(), test_a_python_function_named_like_the_sibling_extension_keeps_its_calls(), test_a_sibling_without_nodes_still_keeps_the_variable_apart(), test_a_stub_from_a_different_stem_keeps_todays_ids(), test_a_swift_type_named_like_the_sibling_extension_keeps_both_file_nodes() (+8 more)

### Community 222 - "test_indirect_call_function_expression_shadow.py"
Cohesion: 0.12
Nodes (15): _extract_js_dir(), _indirect(), test_arrow_callback_still_shadows(), test_call_attribution_inside_the_expression_is_unchanged(), test_function_expression_local_shadows(), test_generator_function_expression_param_shadows(), test_genuine_reference_inside_the_function_expression_still_emits(), test_inline_function_expression_param_emits_no_indirect_call() (+7 more)

### Community 223 - "test_java_overloads.py"
Cohesion: 0.17
Nodes (23): _assert_two_argument_build(), _calls(), _extract(), _methods(), test_a_bound_may_name_a_later_variable_of_the_same_scope(), test_ambiguous_member_call_binds_to_the_first_declared_overload_that_fits(), test_bare_kotlin_call_to_an_overloaded_java_method_keeps_its_edge(), test_chained_call_through_an_overloaded_method_keeps_its_edge() (+15 more)

### Community 224 - "test_unc_probe_guard.py"
Cohesion: 0.09
Nodes (20): armed_probes(), make(), wrapper(), _is_unc_str(), scan_root(), test_bash_cross_file_unc_var_base_is_never_probed(), test_bash_legitimate_in_tree_source_still_resolves(), test_bash_out_of_tree_tracked_var_is_never_probed() (+12 more)

### Community 225 - "validate_extraction"
Cohesion: 0.13
Nodes (21): assert_valid(), validate_extraction(), test_malformed_extraction_fields_do_not_break_good_records(), test_assert_valid_passes_silently(), test_assert_valid_raises_on_errors(), test_build_repairs_structured_confidence_on_hyperedges(), test_build_repairs_structured_enum_values(), test_dangling_edge_source() (+13 more)

### Community 226 - "index.ts"
Cohesion: 0.10
Nodes (15): RFC-8089, graphify(), HostAPI, HostContext, HostEvent, installedCommand(), isRemote(), localPath() (+7 more)

### Community 227 - "csharp.py"
Cohesion: 0.11
Nodes (16): _qualify_csharp_method_labels(), bare_csharp_method_label(), bare_csharp_method_labels_in_nodes(), _build_csharp_type_def_index(), csharp_method_label_reassignments(), _is_cs_file(), _is_dotnet_source_file(), _is_plain_csharp_name() (+8 more)

### Community 228 - "test_dedup_survivor_richness.py"
Cohesion: 0.14
Nodes (16): _content_richness(), _pick_winner(), _score(), _rich(), _shallow(), test_a_stray_source_location_without_a_source_file_grants_no_edge(), test_chunk_suffix_still_dominates_richness(), test_edges_rewire_to_the_rich_survivor() (+8 more)

### Community 229 - "CsharpNameResolver"
Cohesion: 0.14
Nodes (3): CsharpNameResolver, _strip_trailing_csharp_generic_args(), test_csharp_name_resolver_resolves_type_in_partial_graph_without_contains()

### Community 230 - "test_csharp_extension_resolution.py"
Cohesion: 0.12
Nodes (18): corpus(), graph_bindings(), test_ambiguity_binds_nothing(), test_bcl_member_name_on_an_undeclared_type_is_not_bound(), test_chained_receiver_binds_when_the_name_is_unique(), test_extension_edge_is_inferred_at_the_call_site(), test_instance_member_wins_over_a_same_named_extension(), test_open_generic_extension_applies_only_as_a_wildcard() (+10 more)

### Community 231 - "test_export_direction.py"
Cohesion: 0.14
Nodes (17): _global_add(), _graph_json(), _html_arcs(), _marker_arcs(), _push_arcs(), _run(), test_export_cypher_merges_edges_in_stored_direction(), test_export_falkordb_push_sends_stored_direction() (+9 more)

### Community 232 - "test_liquid_extractor.py"
Cohesion: 0.13
Nodes (23): _edges(), _targets(), test_asset_img_url_filter_links_the_asset(), test_asset_url(), test_asset_url_with_query_or_fragment_resolves_the_file(), test_broken_fixture_lists_exactly_three_unresolved(), test_content_for_block_and_schema_blocks(), test_content_for_blocks_with_theme_blocks_infers_public_blocks() (+15 more)

### Community 233 - "test_read_hook.py"
Cohesion: 0.11
Nodes (20): _env(), _read_matcher(), _run(), test_astro_glob_nudges(), test_command_has_no_shell_syntax(), test_fails_open_on_malformed_stdin(), test_glob_pattern_nudges(), test_matcher_targets_read_and_glob() (+12 more)

### Community 234 - "test_scala_context_bounds.py"
Cohesion: 0.16
Nodes (26): _bound_targets(), _build(), _build_classes(), _derives_targets(), test_bound_edge_is_tagged_extracted_with_a_location(), test_bound_never_points_at_the_function_itself(), test_case_class_derives_each_typeclass(), test_case_class_several_context_bounds_each_emit_a_reference() (+18 more)

### Community 235 - "test_skillgen_input_path_injection.py"
Cohesion: 0.13
Nodes (13): _extract_step1_bash_block(), _extract_watch_bash_block(), _run_step1(), _skip_unless_bash_python_has_graphify(), step1_script(), test_monolith_watch_does_not_contain_raw_input_path_placeholder(), test_monolith_watch_uses_trusted_graphify_root(), test_no_generated_skill_substitutes_input_path_into_python_code() (+5 more)

### Community 236 - "test_swift_cross_file_calls.py"
Cohesion: 0.21
Nodes (22): _edge_labels(), _extension_fixture(), _issue_fixture(), _label(), test_ambiguous_factory_type_yields_no_edge(), test_cross_file_extension_does_not_erase_static_calls(), test_deferred_singleton_local_var_resolves(), test_environment_attribute_typed_receiver_resolves() (+14 more)

### Community 237 - "sample_import.ps1"
Cohesion: 0.09
Nodes (6): Get-Data(), Invoke-Main(), Process-Items(), Circle, DataProcessor, Shape

### Community 238 - "test_python_local_import_memo.py"
Cohesion: 0.10
Nodes (19): _normalize_swift_switch_modifier_idents(), _build_parser(), _python_ctor_local_import(), _python_scope_claims(), _python_scope_func(), _python_visible_locals(), _get_parser(), _python_global_names() (+11 more)

### Community 239 - "test_provider_registry.py"
Cohesion: 0.09
Nodes (14): _custom_providers_path(), _load_custom_providers(), provider_base_url_ok(), test_custom_provider_add_list_show_remove(), test_custom_provider_cannot_shadow_builtin(), test_custom_provider_pricing_defaults_to_zero(), test_detect_backend_custom_provider_after_builtins(), test_dispatch_command_provider_add_invalid_pricing_float() (+6 more)

### Community 240 - "test_agents_platform.py"
Cohesion: 0.10
Nodes (12): _run(), test_agents_project_destination_is_dot_agents(), test_agents_subcommand_install_also_wires_agents_md(), test_agents_subcommand_install_is_idempotent(), test_agents_user_destination_is_user_global_dot_agents(), test_bare_install_does_not_touch_dot_agents(), test_install_platform_agents_project_writes_dot_agents(), test_install_platform_agents_writes_user_global_skill_only() (+4 more)

### Community 241 - "test_indirect_call_file_scope_callback_shadow.py"
Cohesion: 0.14
Nodes (26): _indirect(), test_a_binding_in_a_sibling_scope_does_not_shadow_a_nested_callback(), test_a_sibling_callbacks_param_does_not_shadow(), test_arrow_callback_params_are_not_references(), test_arrow_param_captured_two_levels_down_is_not_a_reference(), test_callback_param_passed_to_a_bare_call_is_not_a_reference(), test_callback_param_passed_to_a_member_call_is_not_a_reference(), test_callback_var_is_not_a_reference() (+18 more)

### Community 242 - "test_install_roundtrip.py"
Cohesion: 0.09
Nodes (12): _copy_in_tmp(), fake_progressive_bundle(), _has_real_bundle(), _install_via_entrypoint(), test_amp_project_install_at_agents_path(), test_amp_user_install_at_corrected_agents_path(), test_install_entrypoint_roundtrip_for_progressive_and_monolith(), test_interrupted_references_staging_self_heals() (+4 more)

### Community 243 - "_make_symbol_doc"
Cohesion: 0.07
Nodes (14): _make_symbol_doc(), test_ingest_duplicate_edges_are_deduplicated(), test_ingest_edge_structure_complete(), test_ingest_is_definition_emits_scip_def_edge(), test_ingest_is_implementation_emits_scip_impl_edge(), test_ingest_is_reference_emits_scip_ref_edge(), test_ingest_is_type_definition_emits_scip_typed_edge(), test_ingest_multiple_relationships_on_one_symbol() (+6 more)

### Community 244 - "transport.py"
Cohesion: 0.11
Nodes (6): ConnectError, BaseTransport, ConnectionPool, HTTPTransport, MockTransport, ProxyTransport

### Community 245 - "test_callflow_html.py"
Cohesion: 0.13
Nodes (14): generate_call_table_rows(), load_graph(), _make_graphify_out(), test_call_table_caller_column_sees_other_sections(), test_call_table_counts_indirect_call_relation(), test_call_table_rows_without_whole_graph_params_unchanged(), test_export_callflow_html_cli_accepts_positional_graph_path(), test_export_callflow_html_cli_creates_file() (+6 more)

### Community 246 - "test_markdown_code_spans.py"
Cohesion: 0.08
Nodes (13): _code_span_mention(), add_mention(), _run_isolated(), test_cited_file_fallback_respects_explicit_relative_discipline(), test_cited_file_matching(), test_code_span_mentions_are_classified(), test_escaping_citation_does_not_match_in_corpus_file(), test_file_citation_evidence_survives_a_rebuild() (+5 more)

### Community 247 - "_label_batch_with_retry"
Cohesion: 0.11
Nodes (13): _label_batch_with_retry(), _resolve_max_tokens(), test_label_batch_uses_claude_cli_model_env(), _labels_for(), test_a_batch_that_never_parses_still_raises(), test_a_half_that_never_parses_does_not_discard_the_other_half(), fake_call_llm(), test_a_missing_id_that_never_parses_keeps_the_labels_already_had() (+5 more)

### Community 248 - "resolver_registry.py"
Cohesion: 0.13
Nodes (14): LanguageResolver, register(), registered_resolvers(), run_language_resolvers(), test_java_pass_is_registered_with_the_other_dispatch_passes(), test_language_resolvers_wake_for_the_declared_language(), _make_resolver(), test_default_registry_contains_swift_then_python() (+6 more)

### Community 249 - "scip_ingest.py"
Cohesion: 0.11
Nodes (12): _build_scip_metadata(), _coerce_str(), _emit_relationships(), _emit_symbol_node(), _first_occurrence_line(), _is_true(), _resolve_relationship_target(), _scip_kind_to_file_type() (+4 more)

### Community 250 - "resolve_bash_source_edges"
Cohesion: 0.09
Nodes (13): _bash_make_id(), _context_file_nid(), _file_node_id_for_path(), resolve_bash_source_edges(), test_bash_make_id_identical_to_make_id(), test_bash_make_id_unicode_matches_make_id(), test_resolve_bash_source_edges_accepts_none_per_file_entries(), test_resolve_bash_source_edges_relative_path_resolves_against_source_dir() (+5 more)

### Community 251 - "test_partial_extraction_warning.py"
Cohesion: 0.13
Nodes (16): _data_only_fixture(), _partial_parse_fixture(), _run(), test_a_clean_file_is_silent(), test_symbolless_warning_counts_total_size(), test_symbolless_warning_does_not_fire_for_a_real_function(), test_symbolless_warning_does_not_overlap_the_syntax_error_warning(), test_symbolless_warning_is_silent_for_a_whitespace_only_file() (+8 more)

### Community 252 - "test_csharp_extension_calls.py"
Cohesion: 0.13
Nodes (18): expected_pairs(), line_of(), strategy_bindings(), _has(), _score(), test_assignability_is_what_reaches_base_and_interface_extensions(), test_control_bare_name_reintroduces_the_god_node_edge(), test_deny_list_is_what_prevents_a_bcl_false_positive() (+10 more)

### Community 253 - "test_cpp_template_members.py"
Cohesion: 0.20
Nodes (23): _calls(), _extract(), test_auto_local_shadows_an_unknown_dependent_field(), test_colliding_template_member_owners_remain_ambiguous(), test_dependent_binding_does_not_suppress_another_functions_auto_receiver(), test_dependent_local_shapes_never_use_the_in_file_member_fallback(), test_dependent_nested_field_keeps_its_unknown_type(), test_dependent_nested_parameter_never_uses_a_same_named_concrete_type() (+15 more)

### Community 254 - "test_file_id_collision_4854.py"
Cohesion: 0.19
Nodes (20): _assert_build_keeps(), _assert_clean(), _corpus(), _declared_name(), _edge_facts(), _id_of(), _label_for(), _labels() (+12 more)

### Community 255 - "test_jsconfig_baseurl.py"
Cohesion: 0.20
Nodes (20): _cid(), _rails_tree(), _targets(), test_declared_directory_prefix_alias_still_wins(), test_declared_paths_alias_still_wins_over_baseurl(), test_edited_baseurl_is_observed_by_a_later_extract(), _run(), test_edited_paths_alias_is_observed_by_a_later_extract() (+12 more)

### Community 256 - "cli"
Cohesion: 0.10
Nodes (12): test_cluster_commands_render_aggregated_html_above_viz_limit(), test_cluster_only_does_not_erase_concurrent_html_after_failure(), test_cluster_only_heals_persisted_placeholder_but_reuses_genuine(), _fail_generate(), test_cluster_only_marks_html_stale_before_report_generation(), test_cluster_only_no_label_does_not_persist_placeholders(), test_cluster_only_preserves_but_does_not_claim_unusable_aggregate(), test_cluster_only_refused_graph_write_preserves_existing_stale_marker() (+4 more)

### Community 257 - "drive_watch"
Cohesion: 0.10
Nodes (10): drive_watch(), pump(), graph_labels(), test_drive_watch_clock_does_not_reach_subprocess_waits(), test_watch_config_changes_keep_semantic_work_visible(), test_watch_declared_code_updates_graph_on_observer_thread(), change(), test_watch_document_override_marks_semantic_work_instead_of_rebuilding() (+2 more)

### Community 258 - "test_ocaml.py"
Cohesion: 0.17
Nodes (18): _labels(), _rel_pairs(), test_and_chained_classes_are_not_dropped(), test_and_chained_modules_are_not_dropped(), test_class_method_body_calls_are_attributed_to_the_method(), test_impl_calls_resolve_same_file(), test_impl_containment_and_defines(), test_impl_defines_module_values_and_types() (+10 more)

### Community 259 - "test_shopify_theme_json_extractor.py"
Cohesion: 0.19
Nodes (22): _edges(), _placed(), _run(), test_app_section_ignored_and_missing_section_unresolved(), test_banner_is_ignored(), test_builtin_blocks_section_is_not_a_missing_file_but_its_blocks_link(), test_depth_and_unrelated_json_are_not_routed(), test_empty_and_layout_only_templates_give_only_the_file_node() (+14 more)

### Community 260 - "render_all"
Cohesion: 0.08
Nodes (15): _scan_blocks(), _python_blocks(), _split_host_bodies(), test_all_cached_run_is_routed_through_the_b3_merge(), test_all_cached_run_reaches_part_c_with_cached_nodes_and_no_stale_chunks(), test_always_on_files_are_guarded_by_check(), test_always_on_included_in_full_render_not_per_platform(), test_check_passes() (+7 more)

### Community 261 - "test_shrink_guard_dedup_merge_4940.py"
Cohesion: 0.14
Nodes (21): _dedup_shrink_allowance(), take_dedup_remap(), _edge(), _merge_and_write(), _node(), test_a_re_extracted_node_dropped_after_the_merge_is_still_refused(), test_a_real_loss_next_to_a_merge_is_refused_and_only_it_is_named(), test_a_saved_node_that_is_gone_is_still_refused() (+13 more)

### Community 262 - "test_objc_field_table_remap.py"
Cohesion: 0.12
Nodes (12): _absolutize_ids_in(), _relativize_ids_in(), _rewrite_id_keyed_table_keys(), _rewrite_strings(), _remap_objc_field_tables(), _calls(), test_a_cached_shard_replays_with_consistent_table_keys(), test_cache_portability_rewrites_the_table_keys() (+4 more)

### Community 263 - "callflow_html.py"
Cohesion: 0.10
Nodes (12): endpoint_id(), first_list(), first_present(), generate_header(), generate_nav(), html_anchor_id(), node_in_section(), _node_link_payload() (+4 more)

### Community 264 - "generate_section_flowchart"
Cohesion: 0.10
Nodes (13): generate_overview_graph(), generate_section_cards(), generate_section_flowchart(), group_nodes_by_file(), mermaid_class_defs(), mermaid_init(), mermaid_section_id(), node_label() (+5 more)

### Community 265 - "test_dedup_remaps_hyperedges.py"
Cohesion: 0.13
Nodes (16): _remap_hyperedge_members(), _extraction(), _members(), _node(), test_a_hyperedge_collapsing_to_one_member_is_kept(), test_an_empty_remap_changes_nothing(), test_an_untouched_hyperedge_is_unchanged(), test_chained_collapse_lands_on_the_final_survivor() (+8 more)

### Community 266 - "test_ignore_file_encoding.py"
Cohesion: 0.13
Nodes (15): _read_ignore_text(), _corpus(), _scanned(), test_ansi_encoded_rule_still_excludes(), test_ansi_encoded_rule_warns_once_naming_the_file(), test_ascii_rules_are_untouched(), test_decoding_never_raises_on_arbitrary_bytes(), test_empty_file_is_empty() (+7 more)

### Community 267 - "extract_astro"
Cohesion: 0.16
Nodes (15): _astro_mask_non_script(), extract_astro(), _import_targets(), _labels(), test_astro_is_in_code_extensions(), test_astro_mask_preserves_bytes_and_newlines_after_comment(), test_extract_astro_handles_dynamic_import_in_frontmatter(), test_extract_astro_handles_tsconfig_path_alias() (+7 more)

### Community 268 - "test_swift_switch_modifier_idents.py"
Cohesion: 0.18
Nodes (18): _swift_in_switch_context(), _swift_switch_modifier_ranges(), walk(), _extract_one(), _labels(), _raw_callees(), _switch_source(), test_bare_return_prefix_already_parses() (+10 more)

### Community 269 - "test_css_extractor.py"
Cohesion: 0.14
Nodes (19): css_result(), extract_css(), selector_nodes_edges(), _sel(), test_compound_ids_and_functional_pseudos(), test_css_is_registered_for_extraction_and_detection(), test_css_result_one_node_per_selector_one_edge_per_line(), test_custom_element_type_selector_keeps_no_angle_brackets() (+11 more)

### Community 270 - "extract_robot"
Cohesion: 0.14
Nodes (22): extract_robot(), add_call_edges(), add_edge(), add_node(), kw_targets(), visit_Keyword(), visit_KeywordCall(), visit_LibraryImport() (+14 more)

### Community 271 - "prs.py"
Cohesion: 0.25
Nodes (19): bold(), _c(), _ci_icon(), cyan(), dim(), green(), magenta(), _pad() (+11 more)

### Community 272 - "test_prs.py"
Cohesion: 0.17
Nodes (8): _classify(), cmd_prs(), fetch_prs(), _parse_pr_dict(), make_pr(), TestClassify, TestCmdPrsDetail, TestParsePrDict

### Community 273 - "test_cpp_inherited_member_resolution.py"
Cohesion: 0.22
Nodes (23): _calls(), _extract(), test_a_derived_declaration_blocks_a_base_method(), test_a_hidden_this_member_is_not_rebound_to_a_base_method(), test_a_scope_qualified_call_preserves_receiver_case(), test_a_scope_qualified_inherited_static_call(), test_aliased_base_preserves_namespace_and_case(), test_an_inherited_field_uses_its_declaring_class_alias() (+15 more)

### Community 274 - "_extract"
Cohesion: 0.12
Nodes (17): _extract(), _methods_of(), _nodes_labeled(), test_assembly_probe_without_scanned_csproj(), test_base_named_by_two_halves_resolves_once(), test_cross_file_caller_resolves_into_both_halves(), test_deeply_nested_partials_key_on_the_whole_enclosing_chain(), test_generic_and_non_generic_partials_not_merged() (+9 more)

### Community 275 - "test_go_same_file_receiver_calls.py"
Cohesion: 0.18
Nodes (23): _targets(), test_a_bare_call_resolves_a_sibling_function_instead_of_a_local_method(), test_a_bare_function_call_never_selects_a_same_named_method(), test_a_block_binding_shadows_its_parameter_and_restores_it_afterward(), test_a_direct_call_takes_priority_over_a_method_value(), test_a_field_on_the_methods_own_receiver_selects_its_declared_type(), test_a_field_owner_beats_another_structs_same_named_field(), test_a_generic_receiver_keeps_its_base_type() (+15 more)

### Community 276 - "_corpus"
Cohesion: 0.10
Nodes (15): _assert_no_dangling(), _corpus(), _nodes_with_label(), test_cpp_paired_includes_resolve_to_real_header(), test_cpp_paired_merged_node_records_definition_site(), test_cpp_paired_method_decl_and_def_are_one_node(), test_cpp_paired_no_dangling_edges(), test_cpp_paired_single_class_node() (+7 more)

### Community 277 - "test_word_count_cache.py"
Cohesion: 0.12
Nodes (13): _fresh_index(), _settle(), test_file_hash_ignores_legacy_unsalted_entry(), test_file_hash_is_order_independent_across_roots(), test_file_hash_serves_the_primed_digest_without_resolving(), test_markdown_ast_hash_keeps_frontmatter_after_word_count_priming(), test_primed_digest_is_not_served_after_the_file_changes(), test_run_md5_is_not_served_once_the_file_changes() (+5 more)

### Community 278 - "multigraph_compat.py"
Cohesion: 0.17
Nodes (16): _build_probe_graph(), CapabilityCheck, _check(), MultigraphCapabilityResult, _probe_duplicate_key_overwrite_semantics(), _probe_keyed_parallel_edges(), probe_multigraph_capabilities(), _probe_node_link_round_trip() (+8 more)

### Community 279 - "test_csharp_interface_dispatch.py"
Cohesion: 0.16
Nodes (21): resolve_csharp_interface_dispatch(), _extract(), _find(), _reachable(), test_a_gate_failing_implementer_does_not_dilute_confidence(), test_a_non_csharp_implementer_is_not_dispatched_to(), test_abstract_base_class_is_out_of_scope(), test_an_existing_dispatch_edge_is_not_duplicated() (+13 more)

### Community 280 - "io"
Cohesion: 0.14
Nodes (13): _fallback_script(), _run_fallback(), test_fallback_avoids_duplicate_edges_in_undirected_graph(), test_fallback_does_not_include_edges_beyond_depth(), test_fallback_keeps_cycle_and_cross_links(), test_fallback_keeps_edges_between_seed_nodes(), test_fallback_keeps_parallel_relationship_attributes(), test_fallback_output_budget_still_truncates() (+5 more)

### Community 281 - "test_skill_no_backtick_substitution.py"
Cohesion: 0.14
Nodes (15): backtick_lines_in_dq_blocks(), _bash_has_xtracefd(), bash_statements(), _exe(), _merge_files(), _rel(), run_statements(), test_control_a_backticked_fake_is_caught() (+7 more)

### Community 282 - "test_affected_seed_reference_forms.py"
Cohesion: 0.13
Nodes (11): _run_affected(), test_affected_cli_exits_3_on_ambiguous_seed(), test_affected_cli_exits_4_on_unmatched_seed(), test_affected_cli_resolves_path_scoped_symbol(), test_resolve_seed_accepts_dotted_python_name(), test_resolve_seed_accepts_path_scoped_symbol(), test_resolve_seed_bare_ambiguous_name_still_returns_none(), test_resolve_seed_outcome_reports_no_rivals_for_a_miss() (+3 more)

### Community 283 - "test_csharp_member_nodes.py"
Cohesion: 0.25
Nodes (23): _calls(), _extract(), _find(), _kind(), _labels(), test_a_backing_field_does_not_take_the_property_node(), test_a_field_alone_makes_no_member_node_but_keeps_its_type_reference(), test_a_generic_parameter_typed_property_still_gets_a_node() (+15 more)

### Community 284 - "warnings"
Cohesion: 0.17
Nodes (16): _calls(), _extract(), test_bare_unqualified_call_is_unaffected(), test_delegating_wrapper_does_not_self_loop(), test_factory_object_sibling_call_is_unaffected(), test_receiver_call_does_not_bind_to_an_unrelated_sibling(), test_this_method_call_is_unaffected(), test_ts_typed_receiver_still_resolves_through_its_own_type() (+8 more)

### Community 285 - "test_search_hook.py"
Cohesion: 0.13
Nodes (20): _env(), _run(), _run_grep_tool(), _search_matcher(), test_bash_non_search_with_stray_pattern_key_does_not_nudge(), test_command_has_no_shell_syntax(), test_fails_open_on_malformed_stdin(), test_grep_tool_input_nudges_with_graph() (+12 more)

### Community 286 - "Cookies"
Cohesion: 0.09
Nodes (9): Cookies, build_url_with_params(), flatten_queryparams(), is_known_encoding(), normalize_header_key(), obfuscate_sensitive_headers(), parse_content_type(), primitive_value_to_str() (+1 more)

### Community 287 - "sanitize_semantic_fragment"
Cohesion: 0.11
Nodes (12): _normalize_hyperedge_members(), _append_rationale_attr(), _is_sentence_like_rationale_label(), sanitize_semantic_fragment(), _validate_semantic_id(), test_sanitize_handles_non_list_containers(), test_sanitize_skips_non_dict_entries_and_non_string_fields(), test_sanitize_converts_allowed_filetype_sentence_via_rationale_for_edge() (+4 more)

### Community 288 - "test_rust_use_module_path_scaling.py"
Cohesion: 0.12
Nodes (8): _CountingList, _crate(), _distinct_crate(), _rewire_inputs(), test_module_path_targets_unchanged(), test_node_passes_do_not_grow_with_distinct_module_targets(), test_node_passes_do_not_grow_with_use_edges(), test_super_self_resolves_each_path_a_bounded_number_of_times()

### Community 289 - "extract_vue"
Cohesion: 0.18
Nodes (13): extract_vue(), _targets(), test_dynamic_import_recovered(), test_generic_component_open_tag_with_angle_brackets(), test_plain_js_script_block(), test_script_setup_extracts_symbols_with_correct_lines(), test_script_setup_ts_static_imports_resolve(), test_template_only_file_does_not_crash() (+5 more)

### Community 290 - "sample.rs"
Cohesion: 0.13
Nodes (15): build_graph(), DEFAULT_MODE, Graph, .CAPACITY, GraphEvent, NodeAdded, Processed, GraphPair (+7 more)

### Community 291 - "test_r_extractor.py"
Cohesion: 0.16
Nodes (16): _edge_labels(), test_r6_self_and_private_method_calls_resolve(), test_r6class_inherit_still_recognised(), test_r_assignments_sources_and_classes_are_extracted(), test_r_fixture_uses_normal_extract_path(), test_r_functions_and_calls_are_extracted(), test_r_malformed_tail_comments_and_strings_do_not_create_phantoms(), test_r_missing_parser_reports_install_hint() (+8 more)

### Community 292 - "csharp_extension_harness.py"
Cohesion: 0.14
Nodes (12): apply_strategy(), _bindings_from_edges(), _build_decls(), _edge(), _edge_id(), ExtDecl, Fixture, _Graph (+4 more)

### Community 293 - "test_affected_path_file_node.py"
Cohesion: 0.13
Nodes (11): _build(), _file_node_id(), _graph_with_shared_basename(), _run_graphify(), test_affected_cli_resolves_shared_basename_with_docstring(), test_affected_cli_resolves_shared_basename_without_docstring(), test_ambiguous_file_shaped_labels_still_refuse_to_guess(), test_shared_basename_resolves_from_absolute_path() (+3 more)

### Community 294 - "test_cpp_objc_cross_file_calls.py"
Cohesion: 0.22
Nodes (17): _call_edges(), _label(), test_cpp_cross_file_member_call_connects_with_relative_paths(), test_cpp_godnode_guard_ambiguous_and_unknown_receiver(), test_cpp_instance_member_call_resolves(), test_cpp_pointer_member_call_resolves(), test_cpp_qualified_call_resolves_to_a_qualified_only_definition(), test_cpp_qualified_member_call_is_extracted() (+9 more)

### Community 295 - "test_csharp_underscore_collisions.py"
Cohesion: 0.26
Nodes (22): _edges(), _extract(), _ids(), _one(), test_base_call_reaches_the_underscore_method(), test_base_in_the_same_file_reaches_the_right_type(), test_bases_in_another_file_reach_the_right_type(), test_case_only_method_pair_keeps_both_methods() (+14 more)

### Community 296 - "_make_git_dir"
Cohesion: 0.11
Nodes (13): _make_git_dir(), _save_checkout_manifest(), test_git_dir_symlink_is_followed(), test_graphifyignore_at_git_root_is_included(), test_graphifyignore_discovered_from_parent_in_vcs(), test_graphifyignore_stops_at_git_boundary(), test_invalid_git_dir_walk_continues_to_valid_parent(), test_save_manifest_drops_other_checkout_keys_mixed_with_relative_keys() (+5 more)

### Community 297 - "types"
Cohesion: 0.12
Nodes (10): fake_falkordb(), fake_neo4j(), _RecordingTarget, _fake_anthropic_null_usage(), _fake_boto3_null_usage(), _fake_openai_null_usage(), test_azure_null_token_counts_coerced_to_zero(), test_bedrock_null_token_counts_coerced_to_zero() (+2 more)

### Community 298 - "test_ollama_native_chat.py"
Cohesion: 0.19
Nodes (17): _call(), _install(), post(), _reply(), _StatusError, test_call_llm_ollama_falls_back_to_v1(), test_call_llm_ollama_uses_native_chat(), test_explicit_extra_body_keeps_v1() (+9 more)

### Community 299 - "test_prune_sweeps_orphans.py"
Cohesion: 0.17
Nodes (14): _corpus_graph(), _extraction(), _prune(), test_a_node_isolated_before_the_prune_survives(), test_a_prune_that_matches_nothing_sweeps_nothing(), test_a_shared_external_node_survives_while_still_referenced(), test_a_stub_referenced_by_a_surviving_file_is_not_swept(), test_an_isolated_node_that_has_a_source_file_survives() (+6 more)

### Community 300 - "test_source_file_encoding.py"
Cohesion: 0.16
Nodes (19): _fresh_warnings(), _graph(), test_bom_marked_utf16_and_utf32_are_decoded_exactly(), test_bytes_cp1252_does_not_define_fall_back_to_latin1(), test_cp1252_file_warns_once_through_every_pass(), test_cp1252_is_read_whole_and_warned_once(), test_fallback_does_not_follow_the_host_locale(), test_graph_is_identical_to_the_utf8_graph() (+11 more)

### Community 301 - "Demo.ViewModels"
Cohesion: 0.09
Nodes (12): Demo.ViewModels, DesignViewModel, MainViewModel, PrismOrderViewModel, SettingsViewModel, DesignView, UserControl, MainWindow (+4 more)

### Community 302 - "_is_file_node_label"
Cohesion: 0.13
Nodes (13): _disambiguate_file_node_labels(), _file_label_reassignments(), _is_file_node_label(), _shortest_unique_suffix(), _file_node(), test_colliding_file_labels_are_qualified_uniques_left_bare(), test_disambiguate_raw_node_list_for_no_cluster_path(), test_disambiguation_is_idempotent() (+5 more)

### Community 303 - "test_external_stub_endpoints.py"
Cohesion: 0.15
Nodes (13): mint_external_stubs_in_data(), _graph(), _import_extraction(), test_backfill_origin_leaves_external_stubs_unstamped(), test_build_from_json_mints_external_import_stub(), test_external_stub_is_dropped_with_its_last_import(), test_external_stub_makes_serialized_graph_self_consistent(), test_mint_external_stubs_in_data_is_idempotent() (+5 more)

### Community 304 - "cross_repo_calls.py"
Cohesion: 0.10
Nodes (10): _drop_previous_output(), _index_declarations(), _index_members(), _java_overload_target(), _key(), _member_keys(), _member_relations(), _objc_union_definition() (+2 more)

### Community 305 - "test_workers_by_work_size.py"
Cohesion: 0.16
Nodes (16): _default_max_workers(), _corpus(), _run_extract(), _SpyPool, test_big_job_gets_every_core(), test_env_override_wins(), test_extract_honours_env(), test_extract_honours_max_workers_argument() (+8 more)

### Community 306 - "test_evidence_binding.py"
Cohesion: 0.17
Nodes (18): _bind_node_evidence(), _label_identifiers(), _by_label(), _run(), test_bind_node_evidence_returns_downgrade_count(), test_case_variant_extracted_confidence_is_still_evidence_checked(), test_document_and_sourceless_nodes_are_never_flagged(), test_downgrade_emits_stderr_summary() (+10 more)

### Community 307 - "test_semantic_cleanup.py"
Cohesion: 0.19
Nodes (16): validate_semantic_fragment(), test_validate_accepts_node_ids_keyed_hyperedge(), test_validate_hyperedge_caps_count(), test_validate_hyperedge_rejects_bad_id(), test_validate_hyperedge_rejects_bad_node_ref(), test_validate_hyperedge_requires_list(), test_validate_semantic_fragment_accepts_concept_file_type(), test_validate_semantic_fragment_accepts_rationale_file_type() (+8 more)

### Community 308 - "test_cpp_qualified_type_refs.py"
Cohesion: 0.23
Nodes (16): _real(), _run(), _targets(), test_class_qualified_alias_does_not_bind_to_an_unrelated_field(), test_namespace_alias_of_std_is_a_std_reference(), test_namespace_alias_qualifier_binds_to_the_aliased_definition(), test_namespace_alias_to_another_namespace_stays_unbound(), test_qualified_name_does_not_bind_to_a_type_under_another_namespace() (+8 more)

### Community 309 - "_bash_5574_theme"
Cohesion: 0.09
Nodes (12): _bash_5574_theme(), test_bash_a_conditional_load_does_not_set_vars_5574(), test_bash_a_conditional_unset_in_a_loaded_file_blocks_the_var_5574(), test_bash_a_later_load_with_an_unknown_value_blocks_the_var_5574(), test_bash_a_load_earlier_on_the_same_line_sets_the_var_5574(), test_bash_a_load_inside_a_function_does_not_set_vars_by_line_5574(), test_bash_a_load_later_on_the_same_line_does_not_set_the_var_5574(), test_bash_the_last_loaded_file_to_set_a_var_wins_5574() (+4 more)

### Community 310 - "test_hollow_chunks_arm_shrink_guard.py"
Cohesion: 0.18
Nodes (12): _arm(), _corpus(), _record_force(), _run(), test_a_chunk_that_omitted_files_arms_the_shrink_guard(), test_a_hollow_chunk_arms_the_shrink_guard(), test_a_run_with_every_file_covered_keeps_force_write(), test_a_truncated_run_does_not_get_the_coverage_note() (+4 more)

### Community 311 - "test_incomplete_build_guard.py"
Cohesion: 0.15
Nodes (15): _arm_extract(), _stub_corpus(), _arm_no_cluster(), _make_docs_corpus(), _seed_existing_graph(), _seed_to_json_recorder(), test_allow_partial_forces_write_despite_incomplete(), test_complete_extraction_keeps_force_write() (+7 more)

### Community 312 - "test_js_dynamic_import_affected.py"
Cohesion: 0.19
Nodes (12): _build(), _fid(), _file_edges(), _reaches(), test_affected_reaches_through_a_namespace_importer(), test_affected_reaches_through_a_side_effect_importer(), test_affected_reaches_when_importer_names_a_different_symbol(), test_call_site_precision_is_preserved() (+4 more)

### Community 313 - "test_kotlin_java_call_edges_4935.py"
Cohesion: 0.22
Nodes (18): _calls(), test_a_class_with_a_property_and_an_init_block_gets_both_edges(), test_a_java_class_with_an_external_base_gets_the_same_guard(), test_a_member_imported_by_name_survives_an_external_base_in_java(), test_a_member_imported_by_name_survives_an_external_base_in_kotlin(), test_a_property_initializer_call_still_resolves(), test_a_top_level_function_is_still_called_from_a_class_with_an_external_base(), test_an_external_base_does_not_bind_a_bare_call_to_an_unrelated_class() (+10 more)

### Community 314 - "test_lookup_exit_codes.py"
Cohesion: 0.20
Nodes (16): _run(), test_explain_ambiguous_exits_ambiguous(), test_explain_answer_exits_zero(), test_explain_miss_exits_not_found(), test_path_ambiguous_endpoint_exits_ambiguous(), test_path_answer_exits_zero(), test_path_missing_endpoint_exits_not_found(), test_path_same_node_both_ends_exits_ambiguous() (+8 more)

### Community 315 - "test_python_decorators.py"
Cohesion: 0.25
Nodes (19): _class_nid(), _deco_edges(), _func_nid(), _method_nid(), _stem(), test_attribute_decorator_targets_the_symbol_not_the_module(), test_builtin_method_decorators_emit_no_edge_or_stub(), test_decorated_class() (+11 more)

### Community 316 - "test_inferred_confidence_rubric.py"
Cohesion: 0.15
Nodes (11): _emitted_score_exprs(), _extract(), _inferred(), _literal_scores(), test_emission_guard_ignores_comments_strings_and_score_consumers(), test_emission_guard_recognizes_all_literal_spellings(), test_extracted_and_ambiguous_defaults_are_unchanged(), test_extracted_edges_still_score_one() (+3 more)

### Community 317 - "sample.kt"
Cohesion: 0.13
Nodes (12): ChatType, GROUP, NORMAL, SYSTEM, createClient(), BaseProcessor, Config, DataProcessor (+4 more)

### Community 318 - "publish"
Cohesion: 0.09
Nodes (21): name, url, jobs, publish, name, on, release, workflow_dispatch (+13 more)

### Community 319 - "steps"
Cohesion: 0.09
Nodes (21): permissions, runs-on, steps, jobs, build-graph, name, on, release (+13 more)

### Community 320 - "CppTypeLookup"
Cohesion: 0.15
Nodes (6): CppTypeLookup, _resolve_cpp_member_calls(), test_absent_members_do_not_rewalk_shared_inheritance_subtrees(), test_include_traversal_is_cached_between_include_directives(), __iter__(), test_new_member_edges_preserve_raw_call_metadata()

### Community 321 - "test_non_regular_files.py"
Cohesion: 0.16
Nodes (12): _is_regular_file(), _symlink(), test_broken_symlink_is_rejected_without_raising(), test_char_device_is_rejected(), test_directory_named_like_a_source_file_is_rejected(), test_fifo_is_rejected(), test_missing_path_is_rejected_without_raising(), test_regular_source_file_is_accepted() (+4 more)

### Community 322 - "extract_commonlisp"
Cohesion: 0.28
Nodes (20): extract_commonlisp(), add_edge(), add_import_stub(), add_node(), _cl_id(), _collect_def_body(), ensure_class_ref(), _extract_def_name() (+12 more)

### Community 323 - "markdown.py"
Cohesion: 0.13
Nodes (11): _build_link_index(), _is_code_file_link(), _is_external_link(), _nfc(), _parse_frontmatter(), _parse_frontmatter_fallback(), _percent_decoded(), _resolve_markdown_link() (+3 more)

### Community 324 - "save_query_result"
Cohesion: 0.15
Nodes (15): save_query_result(), test_answer_in_body(), test_concurrent_saves_of_the_same_question_do_not_overwrite(), test_correction_in_frontmatter_and_body(), test_file_created(), test_filename_format(), test_frontmatter_question(), test_frontmatter_type() (+7 more)

### Community 325 - "test_pascal_base_class_resolution.py"
Cohesion: 0.12
Nodes (11): _is_pascal(), resolve_pascal_base_classes(), _edge(), _labels(), _nodes_by_label(), test_external_base_class_keeps_its_stub(), test_inherited_call_resolves_once_the_chain_is_repaired(), test_inherits_points_at_the_declaring_unit() (+3 more)

### Community 326 - "attach_graph_impact"
Cohesion: 0.13
Nodes (8): attach_graph_impact(), build_community_labels(), _load_graph_json(), test_attach_graph_impact_handles_malformed_graph_json(), test_build_community_labels_handles_malformed_data_and_non_string_labels(), test_compute_pr_impact_skips_invalid_communities_and_non_str_paths(), TestAttachGraphImpact, TestBuildCommunityLabels

### Community 327 - "typescript_advanced.ts"
Cohesion: 0.10
Nodes (11): DEFAULT_ROLES, IUserRepository, USER_CONFIG, USER_REPOSITORY, UserId, UserModule, UserService, UserStatus (+3 more)

### Community 329 - "test_code_only_update_all_hosts.py"
Cohesion: 0.17
Nodes (13): Anchors, _blocks(), _env(), _find(), _project(), _run(), Runbook, _semantic_cache() (+5 more)

### Community 330 - "test_cpp_forward_declarations.py"
Cohesion: 0.21
Nodes (17): _classes(), _extract(), test_cache_anchor_on_another_drive_keeps_distinct_source_and_include_identities(), test_changed_forward_rebuilds_only_its_group_and_preserves_incoming_edges(), test_conventional_header_guards_allow_the_same_include_proof(), test_external_cache_anchor_keeps_distinct_source_and_include_identities(), test_forward_and_reachable_definition_have_one_identity_and_all_sites(), test_group_refresh_stays_inside_the_permitted_corpus_and_handles_deletions() (+9 more)

### Community 331 - "test_csharp_explicit_interface.py"
Cohesion: 0.31
Nodes (18): _calls_into(), _edges(), _explicit(), _extract(), _methods(), _public(), test_bare_call_skips_an_explicit_implementation_declared_first(), test_class_without_explicit_implementations_keeps_its_ids() (+10 more)

### Community 332 - "test_python_local_import_call_shadowing_5421.py"
Cohesion: 0.19
Nodes (10): _calls_from(), _extract(), test_a_class_bodys_own_direct_code_is_still_shadowed_by_its_own_import(), test_a_class_bodys_own_local_import_does_not_shadow_its_methods(), test_local_import_in_one_function_does_not_shadow_a_sibling(), test_local_import_of_external_module_suppresses_same_file_call(), test_local_import_of_plain_module_also_suppresses_same_file_call(), test_module_level_import_of_same_name_is_unaffected() (+2 more)

### Community 333 - "test_rust_scoped_call_resolution.py"
Cohesion: 0.26
Nodes (18): _calls(), _scoped_calls(), test_bare_name_calls_keep_their_existing_resolution(), test_bare_super_and_self_are_skipped(), test_crate_path_does_not_cross_into_another_workspace_crate(), test_crate_qualified_path_verifies_against_directories(), test_mod_rs_form_resolves(), test_module_path_never_names_an_impl_method() (+10 more)

### Community 334 - "test_ts_import_type_arguments.py"
Cohesion: 0.25
Nodes (15): _assert_silent(), _extract(), _labelled_edges(), _labels(), test_ts_call_generic_controls_remain_clean(), test_ts_call_import_member_type_keeps_subsequent_declarations(), test_ts_call_import_types_source_locations_are_exact(), test_ts_call_typeof_import_keeps_subsequent_declarations() (+7 more)

### Community 335 - "test_ts_typed_property_receivers.py"
Cohesion: 0.19
Nodes (18): _calls(), test_changed_destructured_callers_reuse_saved_type_facts(), graph_call(), test_destructured_methods_resolve_across_merged_interface_blocks(), test_destructured_typed_method_stays_unlinked_after_receiver_write(), test_destructured_typed_methods_leave_unsupported_bindings_unlinked(), test_destructured_typed_methods_resolve_in_their_lexical_callers(), test_direct_property_call_does_not_guess_from_unknown_receiver() (+10 more)

### Community 336 - "test_unmapped_at_alias_resolution.py"
Cohesion: 0.17
Nodes (10): test_3357_minimal_reproduction_no_config_emits_calls_edge(), test_explicit_tsconfig_alias_takes_precedence_over_convention(), test_missing_at_target_uses_ref_fallback(), test_nested_importer_flat_layout_resolves_to_root(), test_nested_importer_src_layout_resolves_to_src(), test_regex_rescue_unmapped_at_alias_resolves(), test_scoped_package_import_remains_external(), test_tsconfig_without_paths_leaves_at_alias_unresolved() (+2 more)

### Community 337 - "convert_office_file"
Cohesion: 0.14
Nodes (11): convert_office_file(), test_convert_office_file_does_not_rewrite_existing_sidecar(), test_convert_office_file_hash_disambiguates_same_stem(), test_convert_office_file_hash_stable_across_nfc_nfd(), test_convert_office_file_outside_root_falls_back(), test_convert_office_file_sidecar_name_stable_across_checkouts(), _sidecar(), _bump_mtime() (+3 more)

### Community 338 - "_normalize_ts_import_types"
Cohesion: 0.12
Nodes (11): _normalize_ts_import_types(), _ts_build_range_index(), _ts_error_nodes(), _ts_mask_candidate_is_malformed(), _ts_ranges_containing(), _ts_type_argument_ranges(), test_ts_normalizer_does_not_mask_import_text_in_literals_or_comments(), test_ts_normalizer_masks_only_structural_call_type_arguments() (+3 more)

### Community 339 - "extract_markdown"
Cohesion: 0.11
Nodes (13): extract_markdown(), add_edge(), add_image_link(), add_link(), _record_file_citation(), _fence_closes(), _fence_open(), test_extract_markdown_heading_code_span_belongs_to_that_heading() (+5 more)

### Community 340 - "test_backend_extras.py"
Cohesion: 0.14
Nodes (13): _backend_pkg_hint(), _extras(), _leiden_arms(), test_all_extra_gates_leiden_the_same_way(), test_all_extra_is_the_union_of_every_other_extra(), test_anthropic_extra_exists(), test_anthropic_in_all_extra(), test_backend_pkg_hint_points_at_uv_tool_and_extra() (+5 more)

### Community 341 - "test_frontmatter_and_ssrf_hardening.py"
Cohesion: 0.11
Nodes (7): _ip_is_blocked(), _resolve_and_validate(), _SSRFGuardedHTTPConnection, _SSRFGuardedHTTPSConnection, test_ip_is_blocked_rejects_multicast_and_unspecified(), test_obsidian_tag_strips_yaml_breaking_chars(), test_safe_yaml_str_escapes_line_breaks_and_controls()

### Community 342 - "_run_rg"
Cohesion: 0.15
Nodes (10): _run_rg(), test_run_rg_parses_newline_in_filename(), test_run_rg_parses_null_delimited_windows_and_colon_paths(), _fake_rg(), test_real_rg_hit_under_a_colon_subdirectory_of_the_root(), test_real_rg_hit_under_a_directory_with_a_colon(), test_real_rg_keeps_colon_digits_in_the_matched_text(), test_real_rg_plain_project_path_is_relative_to_root() (+2 more)

### Community 343 - "test_incremental_type_stub_ids.py"
Cohesion: 0.19
Nodes (11): _id_collision_partners(), _salted_stub_holders(), _apply(), _identity(), _run(), _shape(), _stored(), test_collision_partners_join_only_the_last_other_stub_holder() (+3 more)

### Community 344 - "test_cluster_ambiguous_scale.py"
Cohesion: 0.13
Nodes (9): _edge_weight_sum(), test_default_scale_demotes_ambiguous_weight(), test_env_override_ignored_when_malformed(), test_env_override_parses_valid_float(), test_graph_input_not_mutated(), test_no_copy_when_no_ambiguous_edges(), test_scale_one_leaves_weights_intact(), test_scale_zero_still_partitions() (+1 more)

### Community 345 - "test_csharp_method_owner_labels.py"
Cohesion: 0.17
Nodes (15): _edges(), _graph(), _labels(), test_bare_label_recognizes_only_method_shapes(), test_extraction_keeps_the_bare_resolver_label(), test_ids_and_edges_match_the_raw_extraction(), test_incremental_rebuild_binds_into_an_unchanged_file(), test_issue_repro_methods_display_their_owning_type() (+7 more)

### Community 346 - "test_elixir_qualified_calls.py"
Cohesion: 0.26
Nodes (16): _calls(), _module(), _qualified(), test_alias_as(), test_aliased_call(), test_dunder_module(), test_external_module_emits_nothing(), test_fully_qualified_call() (+8 more)

### Community 347 - "test_go_builtin_call_targets.py"
Cohesion: 0.18
Nodes (11): builtin_shadow_repo(), _edges_between(), _extract_go(), _label(), _nodes_by_file(), test_builtin_append_does_not_bind_in_file(), test_builtin_append_does_not_bind_to_user_method(), test_go_selector_call_to_shadowing_method_survives() (+3 more)

### Community 348 - "test_go_embedded_method_promotion.py"
Cohesion: 0.23
Nodes (13): _run(), _targets(), test_a_method_of_an_embedded_interface_is_promoted(), test_a_method_of_an_embedded_struct_is_promoted(), test_a_method_promoted_from_another_package_resolves_there(), test_a_method_two_embeddings_deep_is_promoted(), test_an_ambiguous_or_hidden_promotion_stays_unresolved(), test_an_embedding_cycle_terminates() (+5 more)

### Community 349 - "test_install_line_endings.py"
Cohesion: 0.13
Nodes (9): _assert_single_ending(), patched_home(), _seed(), test_always_on_registration_round_trip_preserves_line_endings(), test_md_writer_round_trip_preserves_line_endings(), test_new_instructions_file_is_written_lf(), test_read_keep_newline_reports_and_normalises(), test_strip_graphify_md_section_preserves_line_endings() (+1 more)

### Community 350 - "test_js_extends_require_4688.py"
Cohesion: 0.24
Nodes (13): _calls_targets(), _inherits_targets(), test_bare_exports_assignment_is_not_a_default_export(), test_bare_exports_only_does_not_export_a_default(), test_chained_module_exports_exports_equals_uses_final_rhs(), test_const_require_extends_lands_on_required_class(), test_esm_default_import_extends_still_works(), test_external_require_binds_locally_unlike_external_esm() (+5 more)

### Community 351 - "test_python_inherited_method_calls.py"
Cohesion: 0.18
Nodes (13): _calls(), _hits(), _rebuild_calls(), test_a_base_from_outside_or_not_imported_emits_no_edge(), test_a_parameterized_base_is_walked_like_a_bare_one(), test_chains_the_walk_cannot_order_emit_no_edge(), test_changed_files_rebuild_matches_a_full_build(), test_incremental_extract_matches_a_full_extract() (+5 more)

### Community 352 - "test_python_member_call_language_gate.py"
Cohesion: 0.17
Nodes (17): _caller(), _calls(), _class_with_method(), _member_call(), reset_overrides(), _resolve(), test_extensionless_caller_still_binds_python_class(), test_file_mapped_to_python_by_graphifyrc_still_binds() (+9 more)

### Community 353 - "test_rust_use_self_module.py"
Cohesion: 0.42
Nodes (18): _assert_no_dangling_extraction_edges(), _assert_no_dev_concept(), _build_graph(), _extract_fixture(), _import_targets(), _node_id(), test_coverage_external_serde_self_does_not_bind_local_declared_de(), test_coverage_no_manifest_undeclared_module_file_is_not_linked() (+10 more)

### Community 354 - "test_sourceless_call_targets.py"
Cohesion: 0.18
Nodes (10): _calls(), _extract_tree(), _labelled_edges(), _nodes(), test_constructor_call_survives_same_file_annotation_stub(), test_csharp_new_survives_generic_arg_stub_without_binding_members(), test_csharp_stub_rescued_call_follows_using(), test_source_backed_exception_call_is_preserved() (+2 more)

### Community 355 - "test_swift_protocol_dispatch.py"
Cohesion: 0.21
Nodes (19): _extract(), _find(), _reachable(), test_a_csharp_corpus_is_untouched_by_the_swift_pass(), test_a_kotlin_conformer_of_a_same_named_protocol_is_not_dispatched_to(), test_builtin_protocol_conformance_is_skipped_and_static_requirements_link(), test_chain_through_an_injected_dependency_becomes_reachable(), test_class_conformer_links_when_the_protocol_is_in_the_same_file() (+11 more)

### Community 356 - "manifest.json"
Cohesion: 0.10
Nodes (20): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0001_initial_schema.py, hash, mtime, I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\config.py, hash, mtime, I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\__init__.py, hash (+12 more)

### Community 357 - "test_settings_merge.py"
Cohesion: 0.21
Nodes (10): _run(), _seed(), test_backup_written_before_modify_and_stable_on_reinstall(), test_bom_settings_are_merged_not_clobbered(), test_claude_install_preserves_existing_settings(), test_invalid_json_aborts_without_clobbering(), test_no_backup_on_fresh_install(), test_non_dict_hook_entry_is_preserved_not_fatal() (+2 more)

### Community 358 - "sample.php"
Cohesion: 0.15
Nodes (7): HasName, ApiClient, BaseProcessor, DataProcessor, Loggable, Result, Service

### Community 359 - "select_diagram_nodes"
Cohesion: 0.12
Nodes (11): _count_archetype_keywords(), edge_score(), node_degree_scores(), node_importance(), node_kind(), preferred_edges(), select_diagram_nodes(), add_node() (+3 more)

### Community 360 - "_norm"
Cohesion: 0.09
Nodes (13): _entropy(), _is_label_char(), _norm(), test_bare_ids_in_three_files_keep_one_node_per_file(), test_entropy_empty_string(), test_entropy_normal_label_high(), test_entropy_short_label_low(), test_norm_keeps_combining_marks() (+5 more)

### Community 361 - "test_inherited_field_receivers.py"
Cohesion: 0.15
Nodes (11): _bind_member_field_tables(), _graph(), test_binder_matches_by_label_and_disambiguates_by_file(), test_binder_skips_what_it_cannot_disambiguate(), test_csharp_same_file_inherited_field_types_the_receiver(), test_java_a_redeclared_field_uses_the_nearest_declaration(), test_java_cross_file_inherited_field_types_the_receiver(), test_java_grandparent_field_is_reachable_through_the_chain() (+3 more)

### Community 362 - "extract_c"
Cohesion: 0.16
Nodes (17): extract_c(), test_c_call_edges_have_call_context(), test_c_calls_are_extracted(), test_c_emits_calls(), test_c_finds_functions(), test_c_finds_includes(), test_c_import_edges_have_import_context(), test_c_no_error() (+9 more)

### Community 363 - "_resolve_python_member_calls"
Cohesion: 0.15
Nodes (15): _fold_repeat_call_site(), _resolve_python_member_calls(), _emit_call(), _file_node(), _inherited_method(), _is_python_file(), _key(), _method_of() (+7 more)

### Community 364 - "extract_pascal"
Cohesion: 0.19
Nodes (18): extract_pascal(), add_edge(), add_node(), _declared_names(), _emit_or_report(), _plain_type_name(), _proc_name(), _qualified_pair() (+10 more)

### Community 365 - "_extract_pascal_regex"
Cohesion: 0.10
Nodes (7): _extract_pascal_regex(), _pascal_find_body(), _pascal_split_bases(), _pascal_split_sections(), _pascal_split_uses(), _pascal_strip_comments(), _resolve_pascal_callee_factory()

### Community 366 - "resolve_ruby_member_calls"
Cohesion: 0.15
Nodes (14): _key(), _method_name(), resolve_ruby_member_calls(), _class_by_const_path(), _has_external_method_owner(), _inherited_method(), _promote_inferred(), _segment_path() (+6 more)

### Community 367 - "test_query_names_its_graph.py"
Cohesion: 0.17
Nodes (12): _display_graph_path(), _graph(), _header(), test_a_graph_outside_the_cwd_is_shown_in_full(), test_display_is_absolute_outside_cwd(), test_display_is_relative_under_cwd(), test_display_never_raises_on_a_hostile_path(), test_display_uses_posix_separators() (+4 more)

### Community 368 - "test_sql_oracle_packages.py"
Cohesion: 0.16
Nodes (14): _graph(), test_call_spec_member_has_no_block_to_close(), test_forward_declaration_and_initialization_block(), test_nested_blocks_do_not_end_a_member_early(), test_nested_subprogram_belongs_to_its_member(), test_package_body_members_and_their_tables(), test_package_ddl_in_a_comment_or_string_is_not_recovered(), test_package_heading_variants() (+6 more)

### Community 369 - "test_cpp_type_alias.py"
Cohesion: 0.26
Nodes (14): _extract(), _labels(), _pairs(), test_a_c_style_typedef_of_a_named_struct_is_the_struct(), test_a_member_alias_inside_a_conditional_is_still_a_member(), test_a_reference_from_another_file_lands_on_the_alias(), test_a_same_name_re_export_emits_no_node(), test_a_type_reference_lands_on_the_alias_not_a_function_differing_in_case() (+6 more)

### Community 370 - "test_cross_extension_reexport_self_cycle.py"
Cohesion: 0.22
Nodes (14): _node_id_by_label(), _reexport_like_edges(), test_build_drops_persisted_target_file_from_a_pre_fix_graph(), test_cross_ext_reexport_emits_no_self_loop(), test_cross_ext_reexport_no_phantom_import_cycle(), test_cross_ext_reexport_target_is_the_sibling_node(), test_disambiguation_strips_transient_target_file_hint(), test_graph_json_has_no_target_file_and_no_absolute_path() (+6 more)

### Community 371 - "test_csharp_enclosing_nested_types.py"
Cohesion: 0.39
Nodes (17): _extract(), _node(), _targets(), test_construction_of_a_type_named_in_the_signature(), test_enclosing_nested_type_shadows_namespace_type(), test_enclosing_nested_type_wins_over_using_alias(), test_factory_returning_its_own_nested_type_keeps_the_construction(), test_field_of_out_of_corpus_base_is_not_guessed() (+9 more)

### Community 372 - "test_csharp_member_chain_calls.py"
Cohesion: 0.27
Nodes (18): _calls(), _controller(), _find(), test_chained_receiver_in_one_file_gives_no_self_loop(), test_constructor_calls_are_attributed_to_the_constructor(), test_constructor_typed_parameter_and_this_calls_resolve(), test_element_access_on_array_field_resolves_to_element_type(), test_element_access_on_list_local_resolves() (+10 more)

### Community 373 - "test_elixir_import_resolution.py"
Cohesion: 0.19
Nodes (9): _extract(), _find(), _find_file(), test_alias_resolves_to_the_module_declared_in_another_file(), test_ambiguous_module_name_across_files_yields_no_resolution(), test_genuinely_external_module_stays_unresolved(), test_nested_module_does_not_capture_foreign_use(), test_resolution_survives_incremental_rebuild() (+1 more)

### Community 374 - "test_failed_ast_replacement.py"
Cohesion: 0.15
Nodes (12): _node(), test_a_failed_source_with_saved_records_still_arms_the_shrink_guard(), run(), test_cli_retains_failed_records_updates_healthy_source_and_retries(), run(), test_deliberately_skipped_source_still_replaces_old_nodes(), test_error_payload_does_not_publish_partial_ast_records(), test_failed_sources_are_not_successful_extraction_provenance() (+4 more)

### Community 375 - "test_install_upgrade.py"
Cohesion: 0.15
Nodes (10): _assert_no_report_first(), _assert_query_first(), test_agents_install_upgrades_stale_section(), test_claude_install_upgrades_stale_hook_payload(), test_claude_install_upgrades_stale_section(), test_cursor_install_upgrades_stale_rule(), test_gemini_install_upgrades_stale_section(), test_kiro_install_ships_references_sidecar_and_version_stamp() (+2 more)

### Community 376 - "unittest_mock"
Cohesion: 0.14
Nodes (8): test_install_does_not_bump_other_platforms_stamp(), test_stale_untouched_platform_still_emits_warning(), _project_skill(), test_pi_destinations(), test_pi_install_project_writes_to_pi_skills(), test_pi_install_user_keeps_agent_skills_path(), test_pi_remove_skill_project_resolves_the_same_path(), _user_skill()

### Community 377 - "test_java_type_resolution.py"
Cohesion: 0.29
Nodes (18): _label_edges(), _node_by_id(), test_java_ambiguous_implements_disambiguated_by_import(), test_java_ambiguous_reference_disambiguated_by_import(), test_java_builtin_library_types_not_emitted_as_references(), test_java_cross_file_constructor_call_resolves(), test_java_cross_file_implements_resolves_to_real_def(), test_java_external_annotation_does_not_conflate_with_local_class() (+10 more)

### Community 378 - "test_language_override_lifecycle.py"
Cohesion: 0.18
Nodes (12): manifest(), pending(), reset_overrides(), save(), test_language_transitions_requeue_unchanged_bytes_but_not_unrelated_files(), test_legacy_manifest_stays_warm_until_a_language_override_applies(), test_noop_config_edit_and_partial_save_preserve_only_valid_state(), test_save_uses_explicit_root_not_another_roots_active_override() (+4 more)

### Community 379 - "test_lua_import.py"
Cohesion: 0.17
Nodes (10): _import_edges(), test_lua_assigned_require_still_emits_import_edge(), test_lua_bare_require_emits_import_edge(), test_lua_bare_require_resolves_lua_directory_layout(), test_lua_bare_require_without_parens_double_quotes(), test_lua_bare_require_without_parens_single_quotes(), test_lua_method_style_require_is_not_an_import(), test_lua_multiple_bare_requires_each_emit_an_import_edge() (+2 more)

### Community 380 - "test_php_static_call_resolution.py"
Cohesion: 0.15
Nodes (10): _extract(), test_dynamic_scope_produces_no_phantom_edge(), test_fully_qualified_scope_resolves_by_last_segment(), test_instance_call_resolves_through_the_receivers_declared_type(), test_lowercase_class_name_still_resolves(), test_method_name_case_insensitivity(), test_parent_scope_resolves_through_inheritance(), test_same_namespace_static_call_is_extracted_not_inferred() (+2 more)

### Community 381 - "test_python_builtin_call_shadowing_4989.py"
Cohesion: 0.21
Nodes (9): _calls(), _extract(), test_builtin_exception_passed_by_name_has_no_cross_file_edge(), test_imported_builtin_exception_still_resolves_as_extracted(), test_local_class_with_builtin_name_still_binds_in_file(), test_non_builtin_unimported_name_keeps_existing_inferred_edge(), test_other_symbol_from_same_module_does_not_certify_builtin(), test_plain_module_import_does_not_bind_builtin_name() (+1 more)

### Community 382 - "_run"
Cohesion: 0.10
Nodes (11): _run(), test_cli_node_existence_gate_drops_stale_node_end_to_end(), test_cli_reflect_cold_start_writes_empty_lessons(), test_cli_reflect_end_to_end(), test_cli_reflect_groups_by_community_when_graph_present(), test_cli_reflect_if_stale_reruns_when_labels_newer(), test_cli_reflect_if_stale_skips_when_fresh(), test_cli_reflect_respects_out_flag() (+3 more)

### Community 383 - "test_rust_case_collisions.py"
Cohesion: 0.21
Nodes (11): _edges(), _extract(), _sourced(), test_calls_to_salted_functions_keep_their_in_file_edges(), test_case_only_functions_are_both_salted(), test_cfg_twins_still_share_one_node(), test_forward_reference_to_the_retained_type_lands_on_it(), test_function_and_struct_differing_by_case_are_both_extracted() (+3 more)

### Community 384 - "test_undirected_mutual_call.py"
Cohesion: 0.17
Nodes (13): _build(), _incremental_call_edges(), _terse(), test_callees_see_the_dropped_leg(), test_callers_see_the_dropped_leg(), test_chain_renders_each_hop_in_the_traversed_direction(), test_chain_uses_the_dropped_leg(), test_incremental_rebuild_carries_the_dropped_legs_call_site() (+5 more)

### Community 385 - "test_update_partial_manifest.py"
Cohesion: 0.25
Nodes (13): _bash(), _bash_blocks(), _built_project(), _cases(), _edit_long(), _env(), _one(), _python() (+5 more)

### Community 386 - "test_serve_reload_off_loop.py"
Cohesion: 0.19
Nodes (12): _call_params(), _concurrent(), main(), _read_params(), _send(), _server(), test_concurrent_tool_calls_served_from_current_graph_during_reload(), test_project_call_during_default_reload_answers_its_own_graph() (+4 more)

### Community 387 - "attributes"
Cohesion: 0.11
Nodes (18): description, label, options, placeholder, render, value, body, attributes (+10 more)

### Community 388 - "pr-management.yml"
Cohesion: 0.12
Nodes (18): if, runs-on, steps, jobs, contributor-label, pr-standards, name, on (+10 more)

### Community 389 - "extract_julia"
Cohesion: 0.20
Nodes (16): extract_julia(), add_edge(), add_node(), decl_id(), _def_name(), ensure_named_node(), _func_name_from_signature(), _functor_type_name() (+8 more)

### Community 390 - "shopify_theme_json.py"
Cohesion: 0.18
Nodes (9): _safe_component(), setting_node(), extract_shopify_theme_json(), _is_app(), _is_builtin_section(), is_shopify_theme_json_path(), _place_sections(), _relative_parts() (+1 more)

### Community 391 - "extract_terraform"
Cohesion: 0.19
Nodes (13): extract_terraform(), _add_edge(), _add_node(), _block_parts(), _clean_val_str(), _collect_direct_attributes(), _collect_refs(), _head_and_attrs() (+5 more)

### Community 393 - "_god_node_article"
Cohesion: 0.16
Nodes (11): _community_article(), _god_node_article(), _incident_edges(), _index_md(), _md_link_to(), test_god_node_article_marks_incoming_edges_on_directed_graph(), test_god_node_article_no_direction_marker_on_undirected_graph(), _star() (+3 more)

### Community 394 - "test_4874_jvm_resolution.py"
Cohesion: 0.34
Nodes (16): _affected_labels(), _edge(), _edges(), _extract(), _node(), _sourceless_ids(), test_affected_reaches_dependents_in_both_languages(), test_existing_kotlin_subclass_of_java_base_is_unchanged() (+8 more)

### Community 395 - "test_build_merge_ghost_fold_4955.py"
Cohesion: 0.27
Nodes (17): _merge(), _n(), _save(), test_ambiguous_file_label_is_not_folded(), test_clean_graph_is_untouched(), test_directory_qualified_file_label_folds(), test_document_naming_a_file_is_not_an_unexplained_drop(), test_edge_into_the_ghost_is_repointed_to_the_survivor() (+9 more)

### Community 396 - "test_csharp_enum_members.py"
Cohesion: 0.25
Nodes (15): _extract(), _find(), _labels(), test_a_bare_call_to_a_delegate_field_does_not_bind_to_a_same_named_enum_case(), test_a_member_is_not_a_method(), test_a_namespaced_enum_still_emits_members(), test_a_property_and_an_enum_member_sharing_a_name_stay_separate(), test_an_empty_enum_emits_no_members() (+7 more)

### Community 397 - "test_csharp_overloads.py"
Cohesion: 0.31
Nodes (17): _by_line(), _edges(), _extract(), _id(), test_collapse_keeps_distinct_names_on_one_type_apart(), test_identical_signature_behind_preprocessor_stays_one_node(), test_in_file_and_instance_calls_pick_by_argument_count(), test_interface_overload_implemented_on_a_base_does_not_dispatch_to_a_sibling() (+9 more)

### Community 398 - "_mention_node"
Cohesion: 0.12
Nodes (11): _mention_edge(), _mention_node(), _reference_to_top_level(), test_dropped_folder_doc_with_own_stem_entity_falls_back_to_collapse(), test_entity_described_in_two_documents_collapses_to_one_node(), test_genuine_reference_to_top_level_file_still_collapses(), test_lone_bare_id_without_a_top_level_file_is_left_to_build(), test_reference_evidence_does_not_change_survivors_of_other_collisions() (+3 more)

### Community 399 - "_built"
Cohesion: 0.16
Nodes (15): _built(), _entries(), _hops(), _manifest(), _node(), test_a_dependency_entry_is_connected_to_the_code_that_imports_the_package(), test_a_dependency_has_a_single_node_labelled_with_its_bare_name(), test_a_dependency_named_like_a_local_module_stays_a_namespaced_external_ref() (+7 more)

### Community 400 - "test_graph_invariance.py"
Cohesion: 0.17
Nodes (12): _assert_same(), _build(), builds(), _canonical(), _copy(), _links(), test_checkout_folder_does_not_change_the_graph(), test_every_edge_endpoint_is_a_declared_node() (+4 more)

### Community 401 - "test_imported_export_forwarding.py"
Cohesion: 0.25
Nodes (17): graph_for(), symbol_exports(), test_conflicting_named_exports_do_not_choose_last_definition(), test_conflicting_star_exports_do_not_choose_first_definition(), test_existing_local_declaration_remains_owned(), test_explicit_named_export_overrides_star_ambiguity(), test_export_cycle_does_not_invent_definition(), test_imported_but_not_exported_name_stays_unresolved() (+9 more)

### Community 402 - "test_issue_3405_python_resolution.py"
Cohesion: 0.15
Nodes (8): test_python_async_nested_function(), test_python_deep_nesting(), test_python_local_non_callable_suppression(), test_python_nested_function_node_and_contains(), test_python_nested_function_shadows_module_function(), test_python_nested_recursion(), test_python_nested_sibling_call(), test_python_outer_calls_nested_function()

### Community 403 - "test_python_package_reexport_module_call.py"
Cohesion: 0.23
Nodes (11): _calls(), test_a_function_defined_in_init_still_resolves(), test_a_function_local_import_in_init_is_not_a_reexport(), test_a_name_resolves_to_what_the_package_leaves_it_bound_to(), test_a_reexport_chain_resolves_to_the_defining_module(), test_a_reexported_class_resolves_to_its_definition(), test_a_reexported_function_resolves_to_its_definition(), test_a_symbol_reexported_under_two_names_resolves_through_both() (+3 more)

### Community 404 - "test_ts_inheritance.py"
Cohesion: 0.22
Nodes (12): _has_inherits(), test_class_extends_same_file(), test_class_implements_same_file_interface(), test_imported_class_extends_still_works(), test_interface_extends_generic_base_same_file(), test_interface_extends_imported(), test_interface_extends_multiple_same_file(), test_interface_extends_same_file() (+4 more)

### Community 405 - "scope_semantic_result"
Cohesion: 0.13
Nodes (9): scope_semantic_result(), _item_identity(), _semantic_source_matcher(), normalize_value(), source_identity(), test_scope_semantic_result_drops_out_of_scope_groups(), test_scope_semantic_result_matches_absolute_and_relative_forms(), test_scope_semantic_result_prunes_edges_referencing_dropped_ids() (+1 more)

### Community 406 - "ignored_predicate"
Cohesion: 0.14
Nodes (9): ignored_predicate(), _all_detected(), test_detect_keeps_files_named_like_graphify_installs(), test_detect_keeps_skills_graphify_source_layouts(), test_detect_skips_graphify_skill_for_every_project_platform(), test_detect_skips_installed_graphify_skill(), test_predicate_matches_scan_for_linked_worktree(), test_reconcile_prunes_node_edge_and_hyperedge_owned_by_linked_copy() (+1 more)

### Community 407 - "test_pascal_parse_recovery.py"
Cohesion: 0.17
Nodes (9): _normalize_pascal_compiler_directives(), _normalize_pascal_escaped_string_literals(), _labels(), test_masking_preserves_source_locations(), test_normalizers_are_byte_length_preserving(), test_normalizers_leave_untouched_sources_alone(), test_routine_after_guarded_var_block_survives(), test_routine_after_sql_quoted_literal_survives() (+1 more)

### Community 408 - "_VbCallIndex"
Cohesion: 0.16
Nodes (3): _enclosing_namespaces(), _is_cs_file(), _VbCallIndex

### Community 409 - "resolve_python_import_guided_calls"
Cohesion: 0.11
Nodes (9): existing_edge_pairs(), resolve_python_import_guided_calls(), test_resolve_python_import_guided_calls_emits_extracted_edge(), test_resolve_python_import_guided_calls_metadata_is_sanitized(), test_resolve_python_import_guided_calls_metadata_sanitizes_hostile_alias(), test_resolve_python_import_guided_calls_non_dict_per_file_slot(), test_resolve_python_import_guided_calls_per_file_none_slot(), test_resolve_python_import_guided_calls_per_file_shorter_than_paths() (+1 more)

### Community 410 - "_batch_triggers_rebuild"
Cohesion: 0.13
Nodes (10): _batch_needs_llm_flag(), _batch_triggers_rebuild(), _has_non_code(), test_batch_code_file_still_triggers_rebuild(), test_batch_doc_only_deletion_skips_llm_flag(), test_batch_doc_only_deletion_triggers_rebuild(), test_batch_mixed_deletion_and_modified_doc(), test_batch_modified_doc_only_does_not_rebuild() (+2 more)

### Community 411 - "test_wiki_link_filename_parity.py"
Cohesion: 0.19
Nodes (14): _safe_filename(), test_wiki_safe_filename_caps_bytes_not_characters(), test_wiki_safe_filename_honours_an_explicit_limit(), _assert_every_link_resolves(), _targets(), test_distinct_labels_collapsing_to_one_slug_stay_distinct(), test_link_target_is_the_filename_verbatim(), test_no_link_target_is_percent_encoded() (+6 more)

### Community 412 - "_build"
Cohesion: 0.22
Nodes (10): _build(), _cross_repo_calls(), _merge(), _parked(), test_a_java_build_parks_the_call_and_the_merge_finishes_it(), test_cpp_call_conditions_survive_parking_and_merge(), test_each_language_parks_the_call_and_the_merge_finishes_it(), test_extraction_parks_the_argument_count() (+2 more)

### Community 413 - "TDM"
Cohesion: 0.12
Nodes (11): TDataModule, Caller, TForm, TCallerForm, Run(), Shared(), Data, TObject (+3 more)

### Community 414 - "test_cpp_forward_receiver_completion.py"
Cohesion: 0.31
Nodes (15): _calls(), _extract(), test_a_definition_in_an_unincluded_same_named_namespace_is_not_completion(), test_a_definition_included_after_the_call_is_not_completion(), test_a_forward_base_is_not_completed_after_the_derived_declaration(), test_a_linkage_wrapper_does_not_change_an_includes_lexical_scope(), test_a_namespace_injected_definition_does_not_complete_an_outer_type(), test_base_alias_completion_stops_at_the_base_specifier() (+7 more)

### Community 415 - "test_dedup_shrink_refuses_force_write.py"
Cohesion: 0.22
Nodes (11): _arm(), _corpus(), _node_ids(), _notes(), _run(), test_a_deleted_file_still_writes(), test_allow_dedup_shrink_writes_the_smaller_graph(), test_complete_run_refuses_a_same_file_dedup_shrink() (+3 more)

### Community 416 - "test_go_type_alias.py"
Cohesion: 0.28
Nodes (13): _extract_file(), _labels(), _pairs(), test_a_case_distinct_alias_and_type_stay_separate(), test_a_method_on_an_alias_receiver_hangs_off_the_alias_declaration(), test_a_re_export_alias_emits_no_node(), test_a_reference_from_another_file_of_the_package_lands_on_the_alias(), test_a_same_name_re_export_alias_resolves_to_the_original() (+5 more)

### Community 417 - "test_indirect_call_external_import_shadow.py"
Cohesion: 0.22
Nodes (10): _extract_js_dir(), _rels(), test_aliased_import_shadows_the_local_name_only(), test_external_default_import_emits_no_indirect_call(), test_external_import_shadow_does_not_bind_to_a_same_named_local_callable(), test_external_named_import_emits_no_indirect_call(), test_external_namespace_import_emits_no_indirect_call(), test_relative_import_still_resolves() (+2 more)

### Community 418 - "test_indirect_dispatch_module_attr.py"
Cohesion: 0.32
Nodes (14): _edges(), _extract(), _id(), _pairs(), test_a_direct_call_is_not_duplicated_as_an_indirect_one(), test_a_file_level_import_of_the_same_function_does_not_hide_the_edge(), test_a_table_listed_before_the_direct_call_does_not_hide_it(), test_both_spellings_in_one_table_give_one_edge() (+6 more)

### Community 419 - "test_js_member_collisions.py"
Cohesion: 0.26
Nodes (14): _calls(), _extract(), _members(), test_call_edges_go_to_the_right_member(), test_callers_reach_the_right_member(), test_cross_file_call_matching_no_member_exactly_is_not_guessed(), test_cross_file_loose_match_with_a_single_candidate_is_unchanged(), test_cross_file_ts_typed_receiver_hits_each_member() (+6 more)

### Community 420 - "test_objc_category_interfaces.py"
Cohesion: 0.24
Nodes (9): _calls(), _label(), _nodes_labelled(), test_objc_category_method_is_reachable_from_another_class(), test_objc_class_extension_folds_into_the_base_class(), test_objc_class_split_across_header_and_impl_dirs_resolves_members(), test_objc_non_category_interface_in_a_plus_named_file_is_untouched(), test_objc_same_named_categories_in_different_directories_stay_distinct() (+1 more)

### Community 421 - "test_pin_hash_seed.py"
Cohesion: 0.15
Nodes (9): _run_probe(), test_does_not_reexec_for_unrelated_commands(), test_does_not_reexec_when_already_set(), test_does_not_reexec_while_pytest_current_test_is_set(), test_does_not_reexec_with_no_subcommand(), test_reexec_does_not_depend_on_argv0_being_a_runnable_script(), test_reexec_waits_and_propagates_exit_code_on_windows(), test_reexecs_for_hash_sensitive_commands_when_unset() (+1 more)

### Community 422 - "test_rust_impl_method_collisions.py"
Cohesion: 0.24
Nodes (10): _edges(), _extract(), _sourced(), test_associated_const_colliding_with_a_method_name_also_splits(), test_calls_from_each_colliding_method_bind_to_its_own_body(), test_case_only_methods_are_both_salted(), test_collision_split_across_two_impl_blocks_of_one_type(), test_methods_differing_by_underscore_get_separate_nodes() (+2 more)

### Community 423 - "test_ts_decorators.py"
Cohesion: 0.29
Nodes (13): _class_nid(), _has_deco(), _method_nid(), test_class_decorator_on_exported_class(), test_class_decorator_on_plain_class(), test_external_decorator_stub_disambiguated_per_file(), test_field_decorator_attributes_to_class(), test_method_decorator_attributes_to_method() (+5 more)

### Community 424 - "Window"
Cohesion: 0.13
Nodes (16): MoneyConverter, TaxConverter, Invoice.Tax, Order.Total, User.Name, ModeText, RootPanel, SaveButton (+8 more)

### Community 425 - "TDataProcessor"
Cohesion: 0.14
Nodes (7): IProcessor, TObject, SampleUnit, TBaseProcessor, TDataProcessor, Process(), Reset()

### Community 426 - "sample.go"
Cohesion: 0.17
Nodes (9): BaseProcessor, DataProcessor, Logger, Reader, ReaderLogger, Result, Server, main() (+1 more)

### Community 427 - "welcome.yml"
Cohesion: 0.12
Nodes (16): types, jobs, welcome, name, on, issues, pull_request_target, permissions (+8 more)

### Community 428 - "label_communities_by_hub"
Cohesion: 0.21
Nodes (12): community_member_sigs(), label_communities_by_hub(), _g(), test_absent_members_fall_back_to_placeholder(), test_community_member_sigs_are_deterministic_and_order_independent(), test_community_member_sigs_change_when_membership_changes(), test_labels_by_highest_degree_hub(), test_multiple_communities_each_get_their_own_hub() (+4 more)

### Community 429 - "Path"
Cohesion: 0.16
Nodes (7): _default_locale(), _inside(), _metafield_defs(), _read_theme_json(), _settings_schema(), _strip_json_comments(), _theme_sources()

### Community 430 - "extract_r"
Cohesion: 0.36
Nodes (16): extract_r(), add_class(), add_class_members(), add_edge(), add_node(), argument_value(), binding(), binding_id() (+8 more)

### Community 431 - "extract_sql"
Cohesion: 0.29
Nodes (14): _clean_ident(), extract_sql(), _add_edge(), _add_node(), _is_temp(), _obj_name(), _obj_ref_node(), _read() (+6 more)

### Community 432 - "test_install_hook_identity.py"
Cohesion: 0.18
Nodes (10): _is_graphify_hook_command(), _is_graphify_hook_entry(), _groups(), _has_graphify(), test_graphify_commands_are_recognised(), test_install_removes_legacy_bash_hook_and_stays_idempotent(), test_other_commands_are_not_recognised(), test_strip_drops_only_emptied_groups_and_passes_malformed_through() (+2 more)

### Community 433 - "test_ollama_ctx_sizing.py"
Cohesion: 0.16
Nodes (9): _estimate_prompt_tokens(), _ollama_request_extras(), _no_env_override(), test_chinese_chunk_gets_room_for_its_tokens(), test_estimate_counts_non_latin_chars_as_tokens(), test_estimate_unchanged_for_accented_latin(), test_estimate_unchanged_for_english_and_code(), test_extraction_call_sizes_for_its_system_prompt() (+1 more)

### Community 434 - "fetch_worktrees"
Cohesion: 0.15
Nodes (3): fetch_worktrees(), TestFetchWorktrees, TestSubprocessOutputEncoding

### Community 435 - "DataProcessor"
Cohesion: 0.18
Nodes (6): DataProcessor, Owner, Workers, IProcessor, Processor, Result

### Community 436 - "test_erlang_extractor.py"
Cohesion: 0.22
Nodes (10): _edge_labels(), test_erlang_attributes_includes_and_remote_calls(), test_erlang_call_inside_anonymous_fun_still_captured(), test_erlang_direct_call_stays_a_call_not_indirect(), test_erlang_fixture_uses_normal_extract_path(), test_erlang_functions_resolve_by_name_and_arity(), test_erlang_local_fun_reference_links_to_the_function(), test_erlang_local_fun_reference_respects_arity() (+2 more)

### Community 437 - "test_cpp_member_declaration_identity.py"
Cohesion: 0.35
Nodes (14): _extract(), _members(), test_class_forward_beside_an_uncertain_owner_still_blocks_the_member_fold(), test_incremental_updates_recheck_member_proofs_and_keep_incoming_calls(), test_literal_return_shapes_and_conventional_guards_are_supported(), test_reconciled_body_binds_its_own_member_before_a_same_named_free_function(), test_same_file_mismatched_signatures_keep_both_uncertain_records(), test_same_file_pair_keeps_both_exact_syntax_records() (+6 more)

### Community 438 - "_calls"
Cohesion: 0.12
Nodes (13): _calls(), test_cross_file_receiver_resolves(), test_local_var_receiver_resolves(), test_method_absent_on_type_emits_no_edge(), test_method_chained_off_new_expression_resolves(), test_namespace_ambiguous_without_using_bails(), test_null_conditional_cross_file_receiver_resolves(), test_out_var_receiver_stays_unbound() (+5 more)

### Community 439 - "test_elixir_unqualified_call_scope.py"
Cohesion: 0.21
Nodes (8): _cross_file_calls(), test_call_without_import_or_use_does_not_bind(), test_dsl_call_does_not_bind_to_an_unrelated_same_named_def(), test_import_is_scoped_to_the_module_that_declares_it(), test_imported_and_used_module_calls_still_resolve(), test_imported_call_survives_incremental_rebuild(), test_same_file_own_module_call_still_resolves(), test_same_file_sibling_module_does_not_steal_a_bare_call()

### Community 440 - "test_go_interface_methods.py"
Cohesion: 0.24
Nodes (9): _extract(), _methods_of(), _signature_refs(), test_case_only_interface_methods_keep_separate_signature_owners(), owned_refs(), test_interface_embedding_still_produces_a_heritage_edge(), test_interface_method_is_distinct_from_a_concrete_method(), test_interface_method_requirements_are_extracted() (+1 more)

### Community 441 - "test_js_incremental_barrel_retarget.py"
Cohesion: 0.28
Nodes (10): _edges(), _run(), test_barrel_only_the_graph_still_names_matches_full_build(), test_barrel_that_stops_reexporting_matches_full_build(), write(), test_module_that_first_becomes_a_barrel_matches_full_build(), plain(), test_retargeted_barrel_matches_full_build() (+2 more)

### Community 442 - "test_no_dedup_flag.py"
Cohesion: 0.22
Nodes (10): _assert_spied(), _capture_dedup(), _corpus(), _run(), test_dedup_is_on_by_default(), test_no_dedup_conflicts_with_dedup_llm(), test_no_dedup_flag_disables_dedup(), test_no_dedup_preserves_fuzzy_near_duplicates_but_dedup_merges_them() (+2 more)

### Community 443 - "test_package_json_subpath_imports.py"
Cohesion: 0.25
Nodes (12): _adonis_tree(), _cid(), _targets(), test_condition_object_target(), test_exact_key_and_no_prefix_match(), test_external_target_is_left_to_external_handling(), test_longest_literal_prefix_wins(), test_no_imports_field_is_a_noop() (+4 more)

### Community 444 - "test_php_class_const_initializer_refs.py"
Cohesion: 0.17
Nodes (8): _const_refs(), test_const_value_scope_member_is_referenced(), test_method_body_reference_still_works(), test_parameter_default_scope_member_is_referenced(), test_promoted_constructor_parameter_default_is_referenced(), test_property_default_scope_member_is_referenced(), test_qualified_scope_resolves_to_local_class(), test_self_static_parent_scope_emits_no_spurious_edge()

### Community 445 - "test_php_member_collisions.py"
Cohesion: 0.29
Nodes (13): _calls(), _extract(), _members(), test_both_methods_are_nodes_with_distinct_ids(), test_calls_bind_to_the_right_method_and_no_self_loop(), test_external_call_binds_to_the_public_method(), test_interface_enum_and_abstract_bodies(), test_method_names_are_case_insensitive() (+5 more)

### Community 446 - "test_python_parse_handoff.py"
Cohesion: 0.16
Nodes (6): _rationale_nodes(), test_handoff_result_matches_a_separate_reparse(), test_slot_is_empty_after_every_extraction(), test_slot_is_empty_even_when_the_rationale_pass_is_skipped(), _without_handoff(), _write()

### Community 447 - "test_semantic_similarity.py"
Cohesion: 0.18
Nodes (12): _make_extraction_with_semantic_edge(), _make_graph_with_semantic_edge(), _make_report_with_semantic_surprise(), _make_two_edge_graph(), test_report_no_semantic_tag_for_other_relations(), test_report_renders_semantically_similar_tag(), test_report_semantic_tag_on_correct_line(), test_semantic_edge_confidence_score_preserved() (+4 more)

### Community 448 - "test_ts_indexed_access_properties.py"
Cohesion: 0.17
Nodes (9): _calls(), _methods(), test_indexed_access_applied_generic_inherited_interfaces_and_fail_closed(), test_indexed_access_callable_properties_across_interfaces_and_aliases(), test_indexed_access_escaped_string_literal_keys_and_fail_closed(), test_indexed_access_fail_closed_cases_and_member_salting(), test_indexed_access_inherited_interface_members_and_shadowing(), test_indexed_access_property_on_interface_links_typed_call() (+1 more)

### Community 449 - "test_typescript_enum_members.py"
Cohesion: 0.32
Nodes (15): _extract(), _find(), _labels(), test_a_bare_member_becomes_a_node(), test_a_class_property_identifier_is_not_read_as_an_enum_member(), test_a_const_enum_emits_members(), test_a_quoted_member_uses_its_name_not_the_literal(), test_a_string_valued_enum_still_emits_members() (+7 more)

### Community 450 - "AsyncHTTPTransport"
Cohesion: 0.12
Nodes (3): URL, AsyncBaseTransport, AsyncHTTPTransport

### Community 451 - "DataProcessor"
Cohesion: 0.17
Nodes (7): ErrorCode, GAME_DONE, OK, BaseProcessor, DataProcessor, Processor, Result

### Community 452 - "UserControl"
Cohesion: 0.17
Nodes (9): Email, RefreshCommand, ToolkitViewModel, Email, RefreshCommand, SaveCommand, UserName, ToolkitView (+1 more)

### Community 453 - "Window"
Cohesion: 0.17
Nodes (8): GraphifyDemo, SaveButton, UserNameBox, Window, UserName, MainWindow, Button, TextBox

### Community 454 - "_semantic_id_remap"
Cohesion: 0.17
Nodes (8): _semantic_id_remap(), test_semantic_rekey_relative_vs_absolute_source_file(), test_build_from_json_with_root_level_concept_node(), test_normal_semantic_remap_still_works(), test_semantic_id_remap_bare_file_node_is_idempotent(), test_semantic_id_remap_is_idempotent_when_stem_contains_legacy_stem(), test_semantic_id_remap_root_equal_source_file_no_crash(), test_semantic_id_remap_still_migrates_genuine_legacy_id()

### Community 455 - "pick_text"
Cohesion: 0.13
Nodes (8): _describe_node(), generate_section_intro(), is_zh(), label_for_community(), pick_text(), _report_highlights(), section_keywords(), _suggest_tag()

### Community 456 - "typescript_tags.py"
Cohesion: 0.23
Nodes (7): _normalize_ts_tag_and_import_annotations(), _ts_import_is_code(), _comparison_type_spans(), mask_ts_tag_type_arguments(), _mask_type_spans(), _repair_template_openings(), _template_at()

### Community 457 - "_resolve_java_member_calls"
Cohesion: 0.23
Nodes (13): _resolve_java_member_calls(), _chain_type(), _inherited_field_type(), _inherited_method(), _jvm_bases(), key(), _method_on_type_or_bases(), _one() (+5 more)

### Community 458 - "extract_lazarus_form"
Cohesion: 0.16
Nodes (12): extract_lazarus_form(), _edges_with_relation(), _node_id_by_label(), test_dfm_event_inside_inherited_block_scoped_to_it(), test_dfm_inherited_and_inline_blocks_nest_like_object(), test_lfm_event_edges_have_event_context(), test_lfm_event_inside_inherited_block_scoped_to_it(), test_lfm_inherited_and_inline_blocks_nest_like_object() (+4 more)

### Community 459 - "graphify/__init__.py"
Cohesion: 0.15
Nodes (7): _make_extraction(), _run_and_count_path_calls(), test_build_from_json_caches_edge_source_file_suffixes(), _reference_suffix(), test_effective_suffix_matches_reference(), test_effective_suffix_still_reads_overrides_per_call(), test_memo_cwd_is_empty_absolute_and_cwd_relative()

### Community 460 - "compute_pr_impact"
Cohesion: 0.20
Nodes (4): compute_pr_impact(), _index_file_communities(), _parse_community_id(), TestComputePrImpact

### Community 461 - "_make_scip_node_id"
Cohesion: 0.12
Nodes (8): _make_scip_node_id(), test_make_scip_node_id_deterministic(), test_make_scip_node_id_empty_after_sanitisation_falls_back(), test_make_scip_node_id_source_file_affects_hash(), test_make_scip_node_id_special_characters_are_sanitised(), test_make_scip_node_id_symbol_affects_hash(), test_make_scip_node_id_with_hash_separator(), test_make_scip_node_id_without_hash()

### Community 462 - "test_astro_import_ids.py"
Cohesion: 0.23
Nodes (8): _assert_no_root_slug(), _astro_paths(), _astro_project(), test_astro_absolute_inputs_no_ghost_import_nodes(), test_astro_relative_inputs_keep_canonical_ids(), test_astro_unresolved_relative_import_id_still_portable(), test_svelte_absolute_inputs_no_ghost_import_nodes(), _write()

### Community 463 - "test_cpp_std_stubs.py"
Cohesion: 0.29
Nodes (11): _by_id(), _project_symbol(), _refs(), _run(), _targets(), test_a_local_type_named_like_a_std_one_does_not_capture_the_std_reference(), test_a_project_type_in_a_project_namespace_still_resolves(), test_leading_global_scope_and_nested_std_namespaces_are_covered() (+3 more)

### Community 464 - "test_csharp_extension_metadata.py"
Cohesion: 0.29
Nodes (13): _call(), _extract(), _line_of(), _meta_by_line(), test_chained_receiver_is_still_untyped(), test_generic_extended_type_keeps_name_and_arity(), test_object_extension_is_recorded_as_the_wildcard_type(), test_open_generic_extension_is_marked_as_a_type_parameter() (+5 more)

### Community 465 - "_find"
Cohesion: 0.12
Nodes (12): _find(), test_base_receiver_resolves_to_base_class_method(), test_case_pattern_receiver_resolves(), test_cross_method_name_reuse_does_not_poison(), test_field_receiver_resolves_to_declared_type_not_bare_match(), test_is_not_pattern_receiver_resolves(), test_is_pattern_receiver_resolves(), test_namespace_using_directive_disambiguates_receiver_type() (+4 more)

### Community 466 - "test_dts_extensionless_import.py"
Cohesion: 0.19
Nodes (13): file_node(), importer_edges(), test_declaration_directory_index_resolves(), test_directory_index_keeps_precedence_over_sibling_declaration(), test_dynamic_import_links_to_declaration(), test_existing_implementation_keeps_precedence(), test_explicit_js_specifier_does_not_resolve_to_declaration(), test_issue_alias_and_relative_imports_reach_affected_cli() (+5 more)

### Community 467 - "_parse_html_fragment"
Cohesion: 0.13
Nodes (7): _parse_html_fragment(), _run_sidebar_harness(), _sidebar_tip_graph_html(), test_to_html_legend_label_escaped_once_without_title(), test_to_html_legend_row_hover_shows_label_anywhere_but_count(), test_to_html_sidebar_tooltip_shows_truncated_text_and_node_counts(), test_to_html_sidebar_tooltip_stays_inside_viewport_near_edges()

### Community 468 - "test_extract_incremental_dynamic_import_stubs.py"
Cohesion: 0.42
Nodes (11): _cold(), _corpus(), _extract(), _shape(), test_a_deleted_scanned_file_is_still_pruned(), test_a_missing_manifest_keeps_the_placeholder(), test_a_non_string_source_file_in_graph_json_does_not_crash(), test_a_removed_referrer_takes_the_placeholder_with_it() (+3 more)

### Community 469 - "test_global_add_tag_inference.py"
Cohesion: 0.25
Nodes (11): _manifest(), _nodes(), _run(), store(), test_a_nameless_repo_dir_degrades_to_repo(), test_bare_graph_path_gets_a_non_empty_tag(), test_explicit_as_tag_still_wins(), test_relative_path_infers_from_the_resolved_repo_dir() (+3 more)

### Community 470 - "test_go_interface_dispatch.py"
Cohesion: 0.25
Nodes (13): _extract(), _find(), _reachable(), test_a_non_go_interface_is_untouched(), test_a_type_missing_one_method_does_not_implement(), test_embedded_interface_methods_are_required(), test_empty_interface_is_ignored(), test_interface_embedding_an_external_interface_is_skipped() (+5 more)

### Community 471 - "test_graph_equals_form_cli.py"
Cohesion: 0.34
Nodes (11): _graph_arg(), _run(), _run_ok(), test_cluster_only_reads_the_selected_graph(), test_diagnose_reads_the_selected_graph(), test_export_exports_the_selected_graph(), test_graph_equals_form_selects_the_graph(), test_graph_space_form_still_selects_the_graph() (+3 more)

### Community 472 - "test_hook_chain_survives_skip.py"
Cohesion: 0.29
Nodes (10): _install_with_trailer(), _repo(), _run(), test_a_non_branch_checkout_still_runs_what_follows(), test_a_preexisting_hook_before_the_block_still_runs_first(), test_a_rebase_in_progress_still_runs_what_follows(), test_a_skipped_checkout_hook_still_runs_what_follows(), test_a_skipped_post_commit_still_runs_what_follows() (+2 more)

### Community 473 - "test_loose_sibling_import_resolution.py"
Cohesion: 0.17
Nodes (7): _edge_set(), test_aliased_import_resolves_member_call(), test_bare_stdlib_import_does_not_bind_to_same_stem_sibling(), test_non_stdlib_sibling_still_repoints_control(), test_primary_regression_loose_sibling_import_and_call(), test_same_name_modules_in_separate_loose_directories(), test_scan_root_parity()

### Community 474 - "test_minimax_install.py"
Cohesion: 0.20
Nodes (7): _project_skill(), test_minimax_destinations(), test_minimax_install_project_writes_to_dot_minimax_skills(), test_minimax_install_user_writes_to_minimax_skills(), test_minimax_project_install_branch_is_skill_only(), test_minimax_remove_skill_project_resolves_the_same_path(), _user_skill()

### Community 475 - "test_objc_method_collisions.py"
Cohesion: 0.33
Nodes (10): _calls(), _ids_by_label(), _one(), test_calls_from_each_colliding_method_bind_to_its_own_body(), test_case_only_methods_are_both_salted(), test_net_shrink_from_removing_one_colliding_method_is_not_lost(), test_non_colliding_methods_keep_their_plain_ids(), test_protocol_declarations_collide_too() (+2 more)

### Community 476 - "test_objc_property_ivar_receivers.py"
Cohesion: 0.33
Nodes (11): _call_edges(), _label(), test_objc_ambiguous_field_type_emits_no_edge(), test_objc_dotted_class_receiver_fabricates_nothing(), test_objc_generic_and_protocol_typed_properties_are_never_recorded(), test_objc_header_ivar_block_receiver_resolves(), test_objc_ivar_receiver_resolves(), test_objc_local_receiver_and_alloc_reference_unchanged() (+3 more)

### Community 477 - "test_php_receiver_member_calls.py"
Cohesion: 0.31
Nodes (14): _calls(), _greet_edge(), test_a_class_from_another_language_never_answers_a_php_receiver(), test_a_longer_chain_resolves_to_nothing(), test_a_new_binding_types_an_unannotated_local(), test_a_nullable_property_type_still_names_one_class(), test_a_promoted_constructor_parameter_types_the_receiver(), test_a_static_call_keeps_its_own_path() (+6 more)

### Community 478 - "test_python_enclosing_scope_shadow.py"
Cohesion: 0.46
Nodes (13): _indirect(), _nid(), test_captured_variable_does_not_bind_to_a_nested_function_elsewhere_5658(), test_class_body_names_do_not_shadow_in_methods_5658(), test_comprehension_target_does_not_shadow_in_a_nested_function_5658(), test_enclosing_parameter_and_local_shadow_module_functions_elsewhere_5658(), test_free_name_in_a_nested_function_still_resolves_5658(), test_global_declaration_in_a_middle_function_hides_an_outer_local_5658() (+5 more)

### Community 479 - "test_python_external_import_calls.py"
Cohesion: 0.36
Nodes (11): _calls(), test_external_import_does_not_bind_to_an_unchanged_symbol(), test_external_import_does_not_call_same_named_local_symbol(), test_function_local_import_is_not_a_package_reexport(), test_function_local_import_shadows_module_alias(), test_importing_another_symbol_from_decoy_module_is_not_call_evidence(), test_internal_import_in_classmethod_is_preserved(), test_internal_import_still_resolves_to_its_declared_module() (+3 more)

### Community 480 - "test_python_type_alias.py"
Cohesion: 0.31
Nodes (11): _extract(), _labels(), _pairs(), test_a_bare_same_name_re_export_keeps_references_on_the_original(), test_a_reference_from_another_module_lands_on_the_alias(), test_a_same_name_re_export_emits_no_node(), test_an_alias_and_a_function_that_fold_to_one_id_stay_separate(), test_annotations_reference_the_local_aliases() (+3 more)

### Community 481 - "test_resolution_collision_index.py"
Cohesion: 0.17
Nodes (7): _build(), _CountingList, _old_collision_aware(), _run(), test_passes_over_nodes_do_not_grow_with_uses(), iterations(), test_same_caller_as_the_old_scan()

### Community 482 - "test_shrink_guard_replaced_sources.py"
Cohesion: 0.26
Nodes (11): _ids(), _llm(), _run_cli(), _saved(), _sem(), test_extract_edit_with_new_ids_and_omitted_file_writes(), test_pruned_source_is_not_lost(), test_reextracted_source_with_new_ids_is_not_lost() (+3 more)

### Community 483 - "Path"
Cohesion: 0.12
Nodes (9): test_bash_call_resolver_emits_call_edges_from_sourced_files(), test_bash_call_resolver_emits_source_edges(), test_bash_call_resolver_skips_ambiguous_multiple_candidates(), test_bash_call_resolver_skips_existing_pair(), test_bash_call_resolver_skips_non_bash_raw_calls(), test_bash_caller_var_multicaller_conflict_poison_agreement_and_cycle(), test_bash_sibling_libraries_sourced_by_same_entry_resolve_cross_calls(), test_bash_sibling_pool_precedence_multipool_ambiguity_and_isolation() (+1 more)

### Community 484 - "test_repeated_python_calls_keep_all_sites_and_real_missing_callers"
Cohesion: 0.13
Nodes (9): _label_clash_graph(), _module_graph(), _recursive_graph(), test_chain_finds_a_path_back_to_a_recursive_start(), test_chain_to_self_without_recursion_has_no_path(), test_importers_accepts_a_dotted_module_name(), test_importers_dotted_module_matches_whole_components_only(), test_importers_ignores_a_symbol_named_like_the_file() (+1 more)

### Community 485 - "test_ts_object_alias_methods.py"
Cohesion: 0.22
Nodes (12): _method_edges(), test_alias_method_calls_require_a_typed_receiver(), test_alias_methods_do_not_supply_a_base_class(), test_ambient_import_only_shadows_its_own_module_body(), test_exported_readonly_shadows_across_reopened_namespaces(), test_imported_alias_callable_properties_resolve_to_distinct_members(), test_object_type_aliases_keep_direct_callable_properties(), test_object_type_aliases_keep_direct_method_signatures() (+4 more)

### Community 486 - "test_ts_typed_template_and_annotation.py"
Cohesion: 0.19
Nodes (8): test_generic_tagged_templates_recover_after_misparsed_opening(), test_generic_tagged_templates_resolve_import_alias_and_interpolation(), test_import_qualified_annotation_keeps_export_and_calls(), test_multiline_type_preserves_offsets_and_line_numbers(), test_tagged_template_keeps_later_declarations_and_calls(), test_type_import_does_not_hide_real_dynamic_import_after_unicode(), test_type_import_offsets_survive_newlines_and_bom(), test_typed_tag_candidate_scan_has_no_catastrophic_backtracking()

### Community 487 - "AccountService"
Cohesion: 0.15
Nodes (7): delete, insert, update, AccountService, AccountStatus, Account, Notifiable

### Community 488 - "test_extract_js_resolution_inputs.py"
Cohesion: 0.26
Nodes (8): _local_caller_edges(), _point_to(), _run(), test_extract_rechecks_lockfile_but_keeps_ordinary_edits_incremental(), test_extract_refreshes_cached_astro_imports(), test_extract_refreshes_unchanged_typescript_importers(), test_extract_retries_incomplete_refresh_after_deleting_last_config(), typescript_project()

### Community 489 - "feature_request.yml"
Cohesion: 0.13
Nodes (14): description, label, options, value, body, attributes, id, type (+6 more)

### Community 490 - "bench_extract.py"
Cohesion: 0.19
Nodes (7): clear_cache(), _count_by_ext(), _format_languages(), main(), _run_extraction(), test_clear_cache(), test_clear_cache_removes_deep_namespace()

### Community 491 - "_bash_invokes_search"
Cohesion: 0.24
Nodes (10): _bash_invokes_search(), _sed_awk_in_place(), test_a_heredoc_body_mentioning_search_tools_stays_quiet(), test_a_search_after_a_heredoc_still_fires(), test_an_unterminated_heredoc_cannot_fire_from_its_body(), test_prose_and_lookalikes_stay_quiet(), test_quoted_command_names_do_not_fire(), test_real_searches_fire() (+2 more)

### Community 492 - "test_csharp_partial_classes.py"
Cohesion: 0.21
Nodes (10): _merge_csharp_partial_class_nodes(), _assembly_of_dir(), _assembly_of_node(), _merge(), _partial_half(), _self_calls(), test_merge_does_not_dedup_edges_it_never_rewrote(), test_merge_drops_only_the_self_loops_it_creates() (+2 more)

### Community 493 - "_park_unresolved_member_call"
Cohesion: 0.17
Nodes (10): _park_unresolved_member_call(), _resolve_objc_member_calls(), _defines_selector(), _key(), _park_absent(), _resolve_member_target(), _resolve_swift_member_calls(), _key() (+2 more)

### Community 494 - "extract_fortran"
Cohesion: 0.25
Nodes (11): _cpp_preprocess(), extract_fortran(), add_edge(), add_node(), emit_signature_refs(), ensure_named_node(), _fortran_name(), _type_bound_impl_name() (+3 more)

### Community 495 - "resolve_solidity_inherited_calls"
Cohesion: 0.30
Nodes (13): _c3_linearization(), linearize(), resolve_solidity_inherited_calls(), attached_functions(), find(), linearization(), meta(), reachable() (+5 more)

### Community 496 - "extract_vbnet"
Cohesion: 0.23
Nodes (11): _declared_type(), extract_vbnet(), add_data_member(), add_edge(), add_node(), method_locals(), declare(), process_type() (+3 more)

### Community 497 - "_install_kilo_plugin"
Cohesion: 0.26
Nodes (9): _install_kilo_plugin(), _plugin_uri(), _seed(), test_bom_prefixed_kilo_json_is_merged_not_clobbered(), test_non_object_kilo_json_aborts_without_clobbering(), test_uninstall_leaves_unparseable_kilo_json_untouched(), test_unparseable_kilo_json_aborts_without_clobbering(), test_unparseable_kilo_jsonc_does_not_spawn_a_partial_kilo_json() (+1 more)

### Community 498 - "_write_version_stamp"
Cohesion: 0.17
Nodes (6): _write_version_stamp(), test_write_version_stamp_ignores_precreated_predictable_tmp_symlink(), test_write_version_stamp_is_atomic_and_cleans_tmp(), test_write_version_stamp_permissions_without_touching_umask(), test_write_version_stamp_preserves_existing_on_replace_failure(), test_write_version_stamp_replaces_symlink_instead_of_following()

### Community 499 - "test_js_incremental_shadowing_module.py"
Cohesion: 0.23
Nodes (7): _js_module_keys(), _js_shadowed_importers(), _run(), _shape(), test_added_file_selects_only_importers_of_the_same_import_path(), test_importer_follows_added_file_that_takes_over_its_import(), _write()

### Community 500 - "DataProcessor"
Cohesion: 0.23
Nodes (13): math_pkg, new, reset, leaf, Payload, BaseProcessor, Config, DataProcessor (+5 more)

### Community 501 - "sample.json"
Cohesion: 0.16
Nodes (14): axios, react, typescript, dependencies, axios@^1.6.0, react@^18.0.0, devDependencies, typescript@^5.0.0 (+6 more)

### Community 502 - "test_cloud_cta.py"
Cohesion: 0.29
Nodes (11): _clear_optout(), _PipeBuf, _run(), test_cta_large_graph_sells_pro_not_the_free_plan(), test_cta_prints_on_a_tty(), test_cta_respects_the_opt_out_env_vars(), test_cta_scale_threshold_is_the_boundary(), test_cta_shows_on_builds_1_5_20_then_quiet() (+3 more)

### Community 503 - "test_cpp_preprocess.py"
Cohesion: 0.20
Nodes (7): _capture_cpp_call(), _read_secret_from(), test_absolute_include_cannot_read_host_file(), test_cpp_preprocess_feeds_stdin_and_passes_no_file_path(), test_macro_expansion_still_works(), test_relative_traversal_include_cannot_escape_the_corpus(), test_same_directory_include_also_stripped()

### Community 504 - "test_cross_repo_shared_types.py"
Cohesion: 0.28
Nodes (11): _merge(), _run(), test_a_type_with_no_namespace_is_not_linked(), test_non_type_nodes_are_not_linked(), test_same_name_in_different_namespaces_is_not_linked(), test_same_namespace_and_name_across_repos_are_linked(), test_same_namespace_and_name_link_even_when_the_declarations_drift(), test_sourceless_stub_is_not_linked() (+3 more)

### Community 505 - "test_csharp_field_generic_args.py"
Cohesion: 0.21
Nodes (9): _refs(), test_bare_type_parameter_is_not_fabricated(), test_field_generic_argument_produces_edge(), test_field_matches_property_behaviour(), test_multiple_declarators_share_the_type(), test_nested_generic_arguments(), test_plain_field_still_links(), test_predefined_types_are_not_fabricated() (+1 more)

### Community 506 - "_find"
Cohesion: 0.21
Nodes (9): _find(), test_cross_half_unqualified_call_beats_a_same_named_method_elsewhere(), test_cross_half_unqualified_in_class_call_resolves(), test_nested_partial_base_call_resolves_into_the_other_half(), test_receiver_qualified_calls_are_not_rebound_to_the_own_type(), _extract_declared(), test_derived_receiver_calls_the_inherited_base_method(), test_injected_interface_dispatches_to_its_implementation() (+1 more)

### Community 507 - "test_csharp_receiver_type_names.py"
Cohesion: 0.38
Nodes (12): _call_targets(), _extract(), _host(), test_builtin_receivers_stay_unbound(), test_declared_type_wins_over_a_same_named_lowercase_type(), test_field_of_lowercase_type_types_its_receiver(), test_field_of_underscore_type_types_its_receiver(), test_parameter_and_local_of_lowercase_type_still_bind() (+4 more)

### Community 508 - "test_csharp_var_call_return_type.py"
Cohesion: 0.49
Nodes (13): _calls(), _consumer(), _find(), _run(), test_ambiguous_overload_no_edge(), test_class_type_parameter_return_no_edge(), test_explicit_type_and_new_still_resolve(), test_generic_factory_cross_file() (+5 more)

### Community 509 - "test_extract_cache_location.py"
Cohesion: 0.21
Nodes (7): _make_corpus(), _reset_stat_index(), test_cache_keys_stay_relative_for_out_of_cwd_corpus(), test_default_cache_does_not_leave_stat_index_in_source_tree(), test_default_cache_lands_in_cwd_not_source_tree(), test_default_cache_round_trips_via_extract(), test_explicit_cache_root_still_wins()

### Community 510 - "test_file_node_id_spec.py"
Cohesion: 0.13
Nodes (6): test_cross_file_import_edges_stay_connected(), test_file_node_id_uses_parent_dir_and_stem_no_extension(), test_nested_file_symbol_ids_unchanged(), test_symbol_and_file_ids_share_the_same_stem(), test_top_level_file_node_id_is_bare_stem(), test_top_level_file_SYMBOL_ids_use_bare_stem()

### Community 511 - "test_import_cycles_shortest_first.py"
Cohesion: 0.26
Nodes (9): _dense_ring(), _imp(), test_cap_still_bounds_the_result(), test_max_cycle_length_below_two_reports_no_two_file_cycle(), test_three_file_cycle_survives_many_longer_cycles(), test_two_file_cycle_survives_many_longer_cycles(), test_two_file_cycles_fill_the_result_before_longer_ones(), test_zero_cap_reports_no_cycle() (+1 more)

### Community 512 - "fake_bundle"
Cohesion: 0.15
Nodes (6): fake_bundle(), _fake_package_file(), _FakeBundle, _posix_skill_layout(), _stage_fake_package(), test_hard_fail_when_bundle_dir_present_but_references_missing()

### Community 513 - "test_merge_chunks_validation.py"
Cohesion: 0.27
Nodes (12): _run_merge(), test_merge_chunks_accepts_synonym_file_type(), test_merge_chunks_accepts_unicode_id(), test_merge_chunks_accepts_valid_empty_chunk(), test_merge_chunks_fails_closed_on_unmatched_glob(), test_merge_chunks_fails_closed_when_every_chunk_is_invalid(), test_merge_chunks_fails_closed_without_chunk_arguments(), test_merge_chunks_merges_valid_chunks() (+4 more)

### Community 514 - "test_msbuild_dir_evidence.py"
Cohesion: 0.26
Nodes (8): _scanned(), _sdk_project(), test_built_sdk_project_prunes_obj_and_bin(), test_legacy_framework_project_prunes_obj_and_bin(), test_rid_specific_bin_is_pruned(), test_source_dirs_named_bin_and_obj_are_scanned(), test_vendored_binaries_do_not_prune_bin(), _write()

### Community 515 - "test_out_dir_evidence.py"
Cohesion: 0.19
Nodes (7): _scanned(), test_compiled_artifacts_one_level_down_prune_out(), test_hexagonal_out_layers_are_scanned(), test_intellij_out_production_is_pruned(), test_next_export_out_is_pruned(), test_other_skip_dirs_stay_unconditional(), test_wide_out_dir_markers_beyond_twenty_subdirs_still_prune()

### Community 516 - "test_php_type_resolution.py"
Cohesion: 0.37
Nodes (11): _class_defs(), _node_by_id(), test_php_aliased_import_edge_shares_target_with_plain_import(), test_php_ambiguous_base_disambiguated_by_use(), test_php_distinct_aliases_for_same_named_classes_do_not_collapse(), test_php_external_namespaced_base_does_not_collapse_onto_internal_class(), test_php_fully_qualified_base_resolves(), test_php_import_resolves_when_target_name_prefixes_sibling_classes() (+3 more)

### Community 517 - "test_python_injected_factory_calls.py"
Cohesion: 0.33
Nodes (11): _edge(), _project(), test_annotated_method_result_types_the_local_receiver(), test_cache_and_changed_file_rebuild_preserve_calls(), test_changed_file_cli_extract_keeps_unchanged_return_annotations(), test_changed_file_watch_rebuild_keeps_unchanged_return_annotations(), test_injected_parameter_types_reach_member_calls(), test_return_annotations_must_name_one_scalar_class() (+3 more)

### Community 518 - "test_python_pytest_fixture_receivers.py"
Cohesion: 0.28
Nodes (10): _calls(), test_changed_test_file_rebuild_keeps_the_fixture_edge(), test_conftest_fixture_types_the_test_parameter(), test_module_fixture_wins_over_conftest(), test_parent_directory_conftest_is_visible_and_a_sibling_one_is_not(), test_rebound_parameter_and_non_test_function_are_not_typed(), test_rebuild_after_the_imported_class_moves_matches_a_full_build(), test_schema_bump_retires_entries_cached_without_fixture_markers() (+2 more)

### Community 519 - "test_python_typed_receiver_calls.py"
Cohesion: 0.32
Nodes (13): _calls(), _has(), test_annotated_parameter_receiver(), test_class_not_visible_from_caller_emits_no_edge(), test_duplicate_class_name_emits_no_edge(), test_local_constructor_and_with_binding(), test_module_qualified_typing_wrapper(), test_nested_functions_and_nested_class_methods_reach_the_file() (+5 more)

### Community 520 - "test_sql_comma_joins_and_dblink.py"
Cohesion: 0.18
Nodes (6): _edges_set(), test_issue_5169_repro_comma_join(), test_issue_5169_repro_dblink(), test_local_and_remote_tables_remain_distinct_nodes(), test_routine_body_refs_dblink_read_and_write(), _ts_sql_ge()

### Community 521 - "test_stat_index_multi_root.py"
Cohesion: 0.19
Nodes (6): _fresh_index(), _make_project(), _stat_index_file(), test_each_root_gets_its_own_stat_index_file_not_the_first_roots(), test_revisiting_the_first_root_reloads_its_own_entries(), test_switching_cache_root_mid_process_warns()

### Community 522 - "fake_inner"
Cohesion: 0.13
Nodes (8): test_rebuild_code_drains_late_arrivals(), fake_inner(), test_rebuild_code_full_corpus_skips_pending_queue(), test_rebuild_code_full_pass_upgrades_from_queued_marker(), test_rebuild_code_full_rebuild_drains_late_arrivals(), fake_inner(), test_rebuild_code_holder_runs_queued_full_pass(), fake_inner()

### Community 523 - "test_wheel_packaging.py"
Cohesion: 0.19
Nodes (6): _expected_artifacts(), _has_build(), _skill_bodies(), test_skill_artifact_ships_in_wheel(), _wheel_build_lock(), wheel_namelist()

### Community 524 - "Geometry"
Cohesion: 0.20
Nodes (10): Base, Base.Threads, LinearAlgebra, ParentModule, area(), describe(), Circle, Geometry (+2 more)

### Community 525 - "test_python_subscript_type_refs.py"
Cohesion: 0.20
Nodes (7): _collect_python_type_param_names(), _python_collect_param_refs(), _python_collect_type_refs(), _python_type_parameters_in_scope(), _refs(), test_dotted_subscript_value_is_collected_once(), test_nested_dotted_subscript_value_is_collected_once()

### Community 526 - "_theme_index"
Cohesion: 0.15
Nodes (4): _FileInfo, _snippet_hits(), _theme_index(), _ThemeIndex

### Community 527 - "_norm_ident"
Cohesion: 0.15
Nodes (8): _clean_part(), _collect_defined_names(), _norm_ident(), _routine_body_refs(), _usable(), test_comma_join_stops_at_keywords(), test_comma_join_with_bracketed_names(), test_routine_body_refs_comma_join_multi_tables()

### Community 528 - "fetch_pr_files"
Cohesion: 0.19
Nodes (9): fetch_pr_files(), format_prs_text(), _graph_root(), _tool_get_pr_impact(), _tool_list_prs(), _tool_query_graph(), _tool_triage_prs(), ToolError (+1 more)

### Community 529 - "test_truncation_full_answer.py"
Cohesion: 0.23
Nodes (11): _cut_lines_to_budget(), test_cut_lines_to_budget_over_budget_announces_at_top(), test_cut_lines_to_budget_under_budget_is_byte_identical(), _budget_hint(), _chain_graph(), _explain(), test_explain_all_lists_every_connection(), test_explain_cut_names_the_total_and_the_option() (+3 more)

### Community 530 - "test_confidence_score_output.py"
Cohesion: 0.20
Nodes (10): _neighbor_lines(), _edge_at(), _cli(), _load(), test_cli_path_prints_scores(), test_confidence_tag(), test_explain_prints_scores(), test_mcp_neighbors_print_scores() (+2 more)

### Community 531 - "Any"
Cohesion: 0.20
Nodes (7): _bash_loaded_file_base(), _bash_site_line(), _bash_site_position(), _node_source_stem(), _propagate_bash_var_sources(), _identity(), _site_var_state()

### Community 532 - "parse_python_import_aliases"
Cohesion: 0.15
Nodes (8): find_unique_python_symbol(), ImportedSymbol, _module_stem(), parse_python_import_aliases(), test_find_unique_python_symbol_returns_none_when_ambiguous(), test_parse_python_import_aliases_accepts_top_level_import(), test_parse_python_import_aliases_skips_function_local_imports(), test_parse_python_import_aliases_supports_from_import_alias()

### Community 533 - "test_incremental_added_import_target.py"
Cohesion: 0.27
Nodes (7): _added_import_partners(), _partners(), _run(), _shape(), test_added_file_widens_only_importers_whose_placeholder_names_it(), test_unchanged_importer_links_to_added_file(), _write()

### Community 534 - "sample.zig"
Cohesion: 0.16
Nodes (11): add(), Color, blue, green, red, multiply(), circle, rect (+3 more)

### Community 535 - "conftest.py"
Cohesion: 0.19
Nodes (6): _can_symlink(), _cold_stat_index(), _isolate_backend_env(), pytest_collection_modifyitems(), requires_symlinks(), _sandbox_home()

### Community 536 - "test_csharp_generic_callsites.py"
Cohesion: 0.24
Nodes (7): _calls(), _has(), test_generic_call_never_targets_the_bracketed_text(), test_non_generic_controls_unchanged(), test_same_class_generic_call_resolves(), test_this_qualified_generic_call_resolves(), test_unqualified_generic_call_resolves_to_base_member()

### Community 537 - "test_csharp_static_property_receiver.py"
Cohesion: 0.41
Nodes (11): _calls(), _find(), _menu(), test_ambiguous_name_resolves_once_only_one_namespace_is_visible(), test_ambiguous_type_name_gives_no_edge(), test_local_named_like_the_type_through_var_gives_no_edge(), test_static_property_receiver_resolves_in_every_form(), test_static_property_receiver_uses_the_declared_property_type() (+3 more)

### Community 538 - "_path_dropped_input"
Cohesion: 0.14
Nodes (7): _path_dropped_input(), test_path_dropped_doc_id_keeps_both_files(), test_path_dropped_foreign_reference_edge_is_dropped_by_build(), test_path_dropped_foreign_reference_is_not_guessed(), test_path_dropped_id_stays_qualified_after_collision_disappears(), test_path_dropped_rebuild_is_idempotent(), test_path_dropped_rename_is_order_independent()

### Community 539 - "test_go_package_type_fold.py"
Cohesion: 0.38
Nodes (12): _edges_from(), _extract(), _nodes(), test_a_function_and_a_method_of_the_same_name_are_untouched(), test_a_reference_to_the_type_reaches_the_node_that_owns_the_methods(), test_a_type_whose_methods_live_in_other_files_owns_all_of_them(), test_an_external_test_package_in_the_same_directory_stays_split(), test_an_external_test_package_with_a_method_only_type_stays_split() (+4 more)

### Community 540 - "test_go_same_name_receiver_across_packages.py"
Cohesion: 0.32
Nodes (7): _build(), _calls_pairs(), _nid(), test_a_uniquely_named_type_still_resolves(), test_three_packages_only_two_colliding_the_unique_one_still_resolves(), test_two_packages_declaring_the_same_type_name_each_keep_their_own_call(), test_two_packages_same_type_name_different_file_names()

### Community 541 - "_RecordingGraph"
Cohesion: 0.16
Nodes (4): fake_falkordb(), fake_neo4j(), _RecordingGraph, _RecordingSession

### Community 542 - "test_incremental_unscanned_placeholders.py"
Cohesion: 0.37
Nodes (10): _corpus(), _graph(), _placeholder_ids(), _rebuild(), _shape(), test_a_deleted_real_file_is_evicted_even_if_the_manifest_lost_it(), test_a_manifest_anchored_elsewhere_is_no_evidence(), test_a_scanned_file_that_was_deleted_is_still_evicted() (+2 more)

### Community 543 - "test_indirect_call_arrow_single_param_shadow.py"
Cohesion: 0.25
Nodes (7): _extract_js_dir(), _indirect(), test_arrow_param_does_not_shadow_a_genuine_reference(), test_async_single_param_arrow_shadows(), test_genuine_reference_inside_the_arrow_still_emits(), test_parenthesised_arrow_param_still_shadows(), test_single_unparenthesised_arrow_param_emits_no_indirect_call()

### Community 544 - "test_indirect_call_catch_binding_shadow.py"
Cohesion: 0.25
Nodes (7): _extract_js_dir(), _rels(), test_catch_binding_destructured_emits_no_indirect_call(), test_catch_binding_does_not_shadow_outside_its_block(), test_catch_binding_emits_no_indirect_call(), test_catch_genuine_reference_still_emits_indirect_call(), test_optional_catch_binding_unaffected()

### Community 545 - "test_java_method_references.py"
Cohesion: 0.33
Nodes (9): _links(), _refs(), test_a_direct_call_to_the_same_method_wins(), test_a_generic_type_receiver_names_its_type(), test_a_method_reference_reaches_the_method(), test_a_qualified_generic_type_receiver(), test_a_qualified_type_names_the_class_of_that_package(), test_an_undecided_method_reference_binds_nothing() (+1 more)

### Community 546 - "test_js_incremental_reexports.py"
Cohesion: 0.27
Nodes (8): _calls(), _cli(), _expected_calls(), _requires_typescript(), test_caller_edit_cannot_resolve_through_deleted_reexport_target(), test_caller_only_edit_preserves_calls_through_unchanged_barrels(), _watch(), _write_corpus()

### Community 547 - "test_kotlin_function_references.py"
Cohesion: 0.34
Nodes (9): _links(), test_a_class_with_a_base_still_reaches_a_top_level_function(), test_a_direct_call_comes_first(), test_a_reference_to_a_function_in_the_file(), test_a_reference_to_an_imported_function(), test_a_reference_to_an_inherited_method(), test_another_classs_method_does_not_hide_an_imported_function(), test_the_callers_own_method_wins() (+1 more)

### Community 548 - "test_lua_method_calls.py"
Cohesion: 0.26
Nodes (7): _call_edges(), test_lua_colon_call_on_unknown_receiver_is_fail_closed(), test_lua_dot_and_plain_calls_still_resolve(), test_lua_self_colon_call_does_not_bind_to_unrelated_bare_function(), test_lua_self_colon_call_resolves_dot_defined_sibling(), test_lua_self_colon_call_resolves_to_sibling_method(), _write()

### Community 549 - "test_node_id_canonical.py"
Cohesion: 0.27
Nodes (7): _assert_no_slug(), _real(), _slug(), test_bash_source_incremental_target_canonicalizes(), test_extract_invariant_no_absolute_root_slug_anywhere(), test_module_level_dispatch_indirect_call_source_is_canonical(), test_tsx_nested_handler_calls_source_is_canonical()

### Community 550 - "test_objc_enum_declarations.py"
Cohesion: 0.31
Nodes (11): _edge_labels(), test_objc_anonymous_and_bodyless_enums_mint_no_phantom(), test_objc_macro_enum_declaration_forms(), test_objc_macro_enum_preserves_members_with_attributes(), test_objc_macro_enum_preserves_original_utf8_member_lines(), test_objc_macro_enum_rejects_unrelated_and_malformed_declarations(), test_objc_macro_enum_types_and_members_survive_cache(), test_objc_macro_enum_unsupported_parts_do_not_emit_partial_enums() (+3 more)

### Community 551 - "test_python_property_reads.py"
Cohesion: 0.32
Nodes (10): _edges(), test_augmented_assignment_reads_the_property(), test_changed_files_rebuild_keeps_the_read_of_an_unchanged_property(), test_fields_method_references_and_stores_are_not_reads(), test_property_inherited_from_a_base_in_another_file(), test_schema_bump_retires_entries_cached_without_property_reads(), test_self_field_typed_receiver(), test_self_property_read_in_its_own_class() (+2 more)

### Community 552 - "test_qualified_type_competition.py"
Cohesion: 0.29
Nodes (9): test_absent_explicit_type_never_falls_back_to_bare_name(), test_changed_caller_keeps_unchanged_qualified_type_facts(), rebuild(), test_competing_type_preserves_explicit_receiver(), test_csharp_inherited_nested_lookup_does_not_bypass_a_missing_or_hidden_type(), test_csharp_qualified_type_respects_lexical_shadowing(), test_kotlin_import_alias_only_binds_its_local_name(), test_swift_nested_lexical_type_beats_unrelated_top_level_type() (+1 more)

### Community 553 - "test_scala_type_definition.py"
Cohesion: 0.35
Nodes (12): _build(), _refs_from(), test_alias_reference_never_points_at_the_owning_container(), test_file_scope_opaque_type_is_owned_by_the_file_node(), test_file_scope_type_alias_is_owned_by_the_file_node(), test_match_type_emits_reference_to_case_result(), test_match_type_emits_reference_to_matched_type(), test_opaque_type_emits_reference_to_underlying_type() (+4 more)

### Community 554 - "test_skill_codex_semantic_merge.py"
Cohesion: 0.20
Nodes (7): _codex_skill(), _python_blocks(), _run(), test_codex_b2_persists_each_result_and_fails_closed(), test_codex_chunk_results_survive_b3_merge_cache_and_all_cached_rerun(), _split_hosts(), test_split_hosts_are_discovered()

### Community 555 - "_unescape_bash_dq"
Cohesion: 0.18
Nodes (7): _python_step_bodies(), test_powershell_translator_rejects_unknown_bash(), _core_to_powershell(), _rm_to_remove_item(), _translate_bash_block(), _translate_prose_line(), _unescape_bash_dq()

### Community 556 - "test_solidity_inherited_calls.py"
Cohesion: 0.31
Nodes (9): _edges(), test_a_name_no_base_declares_is_never_matched_corpus_wide(), test_call_to_a_function_declared_in_a_base_contract_in_another_file(), test_changed_files_rebuild_keeps_inherited_calls(), test_modifier_declared_in_a_base_contract(), test_same_arity_overloads_in_the_base_are_left_unbound(), test_super_call_binds_to_the_next_contract_in_the_linearization(), test_super_call_inside_a_boolean_expression() (+1 more)

### Community 557 - "test_ts_namespace.py"
Cohesion: 0.29
Nodes (9): _has_node(), _node_label(), test_ambient_string_module_quotes_stripped(), test_module_keyword_is_node(), test_namespace_is_node(), test_namespace_members_still_extracted(), test_namespace_node_not_emitted_in_js(), test_nested_namespace_name() (+1 more)

### Community 558 - "_plant_skill_tree"
Cohesion: 0.18
Nodes (6): _plant_skill_tree(), test_bare_call_still_removes_global(), test_project_dir_call_never_touches_global(), test_project_true_removes_only_project_tree(), test_project_uninstall_codebuddy_spares_global(), test_remove_user_skill_opt_in_with_project_dir()

### Community 559 - "test_wiki_case_only_relabel.py"
Cohesion: 0.21
Nodes (7): _graph(), _inline_links(), test_a_genuinely_absent_article_is_still_swept(), test_case_only_relabel_keeps_the_article(), test_case_only_relabel_keeps_the_new_content_not_the_stale_twin(), test_case_only_relabel_leaves_no_dangling_link(), test_case_only_relabel_puts_the_new_case_on_disk()

### Community 560 - "sample.razor"
Cohesion: 0.15
Nodes (10): ComponentBase, CounterRecord, DataGrid, Microsoft.AspNetCore.Components, MyApp.Services, route:/counter, IncrementCount, LoadData (+2 more)

### Community 561 - "geometry"
Cohesion: 0.22
Nodes (11): constants, geometry, double_val(), circle_area(), geometry, main, point, origin() (+3 more)

### Community 562 - "test_architecture_doc.py"
Cohesion: 0.19
Nodes (5): _documented_symbols(), test_architecture_documents_extract_as_taking_a_list(), test_architecture_table_symbols_exist(), test_architecture_tells_library_callers_to_pass_root(), test_the_table_was_actually_parsed()

### Community 563 - "_needs_zig"
Cohesion: 0.15
Nodes (6): test_zig_bare_call_does_not_cross_resolve_to_a_same_named_method(), test_zig_enum_and_union_methods_are_extracted(), test_zig_enum_members_emit_case_of_nodes(), test_zig_error_set_members_emit_case_of_nodes(), test_zig_member_call_does_not_cross_resolve_to_a_same_named_free_function(), test_zig_tagged_union_variants_emit_case_of_nodes()

### Community 564 - "Animal"
Cohesion: 0.21
Nodes (9): Animal, -initWithName, -speak, <Base>, -baseMethod, <Derived>, -derivedMethod, Dog (+1 more)

### Community 565 - "HttpClient"
Cohesion: 0.29
Nodes (5): BaseClient, HttpClientFactory, Config, HttpClient, Loggable

### Community 566 - "sample.dmf"
Cohesion: 0.15
Nodes (12): elem "info" [CHILD], elem "infowindow" [MAIN], elem "map" [MAP], elem "mapwindow" [MAIN], elem "output" [OUTPUT], elem "outputwindow" [MAIN], elem "stat" [INFO], elem "statwindow" [MAIN] (+4 more)

### Community 567 - "ScopedCallsUnit"
Cohesion: 0.23
Nodes (12): TObject, ScopedCallsUnit, TBaseWidget, Prepare(), TDerivedWidget, Run(), TFirstWidget, Configure() (+4 more)

### Community 568 - "test_cpp_anonymous_namespace_receivers.py"
Cohesion: 0.37
Nodes (10): _calls(), _extract(), test_a_later_member_alias_in_an_anonymous_class_scope_blocks_outer_lookup(), test_an_anonymous_type_blocks_an_outer_static_receiver(), test_anonymous_aliases_block_outer_fallthrough_after_the_wrapper(), test_anonymous_class_identities_remain_unknown(), test_anonymous_declarations_block_outer_receiver_types(), test_named_parent_lookup_survives_an_anonymous_namespace() (+2 more)

### Community 569 - "test_csharp_extension_keyword_types.py"
Cohesion: 0.38
Nodes (9): _call_targets(), _extract(), _host(), test_corpus_type_named_like_a_system_type_is_not_aliased(), test_keyword_receiver_binds_system_type_extension(), test_nullable_value_of_keyword_type_binds_extension(), test_system_alias_does_not_bind_a_keyword_extension(), test_system_type_receiver_binds_keyword_extension() (+1 more)

### Community 570 - "test_csharp_foreach_loop_variable.py"
Cohesion: 0.44
Nodes (11): _calls(), _crowd(), _edge(), _find(), test_a_local_shadowing_the_field_leaves_the_loop_untyped(), test_explicitly_typed_loop_variable_binds_its_type(), test_iterating_a_dictionary_itself_stays_untyped(), test_the_loop_variable_does_not_leak_past_its_loop() (+3 more)

### Community 571 - "test_cycles_cli.py"
Cohesion: 0.33
Nodes (11): _run(), test_cycles_cli_aliases_and_empty_graph(), test_cycles_cli_distinguishes_stylesheet_import_from_self_import(), test_cycles_cli_json(), test_cycles_cli_max_length_and_top(), test_cycles_cli_missing_graph_errors(), test_cycles_cli_rejects_invalid_bounds(), test_cycles_cli_text_output() (+3 more)

### Community 572 - "parametrize"
Cohesion: 0.15
Nodes (6): test_ast_definer_beats_semantic_definer_order_independent(), test_crossfile_identical_labels_stay_distinct_for_guarded_types(), test_defining_file_wins_over_referencing_file(), test_korean_defining_file_wins_over_referencing_file(), test_path_dropped_absolute_paths_are_not_qualified(), test_same_id_same_entity_retains_complementary_attributes()

### Community 573 - "test_delphi_form_resolution.py"
Cohesion: 0.26
Nodes (8): _edges_from(), _labels(), _node(), test_form_class_links_to_the_unit_class(), test_form_only_extraction_has_no_path_to_the_code(), test_handler_links_to_its_implementation(), test_handler_on_a_nested_component_also_links(), test_resolution_is_additive()

### Community 574 - "test_extraction_spec_ids.py"
Cohesion: 0.23
Nodes (6): _ast_symbol_id(), _examples(), _spec_files(), test_cautionary_wrong_forms_are_actually_wrong(), test_spec_files_are_discoverable(), test_spec_node_id_examples_match_ast_extractor()

### Community 575 - "test_go_sibling_receiver_with_outside_reference.py"
Cohesion: 0.35
Nodes (7): _build(), _nid(), _nid_at(), test_both_same_named_packages_keep_their_sibling_file_calls(), test_outside_reference_still_lands_on_the_declaration(), test_sibling_file_receiver_keeps_its_call_beside_a_same_named_package(), test_sibling_file_receiver_keeps_its_call_when_another_package_names_the_type()

### Community 576 - "test_incremental_added_module_cache.py"
Cohesion: 0.31
Nodes (7): _import_targets(), _run(), _shape(), test_importer_of_added_module_matches_full_build(), test_parallel_worker_honours_refresh_paths(), test_refresh_paths_skips_the_cache_hit(), _write()

### Community 577 - "test_js_require_in_expression.py"
Cohesion: 0.49
Nodes (9): _file_nid(), _imports_from(), _module(), test_declared_require_still_gives_exactly_one_edge_5731(), test_require_anywhere_in_a_module_level_expression_is_an_import_5731(), test_require_in_an_array_literal_is_an_import_5731(), test_require_returned_from_a_function_belongs_to_the_function_5731(), test_require_without_a_literal_or_on_a_member_gives_no_edge_5731() (+1 more)

### Community 578 - "_md_heading_labels"
Cohesion: 0.15
Nodes (7): _md_heading_labels(), test_markdown_backtick_run_inside_a_tilde_fence_is_content(), test_markdown_fence_run_followed_by_text_does_not_close(), test_markdown_indented_fence_in_a_list_still_skips_its_contents(), test_markdown_inline_triple_backtick_span_does_not_open_a_fence(), test_markdown_longer_fence_is_not_closed_by_a_shorter_inner_fence(), test_markdown_tilde_fence_contents_are_not_headings()

### Community 579 - "test_objc_member_calls.py"
Cohesion: 0.28
Nodes (6): _edges(), _label(), test_objc_class_resolves_past_a_same_named_protocol(), test_objc_protocol_only_receiver_emits_no_call_edge(), test_objc_protocol_stays_a_valid_implements_target(), _write()

### Community 580 - "test_phantom_external_import.py"
Cohesion: 0.23
Nodes (4): test_multiple_tsx_files_do_not_all_alias_onto_one_python_file(), test_no_phantom_edge_from_tsx_to_unrelated_python_file(), test_subpath_import_does_not_dangle_like_a_bare_import(), _write()

### Community 581 - "test_python_module_instance_calls.py"
Cohesion: 0.33
Nodes (10): _extract(), test_imported_class_alias(), test_local_binding_shadows_module_instance(), test_module_constructor_instance(), test_name_that_merely_looks_like_a_mutator_still_resolves(), test_namespace_mutator_reference_is_unresolved(), test_rebound_constructor_is_unresolved(), test_rebound_module_instance_is_unresolved() (+2 more)

### Community 582 - "test_python_package_init_module_call.py"
Cohesion: 0.31
Nodes (7): _calls(), test_a_dotted_import_does_not_bind_the_subpackage_name(), test_a_from_import_of_a_same_named_package_does_not_make_the_call_ambiguous(), test_a_function_in_a_package_init_resolves_through_the_package_name(), test_a_receiver_named_init_does_not_bind_to_an_imported_package(), test_the_aliased_import_still_resolves(), test_two_imported_packages_each_resolve_to_their_own_init()

### Community 583 - "test_ruby_bare_self_send_calls.py"
Cohesion: 0.37
Nodes (11): _calls(), _extract(), _labels(), test_a_block_parameter_read_is_not_a_call(), test_a_local_variable_read_is_not_a_call(), test_a_parameter_read_is_not_a_call(), test_bare_call_as_an_argument_is_a_call(), test_bare_call_between_module_methods_is_a_call() (+3 more)

### Community 584 - "test_sql_go_batches.py"
Cohesion: 0.24
Nodes (6): _labels(), _run(), test_go_after_keyword_line_is_a_separator(), test_go_inside_block_comment_is_not_a_separator(), test_go_separated_tables_are_both_found(), test_semicolon_separated_tables_are_both_found()

### Community 585 - "test_swift_import_resolution.py"
Cohesion: 0.37
Nodes (11): _foundation_nodes(), _import_edges(), _module_nodes(), test_differently_named_modules_collision_still_warns(), test_mixed_module_collision_still_warns(), test_module_namespace_collision_still_warns(), test_shared_module_import_prints_no_collision_warning(), test_swift_import_edges_survive_build() (+3 more)

### Community 586 - "test_ts_import_require.py"
Cohesion: 0.33
Nodes (8): _has_edge(), test_esm_imports_unaffected(), test_import_require_bare_module_targets_ref_stub(), test_import_require_parity_with_namespace_import(), edges_from(), test_import_require_relative_emits_file_edge(), test_import_require_single_quotes(), _write()

### Community 587 - "test_ast_ownership_does_not_evict_fail_closed_preserved_node"
Cohesion: 0.15
Nodes (5): test_ast_ownership_does_not_evict_fail_closed_preserved_node(), test_full_rebuild_preserves_alive_source_removed_from_detected_corpus(), test_shrink_involving_fail_closed_sources_does_not_deadlock_shrink_guard(), test_update_keeps_alive_file_dropped_from_corpus_without_ignore_rule(), narrowed()

### Community 588 - "raw/models.py"
Cohesion: 0.17
Nodes (4): CookieConflict, HTTPError, HTTPStatusError, InvalidURL

### Community 589 - "body"
Cohesion: 0.17
Nodes (11): description, label, placeholder, value, body, attributes, id, type (+3 more)

### Community 590 - "_ts_emit_decorator_edges"
Cohesion: 0.17
Nodes (7): _ts_decorator_name(), _ts_decorator_target_name(), _ts_descendant_decorators(), rec(), _ts_emit_decorator_edges(), emit(), _ts_method_name()

### Community 591 - "_ruby_const_full_name"
Cohesion: 0.24
Nodes (8): _ruby_const_full_name(), _ruby_const_last_name(), _ruby_external_method_owners(), alias_rhs_refs(), constant_refs(), prefix_marker(), visit(), _ruby_extra_walk()

### Community 592 - "test_walk_python_tree_iterative.py"
Cohesion: 0.27
Nodes (6): _walk_python_tree(), _parse(), _reference_preorder(), test_deeply_nested_does_not_recurse(), test_matches_recursive_preorder(), test_visits_every_node_once()

### Community 593 - "_mask_sql_comments"
Cohesion: 0.17
Nodes (5): _mask_sql_comments(), _frozen_mask_2026_08_24(), test_mask_sql_comments_invariants_fuzz(), test_mask_sql_comments_literal_and_comment_handling(), test_mask_sql_comments_monotone_against_frozen_baseline()

### Community 594 - "test_injection_sentinel_coverage.py"
Cohesion: 0.27
Nodes (7): _neutralise_injection_sentinels(), _wrap_untrusted(), test_a_llama3_turn_forgery_cannot_reach_the_model_intact(), test_case_variants_are_covered(), test_control_tokens_never_survive_intact(), test_defanged_text_stays_human_readable(), test_ordinary_code_and_prose_are_untouched()

### Community 595 - "_parse_apm_fallback"
Cohesion: 0.27
Nodes (8): _parse_apm_fallback(), test_a_manifest_with_no_name_is_rejected(), test_a_manifest_without_a_version_still_parses(), test_a_version_inside_the_dependencies_block_is_not_the_package_version(), test_fallback_returns_the_version(), test_fallback_still_returns_name_and_deps(), test_quoted_version_is_unwrapped(), test_version_with_a_trailing_comment()

### Community 596 - "importlib"
Cohesion: 0.24
Nodes (6): test_claude_base_url_and_model_env_override(), test_claude_defaults_without_env(), _needs(), test_graphify_openai_model_wins_over_openai_model(), test_openai_base_url_and_model_env_override(), test_openai_defaults_without_env()

### Community 597 - "hooks"
Cohesion: 0.17
Nodes (11): always_run, args, entry, id, language, name, pass_filenames, repos (+3 more)

### Community 598 - "barrel_reexport.ts"
Cohesion: 0.23
Nodes (5): LOCAL_CONST, readCookie(), writeCookie(), basePathRewrite(), getFullUrl()

### Community 599 - "test_cluster_exclude_hubs.py"
Cohesion: 0.24
Nodes (6): _hub_with_private_leaves(), test_exclude_hubs_hub_only_neighbour_with_self_loop_joins_its_hub(), test_exclude_hubs_keeps_hub_only_neighbours_with_their_hub(), test_exclude_hubs_leaves_true_isolates_alone(), test_exclude_hubs_self_loop_only_node_is_left_alone(), test_exclude_hubs_without_hubs_is_unchanged()

### Community 600 - "test_code_stub_not_yaml_key.py"
Cohesion: 0.33
Nodes (7): _node(), _run(), _targets(), test_a_real_definition_still_wins_once_the_yaml_key_is_ruled_out(), test_python_class_reference_still_binds_across_files(), test_python_decorator_does_not_bind_to_a_yaml_key(), test_typescript_type_reference_does_not_bind_to_a_yaml_key()

### Community 601 - "test_cpp_receiver_parameters.py"
Cohesion: 0.26
Nodes (7): _calls(), test_a_class_field_receiver_resolves(), test_a_shadowing_local_beats_the_parameter(), test_builtin_typed_parameters_contribute_nothing(), test_chained_receivers_stay_deferred(), test_every_parameter_form_resolves_like_the_local_does(), test_the_existing_receiver_tiers_are_unchanged()

### Community 602 - "textwrap"
Cohesion: 0.36
Nodes (7): _extract(), test_a_legacy_typedef_returning_a_function_type_is_named_by_its_own_name(), test_a_typedef_line_is_not_a_variable(), test_an_alias_of_a_named_type_still_references_it(), test_each_typedef_is_defined_once_by_the_file(), test_every_typedef_form_is_a_sourced_node_on_its_line(), test_no_node_or_edge_for_the_typedef_keyword()

### Community 603 - "test_elixir_keyword_def_calls.py"
Cohesion: 0.29
Nodes (5): _calls(), test_block_def_behavior_is_unchanged(), test_guarded_keyword_def_body_calls_are_extracted(), test_keyword_def_body_calls_are_extracted(), test_keyword_def_without_local_targets_emits_no_dangling_edges()

### Community 604 - "test_extract_cost_ledger.py"
Cohesion: 0.27
Nodes (8): _fake_llm(), _make_corpus(), _run_extract(), setup(), test_code_only_run_with_no_tokens_writes_nothing(), test_each_extract_run_is_added_to_cost_json(), test_existing_skill_ledger_is_kept(), test_unreadable_ledger_is_not_overwritten()

### Community 605 - "_inferred_uses"
Cohesion: 0.17
Nodes (6): _inferred_uses(), test_inferred_uses_edge_attributes_to_the_referencing_symbol(), test_inferred_uses_edge_dropped_for_module_top_level_reference(), test_inferred_uses_edge_emitted_once_per_referencing_symbol(), test_inferred_uses_edge_follows_an_import_alias(), test_inferred_uses_edge_kept_when_the_class_body_references_the_import()

### Community 606 - "_python_call_pairs"
Cohesion: 0.17
Nodes (6): _python_call_pairs(), test_python_self_and_super_calls_walk_in_file_bases(), test_python_self_call_binds_to_own_class_not_last_declared(), test_python_self_call_multiple_inheritance_tie_binds_nothing(), test_python_self_call_never_binds_to_an_unrelated_class(), test_python_self_call_to_stored_module_function_still_binds()

### Community 607 - "test_indirect_dispatch_getattr.py"
Cohesion: 0.38
Nodes (10): _extract(), _ind(), test_dynamic_getattr_names_emit_nothing(), test_getattr_feeds_affected(), test_getattr_non_callable_name_emits_nothing(), test_getattr_string_literal_emits_indirect_call(), test_getattr_string_not_shadowed_by_param(), test_getattr_with_default_emits() (+2 more)

### Community 608 - "test_install_strings.py"
Cohesion: 0.17
Nodes (3): test_every_install_surface_recommends_graphify_query(), test_no_install_surface_demands_reading_the_full_report_first(), test_report_is_still_referenced_as_fallback()

### Community 609 - "test_js_callback_calls.py"
Cohesion: 0.35
Nodes (10): _extract(), _indirect(), test_callback_body_call_is_not_double_counted(), test_callback_body_calls_are_captured(), test_callback_member_call_is_origin_gated(), test_multi_closure_direct_calls_still_captured(), test_own_closure_local_still_suppresses_indirect_call(), test_shadow_and_reference_split_across_siblings() (+2 more)

### Community 610 - "test_js_exported_fn_call_resolution.py"
Cohesion: 0.30
Nodes (7): _calls(), _has(), test_aliased_import_call_in_exported_arrow_resolves(), test_aliased_import_call_in_exported_function_resolves(), test_aliased_import_does_not_bind_to_the_alias_name(), test_non_exported_function_still_resolves(), test_plain_named_import_control_still_resolves()

### Community 611 - "test_js_namespace_import_call_edges.py"
Cohesion: 0.35
Nodes (6): test_namespace_import_and_whole_module_require_call_edges(), test_namespace_member_call_to_callable_export_is_unaffected(), test_namespace_member_call_to_non_callable_export_has_no_call_edge(), test_namespace_receiver_shadowed_has_no_call_edge(), test_ts_import_equals_require_member_call(), _write()

### Community 612 - "test_js_this_member_expressions.py"
Cohesion: 0.24
Nodes (6): _labels(), test_angular_service_registration_members_survive(), test_callback_locals_do_not_become_nodes(), test_const_function_members_are_methods_of_the_const(), test_declaration_form_is_not_double_emitted(), test_every_enclosing_form_keeps_this_members()

### Community 613 - "test_jsx_component_usage_calls.py"
Cohesion: 0.41
Nodes (9): _calls(), test_intrinsic_lowercase_tag_does_not_bind_to_same_named_function(), test_jsx_file_component_usage_emits_calls(), test_lowercase_member_tag_does_not_bind_to_same_named_function(), test_member_tag_does_not_bind_to_local_function_by_last_segment(), test_member_tag_with_lowercase_receiver_does_not_bind_to_local_function(), test_tsx_component_usage_resolves_cross_file(), test_tsx_self_closing_and_opening_elements_emit_calls_in_file() (+1 more)

### Community 614 - "test_cluster_only_keeps_label_on_majority_membership_overlap"
Cohesion: 0.18
Nodes (4): _auth_billing_graph(), _patch_cluster_only_reuse(), test_cluster_only_keeps_label_on_majority_membership_overlap(), test_cluster_only_keeps_unchanged_label_when_count_changes()

### Community 615 - "_metafield_theme"
Cohesion: 0.26
Nodes (11): _line_of(), _metafield_graph(), _metafield_theme(), test_metafield_bracket_form_shares_the_use_node(), test_metafield_multiline_tag_gets_the_line_of_the_use(), test_metafield_owner_variable_picks_its_own_definition_among_several(), test_metafield_regex_is_linear_on_a_huge_line(), test_metafield_unknown_owner_variable_is_inferred_from_a_single_definition() (+3 more)

### Community 616 - "test_objc_callable_markers.py"
Cohesion: 0.48
Nodes (9): _extract(), _node(), test_a_class_is_marked_as_a_type(), test_a_dangling_reference_is_not_marked(), test_a_header_and_impl_pair_keeps_the_markers_after_folding(), test_a_method_is_callable_but_is_not_a_type(), test_a_protocol_is_marked_like_any_other_interface(), test_an_implementation_only_class_is_marked_too() (+1 more)

### Community 617 - "test_php_object_creation.py"
Cohesion: 0.26
Nodes (7): _extract(), test_cross_file_dispatcher_reaches_the_command_class(), test_dynamic_and_self_construction_produce_no_junk(), test_new_in_argument_position_links_the_message_bus_shape(), test_new_in_assignment_links_to_the_constructed_class(), test_qualified_new_names_the_last_segment(), test_static_call_resolves_to_the_actual_method_not_the_class()

### Community 618 - "test_pnpm_workspace_globs.py"
Cohesion: 0.42
Nodes (8): _imports_resolve_to_package(), _labels(), _project(), _run(), test_hash_inside_quotes_is_part_of_the_glob(), test_inline_comment_after_quoted_glob_still_resolves_the_package(), test_workspace_glob_pathlib_rejects_does_not_drop_the_run(), test_workspace_without_comment_resolves_the_package()

### Community 619 - "test_rust_macro_argument_calls.py"
Cohesion: 0.30
Nodes (10): _calls(), test_a_parsed_call_keeps_extracted_when_the_macro_comes_first(), test_a_path_qualified_log_macro_is_scanned(), test_call_inside_macro_arguments_links_in_file(), test_call_inside_macro_reaches_a_function_imported_from_another_file(), test_dsl_macros_are_not_scanned(), test_macro_rules_body_is_not_scanned(), test_method_path_and_constructor_tokens_are_not_bare_calls() (+2 more)

### Community 620 - "test_rust_type_alias_union.py"
Cohesion: 0.36
Nodes (8): _by_label(), _extract(), test_a_cross_file_reference_lands_on_the_alias(), test_alias_and_union_are_contained_by_the_file(), test_alias_and_union_are_sourced_nodes_in_their_file(), test_an_impl_associated_type_is_not_a_file_level_node(), test_references_bind_to_the_local_declarations(), test_union_fields_reference_their_types()

### Community 621 - "test_scala_top_level_binding.py"
Cohesion: 0.38
Nodes (10): _build(), _rels(), test_class_nested_binding_keeps_its_type_reference(), test_top_level_binding_emits_no_self_edge(), test_top_level_binding_type_resolves_to_another_declaration(), test_top_level_generic_annotation_keeps_its_own_context(), test_top_level_type_reference_carries_source_location(), test_top_level_type_reference_is_tagged_extracted() (+2 more)

### Community 622 - "test_ts_generators.py"
Cohesion: 0.32
Nodes (8): _contains(), _has_node(), test_async_generator_declaration_is_node(), test_generator_body_calls_are_attributed(), test_generator_declaration_is_node_js(), test_generator_declaration_is_node_ts(), test_generator_expression_is_node(), _write()

### Community 623 - "test_typescript_module_extensions.py"
Cohesion: 0.26
Nodes (5): _extract(), _labels(), test_cts_uses_the_typescript_grammar(), test_mts_uses_the_typescript_grammar(), test_uppercase_typescript_extensions_use_typescript_grammar()

### Community 624 - "derive_sections_from_communities"
Cohesion: 0.18
Nodes (7): build_community_index(), _community_text(), derive_sections_from_communities(), _rank_grouped_sections(), test_derive_sections_groups_by_architecture_keywords(), test_derive_sections_preserves_keyword_boundaries_and_ties(), test_derive_sections_releases_previous_community_text()

### Community 625 - "_custom_element_defines"
Cohesion: 0.20
Nodes (5): _blank_js_comments(), _blank_spans(), _custom_element_defines(), _line_numbers(), _signature()

### Community 626 - "parse_memory_doc"
Cohesion: 0.18
Nodes (6): parse_memory_doc(), _yaml_unescape(), test_parse_handles_crlf(), test_parse_returns_none_for_foreign_doc(), test_parse_round_trips_a_saved_doc(), test_round_trip_survives_backslash_newline_and_quoted_node()

### Community 627 - "ExtendedService"
Cohesion: 0.24
Nodes (3): ExtendedService, Resettable, SampleService

### Community 628 - "Worker"
Cohesion: 0.25
Nodes (3): EmailWorker, Job, Worker

### Community 629 - "TMainForm"
Cohesion: 0.18
Nodes (5): TButton, TPanel, TMainForm, TMemo, TStatusBar

### Community 630 - "test_cjs_module_extension.py"
Cohesion: 0.22
Nodes (3): _extract(), _labels(), test_cjs_extracts_like_js()

### Community 631 - "test_cpp_underscore_ids.py"
Cohesion: 0.55
Nodes (8): _calls(), _extract(), _ids_by_label(), _one(), test_case_only_and_destructor_twins_are_kept(), test_split_header_calls_reach_each_twin(), test_trailing_underscore_twin_and_overloads(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 632 - "test_csharp_directive_encoding.py"
Cohesion: 0.25
Nodes (6): _fresh_warnings(), _graph(), test_cp1252_file_with_directive_warns_once(), test_cp1252_identifier_in_a_body_does_not_drop_later_members(), test_file_with_directive_gives_the_utf8_graph(), test_prior_ast_cache_is_not_reused()

### Community 633 - "test_csharp_member_calls.py"
Cohesion: 0.27
Nodes (7): _member(), test_preprocessor_blanking_keeps_member_line_numbers(), test_preprocessor_elif_else_redeclaring_a_member_are_blanked(), test_preprocessor_if_does_not_orphan_later_members(), test_preprocessor_nested_split_signature_keeps_one_header(), test_preprocessor_unbalanced_else_type_header_is_blanked(), test_untyped_redeclaration_poisons_typed_field()

### Community 634 - "_refs"
Cohesion: 0.18
Nodes (6): _refs(), test_primary_constructor_builtin_param_is_not_fabricated(), test_primary_constructor_parameter_emits_references_edge(), test_primary_constructor_type_parameter_is_not_referenced(), test_record_positional_parameter_emits_references_edge(), test_struct_primary_constructor_parameter_emits_references_edge()

### Community 635 - "test_csharp_static_chain_extension.py"
Cohesion: 0.45
Nodes (8): _calls(), _method(), test_ambiguous_extension_binds_nothing(), test_extension_on_static_member_binds(), test_instance_member_name_is_not_bound_as_extension(), test_qualified_and_var_forms_still_bind(), test_value_rooted_chain_still_binds_nothing(), _use()

### Community 636 - "test_duplicate_annotation_edges.py"
Cohesion: 0.24
Nodes (5): _edge_counts(), test_csharp_repeated_parameter_annotation_emits_one_edge(), test_diagnose_reports_zero_exact_duplicates(), test_differing_locations_and_contexts_survive(), test_python_repeated_parameter_annotation_emits_one_edge()

### Community 637 - "test_go_method_value_indirect_calls.py"
Cohesion: 0.36
Nodes (9): _edges(), _files(), test_a_field_passed_as_an_argument_links_nothing_and_parks_nothing(), test_a_method_value_on_a_typed_parameter_is_an_indirect_call(), test_a_method_value_on_the_methods_own_receiver_is_an_indirect_call(), test_a_method_value_through_a_field_declared_in_a_sibling_file(), test_a_method_value_through_a_field_of_unknown_type_links_and_parks_nothing(), test_a_method_value_through_a_receiver_field_is_an_indirect_call() (+1 more)

### Community 638 - "test_grammar_cache_key.py"
Cohesion: 0.18
Nodes (4): _reset_grammar_fp_cache(), test_ast_cache_dir_changes_when_grammar_set_changes(), test_grammar_fingerprint_changes_with_grammar_versions(), test_grammar_fingerprint_stable_for_same_set()

### Community 639 - "test_incremental_id_collision.py"
Cohesion: 0.33
Nodes (6): _shape(), test_update_drops_reference_node_whose_only_referrer_was_deleted(), test_update_matches_full_build_for_colliding_files(), _touch(), _update(), _write_tree()

### Community 640 - "test_indirect_dispatch_assign_return.py"
Cohesion: 0.42
Nodes (9): _extract(), _ind(), test_assignment_and_return_emit_indirect_call(), test_assignment_feeds_affected(), test_local_shadow_emits_nothing(), test_module_level_assignment_emits_indirect_call(), test_multiple_assignment_emits_for_each(), test_non_callable_value_emits_nothing() (+1 more)

### Community 641 - "test_java_underscore_ids.py"
Cohesion: 0.55
Nodes (8): _calls(), _extract(), _ids_by_label(), _one(), test_case_only_twins_are_both_kept(), test_constructor_enum_and_interface_bodies(), test_cross_file_receiver_calls_pick_the_right_twin(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 642 - "test_js_facts_parallel.py"
Cohesion: 0.27
Nodes (4): _extract_with_workers(), test_apply_resolves_each_source_file_once(), test_parallel_js_facts_match_serial_through_extract(), _write_corpus()

### Community 643 - "test_kotlin_interface_dispatch.py"
Cohesion: 0.40
Nodes (8): _extract(), _pairs(), test_a_local_constructed_value_types_its_receiver(), test_a_receiver_typed_in_another_file_resolves_across_files(), test_a_shadowing_local_hides_the_property_type(), test_an_untyped_receiver_does_not_guess_between_same_named_methods(), test_an_untyped_receiver_still_binds_a_name_declared_once(), test_call_through_an_interface_typed_receiver_lands_on_the_interface()

### Community 644 - "test_kotlin_object_literal.py"
Cohesion: 0.45
Nodes (8): _edges(), _extract(), _find(), test_named_object_and_plain_class_unchanged(), test_object_literal_implements_supertype(), test_object_literal_member_calls_sibling_member(), test_object_literal_members_get_nodes_and_method_edges(), test_two_object_literals_in_one_function_do_not_collide()

### Community 645 - "Path"
Cohesion: 0.18
Nodes (9): _ce_graph(), _css_nodes(), _js_nodes(), test_css_liquid_keeps_raw_content_and_blanks_tags(), test_css_liquid_selectors_keep_source_lines(), test_custom_element_affected_from_the_js_lists_the_liquid(), test_js_liquid_symbols_keep_source_lines_and_file(), test_js_liquid_uses_no_temporary_file() (+1 more)

### Community 646 - "test_lua_underscore_ids.py"
Cohesion: 0.51
Nodes (8): _calls(), _extract(), _ids_by_label(), _one(), test_colon_method_twins_are_both_kept(), test_dot_and_colon_spellings_of_one_field_stay_one_node(), test_module_level_underscore_pair_keeps_its_ids(), test_underscore_field_twin_keeps_its_own_node_and_calls()

### Community 647 - "test_pascal_call_scoping.py"
Cohesion: 0.47
Nodes (8): _class_node_id(), _extractors(), _has_call(), _method_node_id(), test_calls_do_not_cross_unrelated_classes(), test_calls_resolve_via_ancestor_chain(), test_calls_scoped_other_direction(), test_calls_scoped_to_own_class()

### Community 648 - "test_pascal_record_methods.py"
Cohesion: 0.42
Nodes (7): _extractors(), _method_edges_from(), _node(), test_operator_is_not_wrongly_attached_to_the_module(), test_record_operator_overload_gets_a_method_node(), test_record_plain_method_is_owned_by_the_record(), test_record_type_gets_its_own_node()

### Community 649 - "test_python_bare_call_not_enclosing_method.py"
Cohesion: 0.29
Nodes (7): _calls(), test_classmethod_calling_imported_function_of_same_name(), test_method_calling_same_file_module_function_of_same_name(), test_module_function_recursion_still_links_to_itself(), test_nested_function_in_method_skips_the_method(), test_plain_method_calling_imported_function_of_same_name(), test_self_method_call_still_resolves()

### Community 650 - "test_python_lambda_call_shadowing.py"
Cohesion: 0.35
Nodes (7): _call_edges(), _check_calls(), test_lambda_parameter_blocks_local_edges_and_corpus_candidates(), test_lambda_parameter_stays_shadowed_when_a_collision_is_removed_and_restored(), check_rebuild(), test_lambda_shadowing_uses_python_identifier_identity(), _write_corpus()

### Community 651 - "test_python_module_call_exact_name.py"
Cohesion: 0.35
Nodes (6): _calls(), test_a_call_never_binds_to_an_unrelated_modules_child(), test_a_function_beside_a_same_key_class_resolves_by_its_exact_name(), test_a_name_that_matches_only_after_folding_still_gets_no_edge(), test_an_aliased_module_import_resolves_the_same_way(), test_the_class_itself_resolves_by_its_exact_name()

### Community 652 - "test_python_overload_impl_location.py"
Cohesion: 0.29
Nodes (8): _node(), test_aliased_typing_module_overload_is_recognised(), test_control_property_setter_stays_on_the_getter(), test_implementation_body_calls_stay_on_the_node(), test_overloaded_function_is_located_at_its_implementation(), test_overloaded_method_is_located_at_its_implementation(), test_overloaded_nested_function_is_located_at_its_implementation(), test_overloads_without_implementation_keep_the_first_stub()

### Community 653 - "test_python_param_call_shadowing.py"
Cohesion: 0.25
Nodes (6): _calls(), test_arguments_of_a_parameter_call_are_still_visited(), test_call_that_does_not_read_the_parameter_keeps_its_edge(), test_call_through_parameter_is_not_linked(), test_captured_parameter_does_not_link_across_files(), test_local_import_over_parameter_keeps_its_edge()

### Community 654 - "test_python_pep695_type_params.py"
Cohesion: 0.45
Nodes (7): _extract(), _refs_from(), test_pep695_bounded_type_param_keeps_concrete_bound_and_paramspec(), test_pep695_class_and_method_type_params_in_scope(), test_pep695_function_type_params_skip_phantom_stubs(), test_pep695_outer_type_param_does_not_leak_to_top_level_sibling(), test_pep695_paramspec_and_typevartuple_skipped()

### Community 655 - "test_ruby_underscore_ids.py"
Cohesion: 0.53
Nodes (8): _calls(), _extract(), _ids_by_label(), _one(), test_bang_and_singleton_twins_are_both_kept(), test_cross_file_calls_land_on_the_named_twin(), test_members_without_a_twin_keep_their_ids(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 656 - "test_rust_in_file_call_binding.py"
Cohesion: 0.42
Nodes (8): _edges(), test_bare_call_never_binds_to_a_method_and_member_call_never_to_a_free_fn(), test_call_on_a_type_the_file_does_not_implement_gets_no_edge(), test_enum_variant_constructor_is_still_a_reference(), test_primitive_and_path_qualified_impl_types_bind(), test_self_call_binds_to_the_callers_own_type(), test_self_call_to_another_files_impl_still_resolves(), test_type_qualified_call_binds_to_that_types_method()

### Community 657 - "test_scala_underscore_ids.py"
Cohesion: 0.53
Nodes (8): _calls(), _extract(), _ids_by_label(), _one(), test_case_only_twins_are_both_kept(), test_getter_keeps_its_id_and_setter_is_its_own_node(), test_members_without_a_twin_keep_their_ids(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 658 - "test_swift_underscore_ids.py"
Cohesion: 0.55
Nodes (8): _calls(), _extract(), _ids_by_label(), _one(), test_case_only_twin_in_an_extension_is_kept(), test_cross_file_typed_receiver_binds_the_exact_twin(), test_typed_receiver_calls_reach_each_twin(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 659 - "test_ts_decorator_chains.py"
Cohesion: 0.42
Nodes (8): _class_nid(), _has_deco(), test_parenthesized_chain_on_one_line(), test_parenthesized_chain_with_newline_before_dot(), test_parenthesized_identifier_receiver_parses_clean(), test_recovered_non_call_parenthesized_expression_gets_no_edge(), test_warning_names_the_multiline_region_not_an_earlier_recovery(), _write()

### Community 660 - "test_ts_factory_call_ownership.py"
Cohesion: 0.36
Nodes (7): test_factory_method_ids_and_local_bindings_follow_their_owners(), test_returned_arrows_keep_the_factory_receiver(), test_returned_factory_methods_own_their_calls(), test_scoped_const_call_uses_imported_function(), test_scoped_const_does_not_guess_at_local_bindings(), test_scoped_const_requires_one_exported_callable(), test_scoped_const_uses_runtime_module_bindings()

### Community 661 - "cargo_introspect.py"
Cohesion: 0.31
Nodes (4): _discover_root_manifest(), _load_toml(), _member_manifest_paths(), package_name()

### Community 662 - "_csharp_pick_overload"
Cohesion: 0.22
Nodes (5): _csharp_collapse_overloads(), _resolve_csharp_constructor_calls(), _pick(), _csharp_pick_overload(), _first_fitting_overload()

### Community 663 - "_resolve_csharp_member_calls"
Cohesion: 0.38
Nodes (9): _resolve_csharp_member_calls(), _call_return_type_nid(), _field_type_nid(), _head_is_visible_value(), _key(), _method_on_type_or_bases(), _park_if_absent(), _receiver_path_type() (+1 more)

### Community 664 - "extract_zig"
Cohesion: 0.31
Nodes (7): extract_zig(), add_edge(), add_node(), _extract_import(), walk(), walk_calls(), _is_tagged_union()

### Community 665 - "load_memory_docs"
Cohesion: 0.20
Nodes (6): load_memory_docs(), load_learning_for_report(), test_dead_ends_and_corrections_follow_doc_order(), test_load_memory_docs_missing_dir_is_empty(), test_load_memory_docs_orders_by_date_then_filename(), test_load_memory_docs_skips_foreign_and_sorts()

### Community 666 - "dynamic_import.ts"
Cohesion: 0.27
Nodes (5): loadStatic(), pollMessages(), processInbound(), ./mayaEngine.js, ./queue.js

### Community 667 - "TSampleF"
Cohesion: 0.24
Nodes (8): btnOkClick(), TSampleF, FormShow(), TSampleF, Sample, TButton, btnOkClick(), FormShow()

### Community 668 - "test_dart_underscore_ids.py"
Cohesion: 0.51
Nodes (7): _edges(), _extract(), _ids_by_label(), _one(), test_name_with_no_twin_keeps_its_id(), test_twins_in_different_classes_of_one_file_are_kept(), test_underscore_twin_keeps_its_own_node_and_edges()

### Community 669 - "test_decl_def_merge_edge_scope.py"
Cohesion: 0.38
Nodes (6): _corpus(), _edges(), test_header_impl_pair_is_still_folded_once(), test_output_does_not_depend_on_input_order(), test_recursive_call_survives_a_header_impl_fold(), test_same_stem_files_keep_their_own_member_edges()

### Community 670 - "test_elixir_underscore_ids.py"
Cohesion: 0.53
Nodes (7): _calls(), _extract(), _ids_by_label(), _one(), test_bang_and_dunder_twins_are_both_kept(), test_cross_module_calls_land_on_the_named_twin(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 671 - "_self_attr_call_targets"
Cohesion: 0.20
Nodes (5): _self_attr_call_targets(), test_python_self_attr_call_ambiguous_or_missing_method_adds_no_edge(), test_python_self_attr_call_resolves_across_an_import(), test_python_self_attr_call_resolves_to_constructor_class_same_file(), test_python_self_attr_call_uses_the_annotation()

### Community 672 - "test_go_import_repoint.py"
Cohesion: 0.53
Nodes (7): _edges(), _extract(), _file_node(), test_intra_module_import_reaches_every_file_of_the_package(), test_repoint_keeps_the_call_edge_and_adds_no_self_import(), test_stdlib_and_external_imports_stay_sinks(), _write_module()

### Community 673 - "test_god_nodes_cli.py"
Cohesion: 0.44
Nodes (8): _run(), test_god_nodes_cli_json(), test_god_nodes_cli_missing_graph_errors(), test_god_nodes_cli_text_output(), test_god_nodes_cli_top_limits(), test_god_nodes_cli_top_zero_and_negative(), test_god_nodes_cli_underscore_alias(), _write_graph()

### Community 674 - "test_java_enum_members.py"
Cohesion: 0.36
Nodes (5): _extract(), _methods_of(), test_call_between_enum_methods_is_captured(), test_enum_constants_still_emit_case_of_edges(), test_enum_method_and_constructor_attach_to_the_enum()

### Community 675 - "test_java_lombok_getter.py"
Cohesion: 0.44
Nodes (6): _graph(), test_class_level_getter_skips_static_fields(), test_generated_getter_looks_like_a_hand_written_one(), test_getter_name_follows_lombok(), test_no_extra_getter_node(), test_static_getter_chain_reaches_the_member()

### Community 676 - "test_java_scoped_type_fqn.py"
Cohesion: 0.51
Nodes (6): _targets(), test_anonymous_class_body_sees_types_of_enclosing_class(), test_anonymous_class_does_not_shadow_same_package_interface(), test_enum_constant_does_not_answer_for_a_class(), test_nested_type_resolves_in_its_own_outer_class(), _write()

### Community 677 - "test_kotlin_underscore_ids.py"
Cohesion: 0.53
Nodes (7): _calls(), _extract(), _ids_by_label(), _one(), test_case_only_twins_in_a_companion_are_kept(), test_typed_receiver_calls_reach_each_twin(), test_underscore_twin_keeps_its_own_node_and_calls()

### Community 678 - "_setting_edges"
Cohesion: 0.33
Nodes (10): _schema_text(), _setting_edges(), test_settings_block_file_links_to_its_own_schema(), test_settings_block_in_section_extracted_when_one_block_defines_it(), test_settings_block_in_section_inferred_when_several_blocks_define_it(), test_settings_in_snippet_follow_the_sections_that_render_it(), test_settings_in_snippets_and_unknown_ids_are_ambiguous(), test_settings_section_in_block_follows_the_static_parent_section() (+2 more)

### Community 679 - "test_objc_category_portable_ids.py"
Cohesion: 0.56
Nodes (7): _edges(), _extract(), _project(), test_category_class_and_methods_get_repo_relative_ids(), test_no_id_carries_the_checkout_path(), test_relative_input_paths_give_the_same_ids(), test_two_checkouts_give_the_same_graph()

### Community 680 - "test_pascal_resolution.py"
Cohesion: 0.31
Nodes (6): _call_edge(), _find_raw_call(), _labels(), test_calls_resolve_across_files_via_inherits_chain(), test_cross_file_calls_do_not_cross_unrelated_classes(), test_single_file_extraction_reports_unresolved_inherited_call()

### Community 681 - "test_phantom_cross_package_call.py"
Cohesion: 0.56
Nodes (7): _calls(), test_imported_cross_file_call_still_resolves(), test_many_files_do_not_collapse_onto_one_export(), test_non_js_single_candidate_cross_file_still_resolves(), test_same_file_call_unaffected(), test_unimported_cross_package_call_emits_no_edge(), _write()

### Community 682 - "test_py_incremental_shadowing_module.py"
Cohesion: 0.40
Nodes (5): _run(), _shape(), test_importer_follows_added_python_module_or_package(), test_py_shadowed_importers_selection(), _write()

### Community 683 - "test_python_import_never_resolves_to_itself.py"
Cohesion: 0.29
Nodes (6): _build(), test_a_real_in_repo_import_still_resolves(), test_a_same_named_module_in_another_package_still_resolves(), test_external_base_aliased_in_a_same_named_module_is_not_a_self_loop(), test_uses_of_the_alias_do_not_point_at_the_local_class(), test_warm_rebuild_keeps_the_fix()

### Community 684 - "test_python_imported_call_caller_collision.py"
Cohesion: 0.33
Nodes (6): _call_edges(), _extract(), test_both_declarations_survive_as_distinct_nodes(), test_class_field_reference_stays_on_the_class_not_a_method(), test_private_main_call_not_attributed_to_public_main(), test_underscore_sibling_without_collision_is_unchanged()

### Community 685 - "test_resolve_memoization.py"
Cohesion: 0.29
Nodes (5): test_absolute_path_lookup_skips_getcwd(), test_cache_is_cwd_sensitive(), test_exception_paths_match_resolve(), test_matches_path_resolve(), test_resolves_once_per_distinct_path()

### Community 686 - "_run"
Cohesion: 0.31
Nodes (8): _run(), test_tree_cli_absolute_root_mismatch_exits_1(), test_tree_cli_default_root_succeeds(), test_tree_cli_directory_cap_serializes_existing_schema(), check_keys(), test_tree_cli_negative_cap_does_not_write_html(), test_tree_cli_partial_match_root_succeeds(), _write_graph()

### Community 687 - "test_ts_local_alias_calls.py"
Cohesion: 0.40
Nodes (6): _edges(), test_local_alias_does_not_guess(), test_local_alias_does_not_shadow_the_import_path(), test_local_function_alias_hoisted_target(), test_local_function_alias_inside_nested_callable(), test_local_function_alias_resolves()

### Community 688 - "test_tsconfig_declaration_targets.py"
Cohesion: 0.38
Nodes (6): _edges(), test_exact_paths_alias_references_its_file(), test_external_or_missing_extends_keeps_its_stub(), test_local_extends_points_at_the_real_config(), test_paths_use_baseurl_inherited_through_extends(), test_wildcard_or_missing_paths_target_gets_no_edge()

### Community 689 - "sample.ex"
Cohesion: 0.25
Nodes (3): MyApp.Accounts.User, create(), validate()

### Community 690 - "sample.csproj"
Cohesion: 0.22
Nodes (6): net8.0, FluentValidation (11.9.0), MediatR (12.2.0), Microsoft.AspNetCore.Authentication.JwtBearer (8.0.0), Swashbuckle.AspNetCore (6.5.0), Microsoft.NET.Sdk.Web

### Community 691 - "resolve_dfm_handlers"
Cohesion: 0.28
Nodes (3): _method_name(), resolve_dfm_handlers(), _sibling_unit_files()

### Community 692 - "_resolve_typescript_member_calls"
Cohesion: 0.33
Nodes (7): _resolve_typescript_member_calls(), exact_property_type(), _field_type(), _key(), _names_its_type(), outer_file(), property_path_receiver()

### Community 693 - "Vec3"
Cohesion: 0.25
Nodes (6): dot3(), saxpy(), Vec3, x, y, z

### Community 694 - "compilerOptions"
Cohesion: 0.22
Nodes (8): @tsconfig/strictest/tsconfig.json, compilerOptions, module, outDir, strict, target, extends, include

### Community 695 - "Widget"
Cohesion: 0.28
Nodes (3): Widget, -refresh, -render

### Community 696 - "TXForm"
Cohesion: 0.28
Nodes (7): FillAkord, TfrmFillAkord, Load(), TForm, TXForm, Refresh(), XFormP

### Community 697 - "TBaseGadget"
Cohesion: 0.28
Nodes (7): BaseGadget, TObject, TBaseGadget, Prepare(), DerivedGadget, TDerivedGadget, Run()

### Community 699 - "sample_calls.py"
Cohesion: 0.39
Nodes (4): Analyzer, compute_score(), normalize(), run_analysis()

### Community 700 - "test_build_located_semantic_identity.py"
Cohesion: 0.33
Nodes (7): _located_nodes(), test_ast_twin_remains_canonical_despite_semantic_location_drift(), test_disabled_dedup_keeps_distinct_semantic_ids_at_identical_locations(), test_distinct_same_file_locations_preserve_ids_and_edges(), test_empty_no_dedup_merge_keeps_located_graph(), test_fresh_merge_honors_disabled_semantic_dedup(), test_full_build_honors_disabled_semantic_dedup()

### Community 701 - "test_cpp_member_call_by_receiver_type.py"
Cohesion: 0.36
Nodes (6): _calls(), test_a_local_in_one_function_does_not_retype_a_parameter_in_another(), test_auto_receiver_keeps_its_in_file_binding(), test_base_pointer_call_reaches_the_base_method(), test_this_call_keeps_in_file_binding(), test_typed_local_receiver_still_resolves()

### Community 702 - "test_cpp_method_declarations.py"
Cohesion: 0.47
Nodes (7): _extract(), _labels(), _rel(), test_data_member_is_still_a_field(), test_declared_virtual_and_prototype_are_methods(), test_override_definition_shares_the_declaration_node(), test_pure_virtual_method_is_a_method_node()

### Community 703 - "test_cross_language_call_resolution.py"
Cohesion: 0.58
Nodes (6): _call_edges(), test_jvm_interop_kotlin_call_to_java_still_resolves(), test_python_call_does_not_bind_to_kotlin_function(), test_same_language_callback_still_resolves(), test_tsx_callback_does_not_bind_to_kotlin_method(), _write()

### Community 704 - "test_merge_does_not_delete_an_unrelated_node_sharing_a_half_id"
Cohesion: 0.22
Nodes (5): _methods_owned_by(), test_merge_does_not_delete_an_unrelated_node_sharing_a_half_id(), test_outer_partial_halves_in_path_colliding_files_merge(), test_partial_half_colliding_with_an_underscore_sibling_keeps_its_members(), test_partial_half_with_a_path_colliding_id_keeps_its_members()

### Community 705 - "test_dedup_prefix_derived_words.py"
Cohesion: 0.31
Nodes (4): _same_file_pair(), test_prefix_derived_word_is_not_merged_as_a_typo(), test_suffix_inflection_still_merges(), test_sync_and_async_client_docstrings_keep_their_own_rationale()

### Community 706 - "test_extract_reports_skipped_media.py"
Cohesion: 0.42
Nodes (5): _run(), test_media_only_corpus_reports_skipped_audio_file(), test_mixed_repo_reports_media_alongside_code(), test_no_media_prints_no_media_notice(), _write_silence_wav()

### Community 707 - "test_falkordb_integration.py"
Cohesion: 0.25
Nodes (4): _connect(), db(), test_push_to_falkordb_creates_expected_graph(), test_push_to_falkordb_is_idempotent()

### Community 708 - "test_file_truncation_warning.py"
Cohesion: 0.28
Nodes (4): _reset_warn_flag(), test_read_files_exceeding_char_cap_warns(), test_read_files_under_char_cap_does_not_warn(), test_read_files_warns_once_across_multiple_oversized_files()

### Community 709 - "test_go_package_var_type_refs.py"
Cohesion: 0.44
Nodes (6): _extract(), _file_refs(), test_a_type_inside_a_var_closure_body_is_not_credited_to_the_file(), test_an_external_type_does_not_bind_to_a_local_type_or_mint_call_nodes(), test_composite_literal_and_bare_new_types_are_referenced_by_the_file(), test_wire_bind_new_types_are_referenced_by_the_file()

### Community 710 - "test_import_self_loops.py"
Cohesion: 0.47
Nodes (6): _built_import_self_loops(), _import_self_loops(), test_python_external_import_matching_current_basename_has_no_self_loop(), test_recursive_call_self_loop_is_preserved(), test_rust_import_matching_current_basename_has_no_self_loop(), _write()

### Community 711 - "test_incremental_partner_collision_closure.py"
Cohesion: 0.39
Nodes (4): _apply(), _run(), _shape(), test_widened_partner_keeps_its_salted_ids()

### Community 712 - "test_java_parameter_shadowing.py"
Cohesion: 0.47
Nodes (5): _targets(), test_a_constructor_parameter_hides_the_field(), test_a_parameter_hides_the_field(), test_a_type_variable_parameter_hides_the_field(), test_the_field_is_still_the_receiver_where_nothing_hides_it()

### Community 713 - "test_js_destructured_export.py"
Cohesion: 0.36
Nodes (6): _extract(), test_exported_destructure_emits_one_node_per_name(), test_renamed_property_exports_under_its_key_not_its_local_alias(), test_rest_pattern_is_skipped_not_mangled(), test_single_name_import_resolves_to_its_own_node(), test_unexported_require_destructure_does_not_create_a_colliding_node()

### Community 714 - "test_js_nested_function_enclosing_locals.py"
Cohesion: 0.42
Nodes (5): _edges_to_spec(), test_enclosing_binding_is_not_linked_to_another_files_function(), test_flat_function_local_still_has_no_edge(), test_imported_function_passed_from_nested_function_keeps_its_edge(), test_sibling_functions_const_does_not_hide_the_import()

### Community 715 - "test_pi_guard_install.py"
Cohesion: 0.22
Nodes (3): test_pi_guard_delegates_to_host_and_propagates_failure(), test_pi_guard_path_is_a_complete_packaged_extension(), test_pi_guard_without_host_does_not_create_configuration()

### Community 716 - "test_python_aliased_call_in_method.py"
Cohesion: 0.36
Nodes (6): _calls_to_f(), test_aliased_call_in_a_decorated_class_method_is_linked(), test_aliased_call_in_a_decorated_function_is_linked(), test_aliased_call_in_a_method_is_linked(), test_aliased_call_in_a_staticmethod_is_linked(), test_control_aliased_call_in_a_plain_function_still_linked()

### Community 717 - "test_python_cross_file_uses_scan.py"
Cohesion: 0.33
Nodes (5): _extract(), test_absolute_imports_do_not_scan_every_stem(), endswith(), test_references_credit_the_outermost_local_symbol_at_its_first_line(), _uses()

### Community 718 - "test_python_forward_ref_file_id.py"
Cohesion: 0.39
Nodes (6): _check(), _extract(), test_forward_ref_keeps_file_node_single_file(), test_forward_ref_keeps_file_node_with_importer(), test_imported_same_name_in_subdirectory_keeps_cross_file_rewire(), test_same_named_function_is_not_a_type_reference_target()

### Community 719 - "test_python_import_scope_leak_5421.py"
Cohesion: 0.47
Nodes (5): _calls_targets(), _node_ids(), test_own_function_local_import_still_resolves_correctly(), test_sibling_function_call_not_shadowed_by_unrelated_local_import(), _write()

### Community 720 - "test_resolve_memo_shared.py"
Cohesion: 0.33
Nodes (6): _memo_keys(), _seed_memo(), test_detect_clears_the_memo(), test_extract_clears_the_memo(), test_relative_path_follows_chdir(), test_resolve_cached_matches_path_resolve()

### Community 721 - "test_rust_prelude_trait_edges.py"
Cohesion: 0.39
Nodes (7): _check_trait_edges(), test_fn_sugar_supertrait_does_not_inherit_its_parameter_type(), test_higher_ranked_fn_supertrait_does_not_inherit_its_parameter_type(), test_locally_defined_prelude_trait_keeps_its_trait_edge(), test_prelude_supertrait_does_not_inherit_its_type_argument(), test_prelude_trait_impl_does_not_implement_its_type_argument(), test_user_trait_with_type_argument_keeps_its_trait_edge()

### Community 722 - "test_scala_abstract_methods.py"
Cohesion: 0.50
Nodes (7): _calls(), _extract(), _method_edge(), test_abstract_class_deferred_method_is_a_node(), test_deferred_method_with_params_is_a_node(), test_deferred_method_without_parens_is_a_node(), test_pure_interface_trait_keeps_every_contract_method()

### Community 723 - "test_skill_code_only_incremental_update.py"
Cohesion: 0.36
Nodes (5): _artifact(), _python_blocks(), _run_code(), _section(), test_codex_code_only_update_materializes_and_merges_fresh_ast()

### Community 724 - "test_sql_plpgsql_body_reads.py"
Cohesion: 0.36
Nodes (4): _body_edges(), _plpgsql(), test_partly_parsed_plpgsql_body_keeps_reads_and_writes_once(), test_plpgsql_bodies_that_already_worked_are_unchanged()

### Community 725 - "test_swift_computed_properties.py"
Cohesion: 0.47
Nodes (3): _labels(), _rel(), TestSwiftComputedProperties

### Community 726 - "test_ts_new_expression_calls.py"
Cohesion: 0.47
Nodes (6): _calls(), test_js_new_expression_emits_calls_edge(), test_ts_member_new_expression_raw_calls(), test_ts_new_expression_emits_calls_edge_in_file(), test_ts_new_expression_resolves_cross_file(), test_tsx_new_expression_emits_calls_edge()

### Community 727 - "format_node_refs"
Cohesion: 0.25
Nodes (4): format_node_refs(), humanize_label(), node_display_name(), truncate_text()

### Community 728 - "_resolve_csharp_extension_calls"
Cohesion: 0.39
Nodes (5): _csharp_keyword_type(), _resolve_csharp_extension_calls(), _key(), _resolve_type_nid(), _same_type()

### Community 729 - "package.json"
Cohesion: 0.25
Nodes (7): description, license, name, pi, extensions, private, type

### Community 730 - "_path_match"
Cohesion: 0.36
Nodes (3): _match_file_impact(), _path_match(), TestPathMatch

### Community 731 - "lessons_fresh"
Cohesion: 0.25
Nodes (6): lessons_fresh(), test_lessons_fresh_false_when_graph_newer(), test_lessons_fresh_false_when_graph_sidecar_newer(), test_lessons_fresh_false_when_memory_newer(), test_lessons_fresh_missing_output_is_not_fresh(), test_lessons_fresh_true_when_output_newer_than_inputs()

### Community 732 - "load_validated_semantic_fragment"
Cohesion: 0.25
Nodes (4): load_validated_semantic_fragment(), test_load_validated_semantic_fragment_accepts_valid(), test_load_validated_semantic_fragment_rejects_invalid_json(), test_load_validated_semantic_fragment_rejects_oversize_before_parse()

### Community 733 - "iter_raw_calls"
Cohesion: 0.25
Nodes (4): iter_raw_calls(), test_iter_raw_calls_drops_non_dict_items_in_list(), test_iter_raw_calls_skips_non_dict_per_file_entries(), test_iter_raw_calls_skips_non_list_raw_calls()

### Community 734 - "_attach_files"
Cohesion: 0.29
Nodes (5): _attach_files(), _ensure_dir(), _finalise(), _make_truncation_leaf(), _repo_groups()

### Community 735 - "TPanel"
Cohesion: 0.25
Nodes (5): TButton, TPanel, TLabel, TSampleForm, TTimer

### Community 737 - "test_c_macro_block_calls.py"
Cohesion: 0.43
Nodes (5): _calls(), test_atomic_block_style_macro(), test_call_inside_block_macro_is_kept(), test_cpp_foreach_with_declaration_argument(), test_cpp_local_class_method_keeps_its_own_boundary()

### Community 738 - "test_cpp_incremental_type_resolution.py"
Cohesion: 0.39
Nodes (4): _assert_call(), _corpus(), test_cli_extract_retains_unchanged_cpp_type_facts(), test_watcher_rebuild_retains_unchanged_cpp_type_facts()

### Community 739 - "test_cross_repo_external_call_guards.py"
Cohesion: 0.29
Nodes (3): _graph(), test_cross_repo_calls_honor_csharp_using_visibility(), test_real_csharp_external_receiver_does_not_bind_to_unrelated_repo_type()

### Community 740 - "_store_call"
Cohesion: 0.25
Nodes (4): _store_call(), test_as_cast_receiver_resolves_to_cast_type(), test_cast_receiver_resolves_to_cast_type(), test_property_receiver_shadows_same_named_type()

### Community 741 - "test_dart_generic_type_params.py"
Cohesion: 0.57
Nodes (5): _extract(), _ref_targets(), test_dart_class_extends_and_body_lookups_skip_class_type_params(), test_dart_generic_function_and_method_declarations_emit_no_phantom_type_params(), test_dart_typedef_and_expression_lookups_preserved()

### Community 742 - "test_elixir_defdelegate.py"
Cohesion: 0.54
Nodes (5): _edges(), _graph(), test_defdelegate_defines_functions(), test_defdelegate_leaves_no_dangling_edges(), test_defdelegate_same_module_calls_resolve()

### Community 743 - "test_incremental_import_salted_target.py"
Cohesion: 0.43
Nodes (4): _run(), _shape(), test_update_of_importer_keeps_salted_import_target(), _write()

### Community 744 - "test_java_anonymous_class.py"
Cohesion: 0.57
Nodes (6): _edges(), _extract(), _find(), test_anonymous_class_member_call_resolves_to_enclosing_method(), test_anonymous_class_members_get_nodes_and_method_edges(), test_two_anonymous_classes_in_one_method_do_not_collide()

### Community 745 - "test_java_lang_annotation_stubs.py"
Cohesion: 0.39
Nodes (4): _attribute_targets(), _extract(), test_java_lang_annotations_leave_no_stub(), test_project_annotations_named_like_java_lang_keep_their_edge()

### Community 746 - "test_js_module_level_anonymous_calls.py"
Cohesion: 0.39
Nodes (5): _extract(), test_direct_import_collision_is_a_known_remaining_gap(), test_named_enclosing_function_case_is_unaffected(), test_nested_anonymous_closures_both_attribute_to_the_file_node(), test_same_file_call_inside_anonymous_top_level_closure_is_captured()

### Community 747 - "test_js_nested_function_scope.py"
Cohesion: 0.43
Nodes (6): _calls(), test_arrow_components_keep_their_own_inner_functions(), test_inner_function_does_not_take_a_top_level_functions_callers(), test_inner_function_does_not_take_an_imported_functions_callers(), test_same_inner_name_in_two_functions_binds_to_its_own(), test_siblings_and_deeper_inner_functions_still_resolve()

### Community 748 - "_md_link_fixture"
Cohesion: 0.25
Nodes (4): _md_link_fixture(), test_markdown_link_edges_emitted(), test_markdown_link_edges_resolve_to_real_nodes(), test_markdown_link_skips_external_and_images()

### Community 749 - "_used"
Cohesion: 0.29
Nodes (7): _by_label(), test_settings_bracket_form_links(), test_settings_global_links_to_schema_line(), test_settings_hostile_schema_is_treated_as_missing(), test_settings_in_nested_comment_and_t_prefix_ignored(), test_settings_missing_id_is_ambiguous_unresolved(), _used()

### Community 750 - "test_no_cluster_run_only_keys.py"
Cohesion: 0.57
Nodes (5): _corpus(), _run(), test_extract_no_cluster_omits_run_only_keys(), test_run_only_keys_are_the_ones_extract_returns(), test_update_no_cluster_first_build_matches_a_rebuild()

### Community 751 - "test_ollama_retry_cap.py"
Cohesion: 0.39
Nodes (5): _capture_client_kwargs(), test_api_timeout_is_passed_to_client(), test_cloud_backend_keeps_default_retries(), test_ollama_defaults_to_zero_sdk_retries(), test_ollama_honors_explicit_max_retries()

### Community 752 - "test_python_reexport_type_binding.py"
Cohesion: 0.43
Nodes (4): _edge_set(), _settings_stub_count(), test_reexported_type_reference_binds_to_single_located_def(), test_unresolved_type_references_coalesce_to_unique_def()

### Community 753 - "test_rust_type_parameter_references.py"
Cohesion: 0.50
Nodes (5): _graph(), _references(), test_qualified_path_matching_a_type_parameter_is_kept(), test_real_types_are_still_referenced(), test_type_parameters_emit_no_references()

### Community 754 - "test_skill_version_warning.py"
Cohesion: 0.36
Nodes (4): _make_skill(), test_matching_version_is_silent(), test_skill_newer_than_package_recommends_upgrade_not_install(), test_skill_older_than_package_recommends_install()

### Community 755 - "test_sql_oracle_editionable.py"
Cohesion: 0.36
Nodes (4): _graph(), test_edition_keyword_matches_plain_ddl(), test_edition_trigger_keeps_its_subject_table(), test_edition_word_alone_is_not_a_routine()

### Community 756 - "test_swift_macro_declarations.py"
Cohesion: 0.39
Nodes (6): _calls(), _labels(), test_attached_macro_declaration_is_extracted(), test_call_inside_macro_argument_still_resolves(), test_freestanding_macro_declaration_is_extracted(), test_freestanding_macro_invocation_resolves_to_declaration()

### Community 757 - "graph_path"
Cohesion: 0.25
Nodes (3): graph_path(), _links(), _nodes()

### Community 758 - "_assert_wiki_complete"
Cohesion: 0.25
Nodes (3): _assert_wiki_complete(), test_to_wiki_unicode_case_fold_collision_keeps_both_articles(), test_to_wiki_unicode_case_fold_relabel_removes_stale_twin()

### Community 760 - "_unquote_git_path"
Cohesion: 0.29
Nodes (3): _unquote_git_path(), test_post_commit_changed_list_matches_real_non_ascii_files(), test_unquote_git_path()

### Community 763 - "SampleSpec"
Cohesion: 0.29
Nodes (4): SampleSpec, "should handle #input and return #expected", "should not change value when it's already correct", "should process valid input"

### Community 764 - "Foo"
Cohesion: 0.38
Nodes (3): Foo, value, main()

### Community 765 - "sample_php_listen.php"
Cohesion: 0.43
Nodes (6): EventServiceProvider, NotifyAdmins, OrderPlaced, SendWelcomeEmail, ShipOrder, UserRegistered

### Community 767 - "test_hyperedge_roundtrip.py"
Cohesion: 0.57
Nodes (5): _node(), _roundtrip(), test_full_wipeout_emits_one_aggregate_warning(), test_nested_only_slot_is_read_and_reexported_to_both_slots(), test_top_level_slot_roundtrips_unchanged()

### Community 768 - "test_js_require_external_package_call.py"
Cohesion: 0.48
Nodes (3): test_a_resolvable_require_still_suppresses_its_binding_node(), test_new_through_an_external_package_require_stays_visible(), _write()

### Community 769 - "test_label_cli_drops_sentinel_and_bare_key_echoes"
Cohesion: 0.29
Nodes (4): test_label_cli_drops_sentinel_and_bare_key_echoes(), test_label_cli_missing_only_preserves_existing_labels(), test_label_cli_passes_model_override(), fake_generate()

### Community 770 - "_atx_headings"
Cohesion: 0.29
Nodes (4): _atx_headings(), test_markdown_heading_closing_sequence_is_not_part_of_the_label(), test_markdown_heading_indented_up_to_three_spaces_is_a_heading(), test_markdown_heading_keeps_a_hash_that_is_part_of_the_text()

### Community 771 - "test_js_liquid_keeps_liquid_references_handles_windows_separators"
Cohesion: 0.38
Nodes (5): _target_matches_relative(), test_js_liquid_keeps_liquid_references(), test_js_liquid_keeps_liquid_references_handles_windows_separators(), _as_windows_path(), _with_windows_separators()

### Community 772 - "test_go_method_declaration_emits_refs_only_when_name_present"
Cohesion: 0.38
Nodes (5): test_go_method_declaration_emits_refs_only_when_name_present(), _guarded_by_name_node(), _is_guarded(), _stmt_chain(), _is_early_return_on_falsy_name_node()

### Community 773 - "test_python_nested_class_identity.py"
Cohesion: 0.48
Nodes (5): _extract(), test_nested_class_decorators_and_docstrings_have_real_owners(), test_nested_class_identity_is_stable_across_cache_and_checkout(), test_same_name_as_parent_has_distinct_identity(), test_same_named_nested_classes_keep_nodes_methods_and_parent()

### Community 774 - "test_qualified_annotation_stub_bind.py"
Cohesion: 0.43
Nodes (3): _edge_set(), test_bare_underscore_class_does_not_absorb_sibling_reference(), test_qualified_annotation_does_not_bind_to_private_local_class()

### Community 776 - "test_ts_this_field_memo.py"
Cohesion: 0.52
Nodes (4): _receivers(), _source(), test_arrow_function_keeps_outer_this(), test_this_field_memo_is_per_file()

### Community 778 - "sample_doctest.cpp"
Cohesion: 0.33
Nodes (3): "addition works", "handles \"quoted\" names", "subtraction works"

### Community 779 - "SamplePackage"
Cohesion: 0.33
Nodes (5): FCL, LCL, sampleutils, sample, SamplePackage

### Community 780 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 781 - "generate_overview_cards"
Cohesion: 0.33
Nodes (3): derive_flow_chain(), generate_overview_cards(), section_edge_summary()

### Community 782 - "_resolve_go_member_calls"
Cohesion: 0.47
Nodes (5): _resolve_go_member_calls(), declared_go_type(), _key(), promoted_methods(), same_package_types()

### Community 783 - "walk_manifest"
Cohesion: 0.47
Nodes (5): walk_manifest(), _collect_string_nodes(), find_modulename_entries(), _psd1_collect_string_literals(), _walk()

### Community 786 - "_topology_signature_for_compare"
Cohesion: 0.40
Nodes (3): _topology_signature_for_compare(), _combine(), _elem_digest()

### Community 787 - "sample.sh"
Cohesion: 0.53
Nodes (5): APP_ENV, build(), deploy(), sample.sh script, test_suite()

### Community 788 - "sample_php_container.php"
Cohesion: 0.67
Nodes (4): AppServiceProvider, CashierGateway, PaymentGateway, StripeGateway

### Community 789 - "test_csharp_delegate_declarations.py"
Cohesion: 0.60
Nodes (4): _extract(), _node(), test_delegate_is_a_sourced_node_not_a_sourceless_stub(), test_namespaced_delegate_is_scoped_and_sourced()

### Community 790 - "test_partial_halves_within_one_csproj_still_merge"
Cohesion: 0.33
Nodes (3): test_partial_halves_within_one_csproj_still_merge(), test_same_namespace_partials_in_different_assemblies_not_merged(), _widget_methods_by_assembly()

### Community 791 - "test_save_manifest_reuses_prior_hash_for_unchanged_rows"
Cohesion: 0.33
Nodes (3): test_save_manifest_reuses_prior_hash_for_unchanged_rows(), test_save_manifest_reuses_the_detect_read(), _boom()

### Community 792 - "test_ignored_dir_pruned_walk_never_lists_contents"
Cohesion: 0.33
Nodes (3): test_ignored_dir_pruned_walk_never_lists_contents(), test_negation_does_not_disable_directory_pruning(), tracking_walk()

### Community 793 - "test_backup_same_day_retries_missing_sidecar"
Cohesion: 0.33
Nodes (3): test_backup_failed_copy_warns_and_returns_none(), failing_copy2(), test_backup_same_day_retries_missing_sidecar()

### Community 794 - "test_extract_js_destructured_require_named_symbols"
Cohesion: 0.33
Nodes (3): _cjs_require_with_targets(), test_extract_js_destructured_require_named_symbols(), test_extract_js_member_require_emits_property_symbol()

### Community 797 - "test_go_package_var_calls.py"
Cohesion: 0.53
Nodes (4): _calls(), test_a_call_inside_a_package_level_var_closure_is_credited_to_the_file(), test_a_same_file_call_in_a_package_level_var_initialiser_is_credited_to_the_file(), test_a_var_declared_inside_a_function_stays_with_the_function()

### Community 801 - "test_owned_type_sources.py"
Cohesion: 0.73
Nodes (5): run(), test_abstract_method_omissions_do_not_drop_concrete_method(), test_callback_local_method_preserved_named_function_local_omitted(), test_same_basename_sources_do_not_suppress_other_callers(), triples()

### Community 802 - "test_tree_html_malformed.py"
Cohesion: 0.33
Nodes (3): test_build_tree_coerces_null_and_numeric_labels_for_code_nodes(), test_build_tree_skips_non_dict_nodes_and_non_string_source_file(), test_write_tree_html_handles_malformed_graph_json()

### Community 803 - "test_rebuild_code_sidecar_writes_are_atomic_and_labels_first"
Cohesion: 0.53
Nodes (5): test_rebuild_code_sidecar_writes_are_atomic_and_labels_first(), _label(), _tracking_open(), _tracking_replace(), _tracking_write_text()

### Community 806 - "main.liquid"
Cohesion: 0.40
Nodes (4): general.ok, assets/missing.css, snippets/missing-card.liquid, missing.key

### Community 810 - "TOtherGadget"
Cohesion: 0.40
Nodes (3): OtherGadget, TObject, TOtherGadget

### Community 813 - "TStranger"
Cohesion: 0.40
Nodes (3): TObject, Stranger, TStranger

### Community 814 - "TChildForm"
Cohesion: 0.40
Nodes (3): TChildForm, TFrameWidget, TPanel

### Community 815 - "TChildForm"
Cohesion: 0.40
Nodes (3): TChildForm, TFrameWidget, TPanel

### Community 820 - "sample.sln"
Cohesion: 0.70
Nodes (3): Domain, WebApi, Tests

### Community 822 - "test_extract_memory_release.py"
Cohesion: 0.60
Nodes (3): _graph(), test_to_json_bytes_unchanged_on_forced_and_guarded_writes(), test_to_json_hyperedge_wipe_warning_still_reads_previous_graph()

### Community 825 - "test_kotlin_generic_type_params.py"
Cohesion: 0.60
Nodes (3): _sourceless(), test_generic_class_and_method_type_params_mint_no_stub(), test_user_and_container_types_still_referenced()

### Community 826 - "test_kotlin_typealias_declarations.py"
Cohesion: 0.60
Nodes (3): _extract(), _node(), test_typealias_is_a_sourced_node_not_a_sourceless_stub()

### Community 827 - "_graph_json"
Cohesion: 0.50
Nodes (4): _graph_json(), _links(), test_two_updates_give_the_same_graph(), test_update_after_the_missing_file_appears_resolves_the_edge()

### Community 833 - "test_incremental_rebuild_preserves_call_to_unchanged_typescript_target"
Cohesion: 0.50
Nodes (3): test_incremental_rebuild_preserves_call_to_unchanged_typescript_target(), has_call(), node_id()

### Community 839 - "SAMPLE"
Cohesion: 0.67
Nodes (3): SAMPLE, HELPER-PARA, MAIN-PARA

### Community 840 - "App"
Cohesion: 0.83
Nodes (3): App(), fmtCount(), fmtDate()

### Community 844 - "test_extract_warns_sql_grammar_failed_to_load"
Cohesion: 0.50
Nodes (3): test_extract_sql_reports_load_failure_not_missing(), _broken_import(), test_extract_warns_sql_grammar_failed_to_load()

### Community 847 - "test_pascal_no_duplicate_method_edges_tree_sitter"
Cohesion: 0.50
Nodes (3): _dup_edges(), test_pascal_no_duplicate_method_edges_regex(), test_pascal_no_duplicate_method_edges_tree_sitter()

### Community 850 - "_section"
Cohesion: 0.67
Nodes (3): _section(), test_uninstall_empties_symlink_target_and_keeps_link(), test_uninstall_still_deletes_a_regular_file_left_empty()

### Community 875 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\env.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\env.py, hash, mtime

### Community 876 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0002_add_preview_columns.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0002_add_preview_columns.py, hash, mtime

### Community 877 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0003_make_siege_date_nullable.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0003_make_siege_date_nullable.py, hash, mtime

### Community 878 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0004_add_post_priority_config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0004_add_post_priority_config.py, hash, mtime

### Community 879 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0005_add_description_to_post_priority_config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0005_add_description_to_post_priority_config.py, hash, mtime

### Community 880 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0006_power_level_and_drop_sort_value.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0006_power_level_and_drop_sort_value.py, hash, mtime

### Community 881 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0007_fix_group_number_max.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0007_fix_group_number_max.py, hash, mtime

### Community 882 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0008_add_matched_condition_id_to_position.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0008_add_matched_condition_id_to_position.py, hash, mtime

### Community 883 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0009_add_discord_id_to_member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0009_add_discord_id_to_member.py, hash, mtime

### Community 884 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0010_add_last_seen_changelog_at_to_member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0010_add_last_seen_changelog_at_to_member.py, hash, mtime

### Community 885 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0011_add_post_suggest_preview.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\alembic\\versions\\0011_add_post_suggest_preview.py, hash, mtime

### Community 886 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\attack_day.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\attack_day.py, hash, mtime

### Community 887 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\auth.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\auth.py, hash, mtime

### Community 888 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\autofill.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\autofill.py, hash, mtime

### Community 889 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\board.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\board.py, hash, mtime

### Community 890 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\buildings.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\buildings.py, hash, mtime

### Community 891 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\changelog.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\changelog.py, hash, mtime

### Community 892 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\comparison.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\comparison.py, hash, mtime

### Community 893 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\discord_sync.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\discord_sync.py, hash, mtime

### Community 894 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\health.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\health.py, hash, mtime

### Community 895 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\images.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\images.py, hash, mtime

### Community 896 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\lifecycle.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\lifecycle.py, hash, mtime

### Community 897 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\members.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\members.py, hash, mtime

### Community 898 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\notifications.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\notifications.py, hash, mtime

### Community 899 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\post_priority_config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\post_priority_config.py, hash, mtime

### Community 900 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\post_suggestions.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\post_suggestions.py, hash, mtime

### Community 901 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\posts.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\posts.py, hash, mtime

### Community 902 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\reference.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\reference.py, hash, mtime

### Community 903 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\siege_members.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\siege_members.py, hash, mtime

### Community 904 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\sieges.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\sieges.py, hash, mtime

### Community 905 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\validation.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\validation.py, hash, mtime

### Community 906 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\version.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\api\\version.py, hash, mtime

### Community 907 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\config.py, hash, mtime

### Community 908 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\base.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\base.py, hash, mtime

### Community 909 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\__init__.py, hash, mtime

### Community 910 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\seeds.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\seeds.py, hash, mtime

### Community 911 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\session.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\db\\session.py, hash, mtime

### Community 912 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\dependencies\\auth.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\dependencies\\auth.py, hash, mtime

### Community 913 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\dependencies\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\dependencies\\__init__.py, hash, mtime

### Community 914 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\__init__.py, hash, mtime

### Community 915 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\main.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\main.py, hash, mtime

### Community 916 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\middleware.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\middleware.py, hash, mtime

### Community 917 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building_group.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building_group.py, hash, mtime

### Community 918 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building.py, hash, mtime

### Community 919 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building_type_config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\building_type_config.py, hash, mtime

### Community 920 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\enums.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\enums.py, hash, mtime

### Community 921 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\__init__.py, hash, mtime

### Community 922 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\member_post_preference.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\member_post_preference.py, hash, mtime

### Community 923 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\member.py, hash, mtime

### Community 924 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\notification_batch.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\notification_batch.py, hash, mtime

### Community 925 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\notification_batch_result.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\notification_batch_result.py, hash, mtime

### Community 926 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\position.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\position.py, hash, mtime

### Community 927 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_active_condition.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_active_condition.py, hash, mtime

### Community 928 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_condition.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_condition.py, hash, mtime

### Community 929 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_priority_config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post_priority_config.py, hash, mtime

### Community 930 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\post.py, hash, mtime

### Community 931 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\siege_member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\siege_member.py, hash, mtime

### Community 932 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\siege.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\models\\siege.py, hash, mtime

### Community 933 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\rate_limit.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\rate_limit.py, hash, mtime

### Community 934 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\attack_day.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\attack_day.py, hash, mtime

### Community 935 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\autofill.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\autofill.py, hash, mtime

### Community 936 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\board.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\board.py, hash, mtime

### Community 937 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\building.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\building.py, hash, mtime

### Community 938 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\changelog.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\changelog.py, hash, mtime

### Community 939 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\common.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\common.py, hash, mtime

### Community 940 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\comparison.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\comparison.py, hash, mtime

### Community 941 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\__init__.py, hash, mtime

### Community 942 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\member.py, hash, mtime

### Community 943 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post_condition.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post_condition.py, hash, mtime

### Community 944 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post.py, hash, mtime

### Community 945 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post_suggestions.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\post_suggestions.py, hash, mtime

### Community 946 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\siege_member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\siege_member.py, hash, mtime

### Community 947 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\siege.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\siege.py, hash, mtime

### Community 948 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\validation.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\validation.py, hash, mtime

### Community 949 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\version.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\schemas\\version.py, hash, mtime

### Community 950 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\attack_day.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\attack_day.py, hash, mtime

### Community 951 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\autofill.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\autofill.py, hash, mtime

### Community 952 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\board.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\board.py, hash, mtime

### Community 953 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\bot_client.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\bot_client.py, hash, mtime

### Community 954 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\building_capacity.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\building_capacity.py, hash, mtime

### Community 955 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\buildings.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\buildings.py, hash, mtime

### Community 956 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\comparison.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\comparison.py, hash, mtime

### Community 957 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\discord_sync.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\discord_sync.py, hash, mtime

### Community 958 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\image_gen.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\image_gen.py, hash, mtime

### Community 959 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\lifecycle.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\lifecycle.py, hash, mtime

### Community 960 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\members.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\members.py, hash, mtime

### Community 961 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\notification_message.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\notification_message.py, hash, mtime

### Community 962 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\post_suggestions.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\post_suggestions.py, hash, mtime

### Community 963 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\posts.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\posts.py, hash, mtime

### Community 964 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\reference.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\reference.py, hash, mtime

### Community 965 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\siege_members.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\siege_members.py, hash, mtime

### Community 966 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\sieges.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\sieges.py, hash, mtime

### Community 967 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\validation.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\services\\validation.py, hash, mtime

### Community 968 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\telemetry.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\app\\telemetry.py, hash, mtime

### Community 969 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\scripts\\seed_demo.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\scripts\\seed_demo.py, hash, mtime

### Community 970 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\scripts\\seed.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\scripts\\seed.py, hash, mtime

### Community 971 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\conftest.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\conftest.py, hash, mtime

### Community 972 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\__init__.py, hash, mtime

### Community 973 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_attack_day.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_attack_day.py, hash, mtime

### Community 974 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_auth.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_auth.py, hash, mtime

### Community 975 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_auth_rate_limit.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_auth_rate_limit.py, hash, mtime

### Community 976 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_autofill.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_autofill.py, hash, mtime

### Community 977 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_board.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_board.py, hash, mtime

### Community 978 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_bot_client.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_bot_client.py, hash, mtime

### Community 979 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_buildings.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_buildings.py, hash, mtime

### Community 980 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_changelog.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_changelog.py, hash, mtime

### Community 981 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_comparison.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_comparison.py, hash, mtime

### Community 982 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_config_endpoint.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_config_endpoint.py, hash, mtime

### Community 983 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_config.py, hash, mtime

### Community 984 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_cors.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_cors.py, hash, mtime

### Community 985 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_discord_sync.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_discord_sync.py, hash, mtime

### Community 986 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_enums.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_enums.py, hash, mtime

### Community 987 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_health.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_health.py, hash, mtime

### Community 988 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_image_gen.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_image_gen.py, hash, mtime

### Community 989 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_lifecycle_integration.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_lifecycle_integration.py, hash, mtime

### Community 990 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_lifecycle.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_lifecycle.py, hash, mtime

### Community 991 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_member_changelog_column.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_member_changelog_column.py, hash, mtime

### Community 992 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_members.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_members.py, hash, mtime

### Community 993 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_notification_message.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_notification_message.py, hash, mtime

### Community 994 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_notifications.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_notifications.py, hash, mtime

### Community 995 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_post_suggestions_integration.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_post_suggestions_integration.py, hash, mtime

### Community 996 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_post_suggestions.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_post_suggestions.py, hash, mtime

### Community 997 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_posts.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_posts.py, hash, mtime

### Community 998 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_reference.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_reference.py, hash, mtime

### Community 999 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_schema.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_schema.py, hash, mtime

### Community 1000 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_seed_canonical.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_seed_canonical.py, hash, mtime

### Community 1001 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_seed_demo.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_seed_demo.py, hash, mtime

### Community 1002 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_sieges.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_sieges.py, hash, mtime

### Community 1003 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_telemetry.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_telemetry.py, hash, mtime

### Community 1004 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_validation.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_validation.py, hash, mtime

### Community 1005 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_version.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\backend\\tests\\test_version.py, hash, mtime

### Community 1006 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\config.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\config.py, hash, mtime

### Community 1007 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\discord_client.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\discord_client.py, hash, mtime

### Community 1008 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\http_api.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\http_api.py, hash, mtime

### Community 1009 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\__init__.py, hash, mtime

### Community 1010 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\telemetry.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\app\\telemetry.py, hash, mtime

### Community 1011 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\conftest.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\conftest.py, hash, mtime

### Community 1012 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\__init__.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\__init__.py, hash, mtime

### Community 1013 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_discord_client.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_discord_client.py, hash, mtime

### Community 1014 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_get_guild_member.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_get_guild_member.py, hash, mtime

### Community 1015 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_http_api.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_http_api.py, hash, mtime

### Community 1016 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_telemetry.py"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\bot\\tests\\test_telemetry.py, hash, mtime

### Community 1017 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\board.spec.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\board.spec.ts, hash, mtime

### Community 1018 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\siege-lifecycle.spec.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\siege-lifecycle.spec.ts, hash, mtime

### Community 1019 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\smoke.spec.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\e2e\\smoke.spec.ts, hash, mtime

### Community 1020 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\eslint.config.js"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\eslint.config.js, hash, mtime

### Community 1021 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\playwright.config.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\playwright.config.ts, hash, mtime

### Community 1022 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\postcss.config.js"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\postcss.config.js, hash, mtime

### Community 1023 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\board.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\board.ts, hash, mtime

### Community 1024 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\changelog.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\changelog.ts, hash, mtime

### Community 1025 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\client.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\client.ts, hash, mtime

### Community 1026 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\config.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\config.ts, hash, mtime

### Community 1027 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\members.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\members.ts, hash, mtime

### Community 1028 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\notifications.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\api\\notifications.ts, hash, mtime

### Community 1029 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\App.tsx"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\App.tsx, hash, mtime

### Community 1030 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\main.tsx"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\main.tsx, hash, mtime

### Community 1031 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\vite-env.d.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\src\\vite-env.d.ts, hash, mtime

### Community 1032 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\tailwind.config.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\tailwind.config.ts, hash, mtime

### Community 1033 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\vite.config.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\vite.config.ts, hash, mtime

### Community 1034 - "I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\vitest.config.ts"
Cohesion: 0.67
Nodes (3): I:\\games\\raid\\siege-web\\.worktrees\\experiment-graphify-dry-run-doc\\frontend\\vitest.config.ts, hash, mtime

## Ambiguous Edges - Review These
- `main.liquid` → `assets/missing.css`  [AMBIGUOUS]
  tests/fixtures/liquid_theme_broken/sections/main.liquid · relation: references
- `main.liquid` → `snippets/missing-card.liquid`  [AMBIGUOUS]
  tests/fixtures/liquid_theme_broken/sections/main.liquid · relation: imports
- `main.liquid` → `missing.key`  [AMBIGUOUS]
  tests/fixtures/liquid_theme_broken/sections/main.liquid · relation: references

## Knowledge Gaps
- **105 isolated node(s):** `RFC-8089`, `graphifyy`, `Invoice.Tax`, `TaxConverter`, `User.Name` (+100 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 9285 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **144 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `extract()` connect `extract` to `extract.py`, `test_extract.py`, `pathlib`, `test_languages.py`, `cli.py`, `_read_text`, `test_build.py`, `test_analyze.py`, `os`, `extract_js`, `watch.py`, `build_from_json`, `test_js_import_resolution.py`, `_edge_labels`, `test_multilang.py`, `test_ruby_resolution.py`, `affected_nodes`, `test_cache.py`, `extract_cpp`, `extract_python`, `pytest`, `test_dotnet.py`, `normalize_id`, `save_cached`, `load_cached`, `_get_extractor`, `_resolve_single_node`, `_load_graphifyignore`, `test_php_language_construct_calls.py`, `extract_objc`, `test_java_member_calls.py`, `test_vbnet_extractor.py`, `main`, `test_yaml_extraction.py`, `parametrize`, `load_platforms`, `build`, `_extract`, `test_ts_receiver_member_calls.py`, `test_python_parse_release.py`, `test_language_overrides.py`, `god_nodes`, `set_language_overrides`, `test_pascal_singleton_resolution.py`, `test_cobol_extractor.py`, `test_solidity_extractor.py`, `test_cross_repo_member_calls.py`, `test_go_qualified_resolution.py`, `test_indirect_dispatch.py`, `test_manifest_ingest.py`, `extract_php`, `test_extract_twice_failing_file_carries_error_marker`, `test_kotlin_grammar.py`, `extract_scala`, `_rewire_unique_stub_nodes`, `test_rust_self_member_calls.py`, `tempfile`, `test_python_underscore_resolution.py`, `test_terse_commands.py`, `test_c_include_resolution.py`, `test_rust_use_trees.py`, `test_src_layout_import_resolution.py`, `test_type_only_import_cycles.py`, `test_csharp_verbatim_interpolation.py`, `test_terraform_modules.py`, `test_sql_tsql_procedures.py`, `test_csharp_object_creation.py`, `test_go_receiver_member_calls.py`, `test_cpp_conditional_initializers.py`, `test_php_member_call_gaps.py`, `test_theme_gate.py`, `test_cpp_alias_member_resolution.py`, `test_incremental.py`, `test_js_dynamic_imports.py`, `test_python_import_resolution.py`, `extract_ejs`, `test_symbol_resolution.py`, `test_csharp_qualified_receiver_calls.py`, `test_java_interface_dispatch.py`, `_theme`, `test_csharp_contextual_keyword_names.py`, `test_indirect_call_block_scoped_shadow.py`, `_vault_extract`, `test_rust_crate_use_scope.py`, `test_affected_overrides.py`, `test_ext_tagged_id_clash.py`, `test_indirect_call_function_expression_shadow.py`, `test_java_overloads.py`, `csharp.py`, `CsharpNameResolver`, `test_csharp_extension_resolution.py`, `test_liquid_extractor.py`, `test_swift_cross_file_calls.py`, `test_python_local_import_memo.py`, `test_indirect_call_file_scope_callback_shadow.py`, `test_markdown_code_spans.py`, `resolver_registry.py`, `resolve_bash_source_edges`, `test_partial_extraction_warning.py`, `test_cpp_template_members.py`, `test_file_id_collision_4854.py`, `test_jsconfig_baseurl.py`, `test_shopify_theme_json_extractor.py`, `test_objc_field_table_remap.py`, `test_css_extractor.py`, `test_cpp_inherited_member_resolution.py`, `_extract`, `test_go_same_file_receiver_calls.py`, `_corpus`, `test_csharp_interface_dispatch.py`, `io`, `test_csharp_member_nodes.py`, `warnings`, `test_rust_use_module_path_scaling.py`, `extract_vue`, `test_r_extractor.py`, `csharp_extension_harness.py`, `test_cpp_objc_cross_file_calls.py`, `test_csharp_underscore_collisions.py`, `test_source_file_encoding.py`, `_is_file_node_label`, `test_workers_by_work_size.py`, `test_cpp_qualified_type_refs.py`, `_bash_5574_theme`, `test_js_dynamic_import_affected.py`, `test_kotlin_java_call_edges_4935.py`, `test_python_decorators.py`, `test_inferred_confidence_rubric.py`, `test_pascal_base_class_resolution.py`, `test_cpp_forward_declarations.py`, `test_csharp_explicit_interface.py`, `test_python_local_import_call_shadowing_5421.py`, `test_rust_scoped_call_resolution.py`, `test_ts_import_type_arguments.py`, `test_ts_typed_property_receivers.py`, `test_unmapped_at_alias_resolution.py`, `test_csharp_method_owner_labels.py`, `test_elixir_qualified_calls.py`, `test_go_builtin_call_targets.py`, `test_go_embedded_method_promotion.py`, `test_js_extends_require_4688.py`, `test_python_inherited_method_calls.py`, `test_python_member_call_language_gate.py`, `test_rust_use_self_module.py`, `test_sourceless_call_targets.py`, `test_swift_protocol_dispatch.py`, `test_inherited_field_receivers.py`, `extract_c`, `_resolve_python_member_calls`, `test_cpp_type_alias.py`, `test_cross_extension_reexport_self_cycle.py`, `test_csharp_enclosing_nested_types.py`, `test_csharp_member_chain_calls.py`, `test_elixir_import_resolution.py`, `test_failed_ast_replacement.py`, `test_java_type_resolution.py`, `test_lua_import.py`, `test_php_static_call_resolution.py`, `test_python_builtin_call_shadowing_4989.py`, `test_rust_case_collisions.py`, `test_undirected_mutual_call.py`, `test_4874_jvm_resolution.py`, `test_csharp_enum_members.py`, `test_csharp_overloads.py`, `_built`, `test_imported_export_forwarding.py`, `test_issue_3405_python_resolution.py`, `test_python_package_reexport_module_call.py`, `test_ts_inheritance.py`, `_build`, `test_cpp_forward_receiver_completion.py`, `test_go_type_alias.py`, `test_indirect_call_external_import_shadow.py`, `test_indirect_dispatch_module_attr.py`, `test_js_member_collisions.py`, `test_objc_category_interfaces.py`, `test_rust_impl_method_collisions.py`, `test_ts_decorators.py`, `test_erlang_extractor.py`, `test_cpp_member_declaration_identity.py`, `_calls`, `test_elixir_unqualified_call_scope.py`, `test_go_interface_methods.py`, `test_package_json_subpath_imports.py`, `test_php_class_const_initializer_refs.py`, `test_php_member_collisions.py`, `test_ts_indexed_access_properties.py`, `test_typescript_enum_members.py`, `test_astro_import_ids.py`, `test_cpp_std_stubs.py`, `test_csharp_extension_metadata.py`, `test_dts_extensionless_import.py`, `test_go_interface_dispatch.py`, `test_loose_sibling_import_resolution.py`, `test_objc_method_collisions.py`, `test_objc_property_ivar_receivers.py`, `test_php_receiver_member_calls.py`, `test_python_enclosing_scope_shadow.py`, `test_python_external_import_calls.py`, `test_python_type_alias.py`, `Path`, `test_repeated_python_calls_keep_all_sites_and_real_missing_callers`, `test_ts_object_alias_methods.py`, `bench_extract.py`, `test_csharp_partial_classes.py`, `test_csharp_field_generic_args.py`, `test_csharp_receiver_type_names.py`, `test_csharp_var_call_return_type.py`, `test_extract_cache_location.py`, `test_file_node_id_spec.py`, `test_php_type_resolution.py`, `test_python_injected_factory_calls.py`, `test_python_pytest_fixture_receivers.py`, `test_python_typed_receiver_calls.py`, `test_confidence_score_output.py`, `test_csharp_generic_callsites.py`, `test_csharp_static_property_receiver.py`, `test_go_package_type_fold.py`, `test_go_same_name_receiver_across_packages.py`, `test_indirect_call_arrow_single_param_shadow.py`, `test_indirect_call_catch_binding_shadow.py`, `test_java_method_references.py`, `test_kotlin_function_references.py`, `test_lua_method_calls.py`, `test_node_id_canonical.py`, `test_objc_enum_declarations.py`, `test_python_property_reads.py`, `test_qualified_type_competition.py`, `test_skill_codex_semantic_merge.py`, `test_solidity_inherited_calls.py`, `test_ts_namespace.py`, `test_architecture_doc.py`, `test_cpp_anonymous_namespace_receivers.py`, `test_csharp_extension_keyword_types.py`, `test_csharp_foreach_loop_variable.py`, `test_delphi_form_resolution.py`, `test_go_sibling_receiver_with_outside_reference.py`, `test_incremental_added_module_cache.py`, `test_js_require_in_expression.py`, `test_objc_member_calls.py`, `test_phantom_external_import.py`, `test_python_module_instance_calls.py`, `test_python_package_init_module_call.py`, `test_ruby_bare_self_send_calls.py`, `test_swift_import_resolution.py`, `test_ts_import_require.py`, `test_code_stub_not_yaml_key.py`, `test_cpp_receiver_parameters.py`, `test_elixir_keyword_def_calls.py`, `_inferred_uses`, `_python_call_pairs`, `test_js_callback_calls.py`, `test_js_exported_fn_call_resolution.py`, `test_js_namespace_import_call_edges.py`, `test_js_this_member_expressions.py`, `test_jsx_component_usage_calls.py`, `test_objc_callable_markers.py`, `test_php_object_creation.py`, `test_pnpm_workspace_globs.py`, `test_rust_macro_argument_calls.py`, `test_rust_type_alias_union.py`, `test_ts_generators.py`, `test_cpp_underscore_ids.py`, `test_csharp_directive_encoding.py`, `test_csharp_member_calls.py`, `test_csharp_static_chain_extension.py`, `test_duplicate_annotation_edges.py`, `test_go_method_value_indirect_calls.py`, `test_java_underscore_ids.py`, `test_js_facts_parallel.py`, `test_kotlin_interface_dispatch.py`, `test_kotlin_object_literal.py`, `Path`, `test_lua_underscore_ids.py`, `test_python_bare_call_not_enclosing_method.py`, `test_python_lambda_call_shadowing.py`, `test_python_module_call_exact_name.py`, `test_python_overload_impl_location.py`, `test_python_param_call_shadowing.py`, `test_python_pep695_type_params.py`, `test_ruby_underscore_ids.py`, `test_rust_in_file_call_binding.py`, `test_scala_underscore_ids.py`, `test_swift_underscore_ids.py`, `test_ts_decorator_chains.py`, `test_ts_factory_call_ownership.py`, `_csharp_pick_overload`, `test_dart_underscore_ids.py`, `test_decl_def_merge_edge_scope.py`, `test_elixir_underscore_ids.py`, `_self_attr_call_targets`, `test_go_import_repoint.py`, `test_java_enum_members.py`, `test_java_lombok_getter.py`, `test_java_scoped_type_fqn.py`, `test_kotlin_underscore_ids.py`, `test_objc_category_portable_ids.py`, `test_pascal_resolution.py`, `test_phantom_cross_package_call.py`, `test_python_import_never_resolves_to_itself.py`, `test_python_imported_call_caller_collision.py`, `test_ts_local_alias_calls.py`, `test_tsconfig_declaration_targets.py`, `test_cpp_member_call_by_receiver_type.py`, `test_cpp_method_declarations.py`, `test_cross_language_call_resolution.py`, `test_dedup_prefix_derived_words.py`, `test_go_package_var_type_refs.py`, `test_import_self_loops.py`, `test_java_parameter_shadowing.py`, `test_js_destructured_export.py`, `test_js_nested_function_enclosing_locals.py`, `test_python_aliased_call_in_method.py`, `test_python_cross_file_uses_scan.py`, `test_python_forward_ref_file_id.py`, `test_python_import_scope_leak_5421.py`, `test_resolve_memo_shared.py`, `test_rust_prelude_trait_edges.py`, `test_scala_abstract_methods.py`, `test_ts_new_expression_calls.py`, `test_c_macro_block_calls.py`, `test_cross_repo_external_call_guards.py`, `test_elixir_defdelegate.py`, `test_java_anonymous_class.py`, `test_java_lang_annotation_stubs.py`, `test_js_module_level_anonymous_calls.py`, `test_js_nested_function_scope.py`, `_md_link_fixture`, `test_no_cluster_run_only_keys.py`, `test_python_reexport_type_binding.py`, `test_rust_type_parameter_references.py`, `test_swift_macro_declarations.py`, `test_js_require_external_package_call.py`, `test_python_nested_class_identity.py`, `test_qualified_annotation_stub_bind.py`, `test_csharp_delegate_declarations.py`, `test_go_package_var_calls.py`, `test_js_dynamic_import_query.py`, `test_nested_type_owners.py`, `test_owned_type_sources.py`, `_drop_shadowed_csharp_partial_bases`, `importlib_util`, `test_go_type_refs_go_definitions.py`, `test_js_require_binding_shadow.py`, `test_kotlin_generic_type_params.py`, `test_kotlin_typealias_declarations.py`, `test_ts_generic_type_params.py`, `test_3252_repoint_visits_only_the_importing_files_edges`, `test_extract_warns_sql_grammar_failed_to_load`, `test_extract_resolves_colliding_scopes_independently`, `test_python_aliased_call_survives_warm_cache`, `test_python_unresolved_member_calls_do_not_bind_to_bare_function`?**
  _High betweenness centrality (0.162) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `extract()` (e.g. with `.resolve_label()` and `test_architecture_documents_extract_as_taking_a_list()`) actually correct?**
  _`extract()` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8089`, `graphifyy`, `Invoice.Tax` to the rest of the system?**
  _105 weakly-connected nodes found - possible missing edges._
- **Should `engine.py` be split into smaller, more focused modules?**
  _Cohesion score 0.008288850131247468 - nodes in this community are weakly interconnected._
- **Why does `build_from_json()` connect `build_from_json` to `test_extract.py`, `pathlib`, `test_languages.py`, `cli.py`, `extract`, `networkx`, `to_json`, `test_build.py`, `test_confidence_score_output.py`, `test_analyze.py`, `os`, `watch.py`, `test_js_import_resolution.py`, `test_cli_export.py`, `affected_nodes`, `build_merge`, `graphify/cluster.py`, `extract_python`, `_labels`, `json`, `normalize_id`, `test_phantom_external_import.py`, `test_vbnet_extractor.py`, `main`, `test_swift_import_resolution.py`, `test_yaml_extraction.py`, `build`, `generate`, `test_multigraph_diagnostics.py`, `test_export_control_characters.py`, `god_nodes`, `test_reflect.py`, `test_lost_saved_semantic_nodes.py`, `test_go_qualified_resolution.py`, `test_manifest_ingest.py`, `finalize_raw_graph_endpoints`, `test_terraform.py`, `Path`, `tempfile`, `test_terse_commands.py`, `ingest_scip_json`, `_shortest_path_text`, `test_src_layout_import_resolution.py`, `test_type_only_import_cycles.py`, `test_terraform_modules.py`, `test_alias_folding.py`, `_reconcile_existing_graph`, `test_csharp_object_creation.py`, `test_scip_ingest.py`, `test_tsconfig_declaration_targets.py`, `test_php_member_call_gaps.py`, `test_build_located_semantic_identity.py`, `test_python_import_resolution.py`, `test_falkordb_integration.py`, `test_import_self_loops.py`, `_theme`, `test_obsidian_vault_migration.py`, `validate_extraction`, `csharp.py`, `test_liquid_extractor.py`, `test_swift_cross_file_calls.py`, `test_python_reexport_type_binding.py`, `test_rust_type_parameter_references.py`, `test_hyperedge_roundtrip.py`, `test_shopify_theme_json_extractor.py`, `test_qualified_annotation_stub_bind.py`, `test_css_extractor.py`, `io`, `sanitize_semantic_fragment`, `test_cpp_objc_cross_file_calls.py`, `test_prune_sweeps_orphans.py`, `_is_file_node_label`, `test_external_stub_endpoints.py`, `test_cpp_forward_declarations.py`, `test_csharp_method_owner_labels.py`, `test_query_names_its_graph.py`, `test_java_type_resolution.py`, `test_lua_import.py`, `test_undirected_mutual_call.py`, `test_4874_jvm_resolution.py`, `_built`, `test_cpp_member_declaration_identity.py`, `test_semantic_similarity.py`, `_semantic_id_remap`, `graphify/__init__.py`, `test_dts_extensionless_import.py`, `test_loose_sibling_import_resolution.py`, `test_repeated_python_calls_keep_all_sites_and_real_missing_callers`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._

### Low-confidence Hints
_AMBIGUOUS edges — the extractor was unsure. Verify before acting on these._

- **What is the exact relationship between `main.liquid` and `assets/missing.css`?**
  _Edge tagged AMBIGUOUS (relation: references) - confidence is low._
- **What is the exact relationship between `main.liquid` and `snippets/missing-card.liquid`?**
  _Edge tagged AMBIGUOUS (relation: imports) - confidence is low._