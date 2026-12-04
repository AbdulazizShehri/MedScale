#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

/// Serializes the listed fields of a view-model into a JSON object with the
/// same snake_case keys, so DTOs stay a literal projection of Core rows.
#[macro_export]
macro_rules! obj {
    ($v:expr => $($f:ident),* $(,)?) => {
        serde_json::json!({ $( stringify!($f): &$v.$f ),* })
    };
}

mod audio_model_manager;
mod cmd_core;
mod cmd_ops;
mod cmd_research;
mod help;
mod host;
mod instance_lock;
mod navigation_policy;
mod startup_failure;
mod synthesis;
mod webview_privacy;

fn startup_init_script(prefs: &host::SavedUiPrefs) -> String {
    let mut lines = vec!["(function(){var r=document.documentElement;if(!r)return;".to_owned()];
    if let Some(theme) = prefs.theme.as_deref() {
        lines.push(format!("r.dataset.theme={};", serde_json::json!(theme)));
    }
    if let Some(density) = prefs.density.as_deref() {
        lines.push(format!("r.dataset.density={};", serde_json::json!(density)));
    }
    let locale = prefs.locale.as_deref().unwrap_or("en");
    let dir = if locale == "ar" { "rtl" } else { "ltr" };
    lines.push(format!(
        "r.lang={};r.dir={};",
        serde_json::json!(locale),
        serde_json::json!(dir)
    ));
    lines.push("})();".to_owned());
    lines.concat()
}

#[cfg(test)]
mod feature_tests;
#[cfg(test)]
mod permission_tests;

/// Every native command the frontend may call. `build.rs` declares the same
/// list in the app manifest and `capabilities/default.json` grants it to the
/// main window only; anything else is refused before it reaches Rust.
fn presentation_builder<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .manage(host::Host::default())
        .invoke_handler(tauri::generate_handler![
            cmd_core::get_shell_status,
            cmd_core::workspace_status,
            cmd_core::ui_prefs_set,
            cmd_core::workspace_open_synthetic,
            cmd_core::workspace_set_aside_synthetic,
            cmd_core::workspace_delete_set_aside_synthetic,
            cmd_core::workspace_create_encrypted,
            cmd_core::workspace_unlock,
            cmd_core::workspace_unlock_with_recovery_code,
            cmd_core::workspace_unlock_moving_session_aside,
            cmd_core::vault_recovery_items,
            cmd_core::vault_recovery_delete,
            cmd_core::vault_recovery_restore,
            cmd_core::vault_change_passphrase,
            cmd_core::vault_replace_recovery_codes,
            cmd_core::vault_backup,
            cmd_core::vault_restore,
            cmd_core::workspace_lock,
            cmd_core::patients_list,
            cmd_core::patient_detail,
            cmd_core::documents_list,
            cmd_core::documents_import_fhir,
            cmd_core::exports_subject,
            cmd_core::evidence_corpus,
            cmd_core::evidence_search,
            cmd_core::insights_overview,
            cmd_core::insights_ask,
            cmd_core::governance_overview,
            cmd_core::about_info,
            help::help_open,
            help::update_check,
            cmd_research::projects_list,
            cmd_research::project_detail,
            cmd_research::project_create,
            cmd_research::project_archive,
            cmd_research::experiment_create,
            cmd_research::data_sources,
            cmd_research::data_add_sample_source,
            cmd_research::data_snapshots,
            cmd_research::data_import_snapshot,
            cmd_research::data_page,
            cmd_research::data_transform,
            cmd_research::analytics_receipts,
            cmd_research::analytics_query,
            cmd_research::knowledge_overview,
            cmd_research::knowledge_build,
            cmd_research::knowledge_search,
            cmd_research::canvas_create,
            cmd_research::canvas_view,
            cmd_research::canvas_add_note,
            cmd_research::canvas_cite,
            cmd_research::canvas_link,
            cmd_research::canvas_remove,
            cmd_research::browse_overview,
            cmd_research::browse_allow,
            cmd_research::browse_disable,
            cmd_research::browse_fetch,
            cmd_research::research_os_rows,
            cmd_research::research_os_act,
            cmd_research::privacy_overview,
            cmd_research::privacy_check_egress,
            cmd_ops::privacy_v4_presets,
            cmd_ops::privacy_v4_deidentify,
            cmd_ops::privacy_v4_risk,
            cmd_ops::clinical_v4_analyze,
            cmd_ops::units_v4_convert,
            cmd_ops::multimodal_v4_process,
            cmd_ops::dicom_v4_deidentify,
            cmd_ops::interop_v4_process,
            cmd_ops::agent_v4_govern,
            cmd_ops::mcp_v4_policy_check,
            cmd_ops::eval_v4_run,
            cmd_ops::models_overview,
            cmd_ops::models_admit_fixture_pack,
            cmd_ops::medagent_runs,
            cmd_ops::medagent_turns,
            cmd_ops::medagent_create_run,
            cmd_ops::medagent_start,
            cmd_ops::medagent_cancel,
            cmd_ops::medagent_execute,
            cmd_ops::medagent_models,
            cmd_ops::medagent_admit_pack,
            cmd_ops::medagent_sources,
            cmd_ops::medagent_create_agent,
            cmd_ops::medagent_revoke_agent,
            cmd_ops::medagent_run_detail,
            cmd_ops::medagent_complete,
            cmd_ops::models_catalog,
            cmd_ops::models_evaluate,
            cmd_ops::models_recommend,
            cmd_ops::models_card,
            cmd_ops::models_preflight,
            cmd_ops::models_local_storage,
            cmd_ops::models_sweep_partials,
            cmd_ops::models_remove_pack,
            cmd_ops::models_evaluate_batch,
            cmd_ops::fleet_overview,
            cmd_ops::fleet_setup_lanes,
            cmd_ops::fleet_create_lane,
            cmd_ops::fleet_create,
            cmd_ops::fleet_dispatch,
            cmd_ops::fleet_execute_lane,
            cmd_ops::fleet_cancel,
            cmd_ops::fleet_detail,
            cmd_ops::fleet_compare,
            cmd_ops::collab_rooms,
            cmd_ops::collab_create_room,
            cmd_ops::collab_room_detail,
            cmd_ops::collab_open_thread,
            cmd_ops::collab_messages,
            cmd_ops::collab_post_message,
            cmd_ops::collab_create_task,
            cmd_ops::collab_complete_task,
            cmd_ops::workflow_overview,
            cmd_ops::audio_overview,
            cmd_ops::audio_source_retention_preview,
            cmd_ops::audio_source_remove_confirmed,
            cmd_ops::audio_import_synthetic,
            cmd_ops::audio_segment,
            cmd_ops::audio_asr_status,
            cmd_ops::audio_model_catalog,
            cmd_ops::audio_model_preflight,
            cmd_ops::audio_model_download_start,
            cmd_ops::audio_model_download_status,
            cmd_ops::audio_model_download_cancel,
            cmd_ops::audio_model_activate_existing,
            cmd_ops::audio_model_remove,
            cmd_ops::audio_model_storage,
            cmd_ops::audio_model_sweep_partials,
            cmd_ops::audio_admit_asr_pack,
            cmd_ops::audio_import_wav,
            cmd_ops::audio_transcribe,
            cmd_ops::audio_transcript_latest,
            cmd_ops::audio_correct,
            cmd_ops::audio_draft_note,
            cmd_ops::skills_v4_execute,
            cmd_ops::python_worker_execute,
        ])
}

fn main() {
    let _ = medscale_contracts::process_hardening::disable_crash_dumps();
    startup_failure::install_panic_hook();
    presentation_builder(tauri::Builder::default().plugin(tauri_plugin_dialog::init()))
        .setup(|app| {
            let data_dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            // Spec 108 step 3: before any window, vault, manifest or staging
            // access, become the only MedScale process for this data dir.
            // Outcomes exit directly; they never reach the WebView2 message.
            if let Err(error) = instance_lock::acquire_for_process(&data_dir) {
                match error {
                    instance_lock::InstanceLockError::AlreadyRunning => {
                        startup_failure::exit_already_running()
                    }
                    instance_lock::InstanceLockError::Unavailable => {
                        startup_failure::exit_instance_unconfirmed()
                    }
                }
            }
            host::remove_legacy_fixture_staging(&data_dir);
            audio_model_manager::sweep_idle_partials(&data_dir);
            let startup_prefs = host::read_saved_ui_prefs(&data_dir);
            if let Ok(mut state) = app.state::<host::Host>().state.lock() {
                state.data_dir = Some(data_dir);
            }
            let config = app
                .config()
                .app
                .windows
                .first()
                .ok_or("missing main window")?;
            let builder = tauri::WebviewWindowBuilder::from_config(app, config)?;
            let builder = match startup_prefs.theme.as_deref() {
                Some("light") => builder
                    .theme(Some(tauri::Theme::Light))
                    .background_color(tauri::webview::Color(244, 244, 243, 255)),
                Some("dark") => builder
                    .theme(Some(tauri::Theme::Dark))
                    .background_color(tauri::webview::Color(0, 0, 0, 255)),
                _ => builder,
            };
            let builder = builder.initialization_script(startup_init_script(&startup_prefs));
            // Test-only: the E2E build exposes WebView2's remote-debugging
            // port to Edge WebDriver (wry's default flags are kept). Release
            // builds never enable `e2e-webdriver`.
            #[cfg(all(windows, feature = "e2e-webdriver"))]
            let builder = builder.additional_browser_args(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port=39517",
            );
            // WebView2 otherwise opens its own connections to Microsoft while the
            // app sits idle. A local-first app shouldn't, so its background
            // networking stays off. wry's default flags are kept, because setting
            // arguments replaces them.
            #[cfg(all(windows, not(feature = "e2e-webdriver")))]
            let builder = builder.additional_browser_args(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,AutofillServerCommunication,OptimizationHints,Translate --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync --no-pings",
            );
            let privacy_tracker = std::sync::Arc::clone(&app.state::<host::Host>().webview_privacy);
            let page_tracker = std::sync::Arc::clone(&privacy_tracker);
            let window = builder
                .on_navigation(|url| {
                    navigation_policy::is_local_application_url(url, cfg!(debug_assertions))
                })
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .on_page_load(move |page_window, payload| {
                    if payload.event() == tauri::webview::PageLoadEvent::Finished {
                        startup_failure::mark_ready();
                        if matches!(
                            page_tracker.get(),
                            webview_privacy::InPrivateVerification::Pending
                                | webview_privacy::InPrivateVerification::ProbeFailed
                        ) {
                            webview_privacy::verify_window(&page_window, &page_tracker);
                        }
                    }
                })
                // InPrivate keeps no browsing state on disk. The test-only
                // `e2e-webdriver` build turns it off because WebView2 then
                // writes no DevTools port file for Edge WebDriver; release
                // builds never enable that feature.
                .incognito(!cfg!(feature = "e2e-webdriver"))
                .build()?;
            webview_privacy::verify_window(&window, &privacy_tracker);
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|error| startup_failure::report_and_exit(&error.to_string()))
        .run(|app, event| {
            // Seal an open encrypted vault before the process exits; managed
            // state is not guaranteed to be dropped on exit.
            if let tauri::RunEvent::Exit = event
                && let Ok(mut state) = app.state::<host::Host>().state.lock()
            {
                if let Some(ws) = state.workspace.as_mut() {
                    let _ = ws.close();
                }
                state.workspace = None;
            }
        });
}
