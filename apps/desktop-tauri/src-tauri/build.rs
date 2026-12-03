/// The E2E WebDriver feature is only for disposable GitHub Actions runners
/// (Windows, Linux or macOS). On Windows it opens WebView2 remote debugging.
/// Prevent an accidental packaged/release build that exposes port 39517 and
/// disables InPrivate. This is a build-time safeguard, not an authorization
/// mechanism against someone intentionally changing source or environment.
fn verify_webdriver_build_scope() {
    println!("cargo:rerun-if-env-changed=MEDSCALE_E2E_WEBDRIVER_CI");
    // Revalidate the CI-only scope when a cached Cargo target changes runners.
    println!("cargo:rerun-if-env-changed=GITHUB_ACTIONS");
    println!("cargo:rerun-if-env-changed=RUNNER_OS");
    if std::env::var_os("CARGO_FEATURE_E2E_WEBDRIVER").is_none() {
        return;
    }
    let allow = std::env::var("MEDSCALE_E2E_WEBDRIVER_CI").as_deref() == Ok("1")
        && std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
        && matches!(
            std::env::var("RUNNER_OS").as_deref(),
            Ok("Windows" | "Linux" | "macOS")
        );
    assert!(
        allow,
        "Refusing e2e-webdriver outside explicit disposable GitHub Actions CI; \
         never package or distribute an E2E WebDriver binary"
    );
}

fn main() {
    verify_webdriver_build_scope();
    // Keep in sync with `generate_handler!` in src/main.rs; capabilities/default.json
    // grants exactly these commands to the main window.
    let attributes =
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "get_shell_status",
            "workspace_status",
            "ui_prefs_set",
            "workspace_open_synthetic",
            "workspace_set_aside_synthetic",
            "workspace_delete_set_aside_synthetic",
            "workspace_create_encrypted",
            "workspace_unlock",
            "workspace_unlock_with_recovery_code",
            "workspace_unlock_moving_session_aside",
            "vault_recovery_items",
            "vault_recovery_delete",
            "vault_recovery_restore",
            "vault_change_passphrase",
            "vault_replace_recovery_codes",
            "vault_backup",
            "vault_restore",
            "workspace_lock",
            "patients_list",
            "patient_detail",
            "documents_list",
            "documents_import_fhir",
            "exports_subject",
            "evidence_corpus",
            "evidence_search",
            "insights_overview",
            "insights_ask",
            "governance_overview",
            "about_info",
            "help_open",
            "update_check",
            "projects_list",
            "project_detail",
            "project_create",
            "project_archive",
            "experiment_create",
            "data_sources",
            "data_add_sample_source",
            "data_snapshots",
            "data_import_snapshot",
            "data_page",
            "data_transform",
            "analytics_receipts",
            "analytics_query",
            "knowledge_overview",
            "knowledge_build",
            "knowledge_search",
            "canvas_create",
            "canvas_view",
            "canvas_add_note",
            "canvas_cite",
            "canvas_link",
            "canvas_remove",
            "browse_overview",
            "browse_allow",
            "browse_disable",
            "browse_fetch",
            "research_os_rows",
            "research_os_act",
            "privacy_overview",
            "privacy_check_egress",
            "privacy_v4_presets",
            "privacy_v4_deidentify",
            "privacy_v4_risk",
            "clinical_v4_analyze",
            "units_v4_convert",
            "multimodal_v4_process",
            "dicom_v4_deidentify",
            "interop_v4_process",
            "agent_v4_govern",
            "mcp_v4_policy_check",
            "eval_v4_run",
            "models_overview",
            "models_admit_fixture_pack",
            "medagent_runs",
            "medagent_turns",
            "medagent_create_run",
            "medagent_start",
            "medagent_cancel",
            "medagent_execute",
            "medagent_models",
            "medagent_admit_pack",
            "medagent_sources",
            "medagent_create_agent",
            "medagent_revoke_agent",
            "medagent_run_detail",
            "medagent_complete",
            "models_catalog",
            "models_evaluate",
            "models_recommend",
            "models_card",
            "models_preflight",
            "models_evaluate_batch",
            "fleet_overview",
            "fleet_setup_lanes",
            "fleet_create_lane",
            "fleet_create",
            "fleet_dispatch",
            "fleet_execute_lane",
            "fleet_cancel",
            "fleet_detail",
            "fleet_compare",
            "collab_rooms",
            "collab_create_room",
            "collab_room_detail",
            "collab_open_thread",
            "collab_messages",
            "collab_post_message",
            "collab_create_task",
            "collab_complete_task",
            "workflow_overview",
            "audio_overview",
            "audio_source_retention_preview",
            "audio_source_remove_confirmed",
            "audio_import_synthetic",
            "audio_segment",
            "audio_asr_status",
            "audio_model_catalog",
            "audio_model_preflight",
            "audio_model_download_start",
            "audio_model_download_status",
            "audio_model_download_cancel",
            "audio_model_activate_existing",
            "audio_model_remove",
            "audio_model_storage",
            "audio_model_sweep_partials",
            "audio_admit_asr_pack",
            "audio_import_wav",
            "audio_transcribe",
            "audio_transcript_latest",
            "audio_correct",
            "audio_draft_note",
            "skills_v4_execute",
            "python_worker_execute",
        ]));
    tauri_build::try_build(attributes).expect("failed to build the constrained Tauri manifest");
}
