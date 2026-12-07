//! End-to-end feature test: every product surface is driven through the
//! production handler, the generated capability context and a real Core
//! session on a fresh synthetic vault. MockRuntime replaces only the WebView.

use serde_json::{Value, json};
use tauri::Manager;
use tauri::test::{MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;

fn origin() -> &'static str {
    if cfg!(any(windows, target_os = "android")) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    }
}

struct Harness {
    _app: tauri::App<MockRuntime>,
    window: tauri::WebviewWindow<MockRuntime>,
    /// Every (command, args, outcome), so a run can be replayed for visual QA.
    log: std::cell::RefCell<Vec<Value>>,
}

impl Harness {
    fn new(name: &str) -> Self {
        Self::start(name, true)
    }

    /// A new app process on the same data directory (an app restart).
    fn restart(name: &str) -> Self {
        Self::start(name, false)
    }

    fn start(name: &str, fresh: bool) -> Self {
        let app = super::presentation_builder(mock_builder())
            .build(tauri::generate_context!())
            .expect("build production context");
        let dir = std::env::temp_dir().join(format!(
            "medscale-tauri-feature-{name}-{}",
            std::process::id()
        ));
        if fresh {
            let _ = std::fs::remove_dir_all(&dir);
        }
        std::fs::create_dir_all(&dir).unwrap();
        app.state::<crate::host::Host>()
            .state
            .lock()
            .unwrap()
            .data_dir = Some(dir);
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        Self {
            _app: app,
            window,
            log: std::cell::RefCell::new(Vec::new()),
        }
    }

    fn call(&self, cmd: &str, args: Value) -> Result<Value, Value> {
        let recorded = args.clone();
        let req = InvokeRequest {
            cmd: cmd.to_owned(),
            callback: tauri::ipc::CallbackFn(0),
            error: tauri::ipc::CallbackFn(1),
            url: origin().parse().unwrap(),
            body: tauri::ipc::InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: tauri::test::INVOKE_KEY.to_owned(),
        };
        let out = get_ipc_response(&self.window, req)
            .map(|body| body.deserialize::<Value>().unwrap_or(Value::Null));
        self.log.borrow_mut().push(match &out {
            Ok(v) => json!({ "cmd": cmd, "args": recorded, "ok": v }),
            Err(e) => json!({ "cmd": cmd, "args": recorded, "err": e }),
        });
        out
    }

    /// Writes the recorded run when MEDSCALE_UI_FIXTURES names a file.
    fn dump(&self) {
        if let Ok(path) = std::env::var("MEDSCALE_UI_FIXTURES") {
            std::fs::write(
                path,
                serde_json::to_vec_pretty(&*self.log.borrow()).unwrap(),
            )
            .unwrap();
        }
    }

    fn ok(&self, cmd: &str, args: Value) -> Value {
        self.call(cmd, args.clone())
            .unwrap_or_else(|e| panic!("{cmd} {args} failed: {e}"))
    }
}

/// The production Tauri IPC endpoint must deny model acquisition before
/// creating a worker, local cache or any network request. This checks the
/// native command path, not only the React consent checkbox.
#[test]
fn model_download_requires_native_consent_and_allowlisted_identity() {
    let h = Harness::new("model-no-consent");
    let data_dir = h
        ._app
        .state::<crate::host::Host>()
        .state
        .lock()
        .unwrap()
        .data_dir()
        .unwrap()
        .to_path_buf();
    let models_dir = data_dir.join("audio-models");
    let existed_before = models_dir.exists();

    let denied = h
        .call(
            "audio_model_download_start",
            json!({ "modelId": "whisper-tiny-en", "consent": false }),
        )
        .unwrap_err();
    assert_eq!(denied["kind"], "denied", "{denied}");
    assert_eq!(
        models_dir.exists(),
        existed_before,
        "no-consent call unexpectedly created a model cache"
    );

    for id in [
        "../../private",
        "https://example.org/weights",
        "unknown-model",
    ] {
        let error = h
            .call(
                "audio_model_download_start",
                json!({ "modelId": id, "consent": true }),
            )
            .unwrap_err();
        assert_eq!(
            error["kind"], "invalid",
            "non-allowlisted model ID {id:?} unexpectedly passed: {error}"
        );
    }

    let cancellation = h
        .call("audio_model_download_cancel", json!({}))
        .unwrap_err();
    assert_eq!(
        cancellation["kind"], "conflict",
        "a rejected download must never leave a running worker"
    );
    let status = h.ok("audio_model_download_status", json!({}));
    assert!(
        status["model_id"].is_null(),
        "refused downloads must not acquire a model: {status}"
    );
    assert_eq!(
        models_dir.exists(),
        existed_before,
        "refused downloads must not write to the model cache"
    );
}

/// Exercises the real named native command across a simulated app restart,
/// without an installed model, microphone, user data or external network.
#[test]
fn confirmed_imported_audio_removal_survives_native_restart() {
    let h = Harness::new("audio-removal-restart");
    h.ok("workspace_open_synthetic", json!({}));
    let project = h.ok(
        "project_create",
        json!({"name": "Disposable audio retention check", "description": null}),
    );
    let project_id = project["id"]
        .as_str()
        .expect("created project ID")
        .to_owned();
    let imported = h.ok("audio_import_synthetic", json!({"projectId": project_id}));
    let source_id = imported["source_id"]
        .as_str()
        .expect("source ID")
        .to_owned();
    let inspected = h.ok(
        "audio_source_retention_preview",
        json!({"projectId": project_id, "sourceId": source_id}),
    );
    assert_eq!(inspected["delete_available"], true, "{inspected}");
    let expected_digest = inspected["expected_digest"]
        .as_str()
        .expect("source SHA-256")
        .to_owned();
    let acknowledged = h.ok(
        "audio_source_remove_confirmed",
        json!({
            "projectId": project_id,
            "sourceId": source_id,
            "expectedDigest": expected_digest,
            "confirmation": format!("REMOVE {source_id} FROM ACTIVE VAULT"),
        }),
    );
    assert_eq!(acknowledged["source_id"], source_id);
    assert_eq!(acknowledged["removed_bytes"], inspected["recording_bytes"]);
    assert!(acknowledged["receipt_id"].is_string(), "{acknowledged}");
    assert_eq!(acknowledged["active_vault_only"], true);
    assert_eq!(acknowledged["older_backups_may_retain_recording"], true);
    h.ok("workspace_lock", json!({}));
    drop(h);

    let restarted = Harness::restart("audio-removal-restart");
    restarted.ok("workspace_open_synthetic", json!({}));
    let overview = restarted.ok("audio_overview", json!({"projectId": project_id}));
    assert!(
        overview["sources"]
            .as_array()
            .expect("source list")
            .iter()
            .all(|s| s["id"] != source_id),
        "a removed source reappeared after native restart: {overview}"
    );
    let inspect_error = restarted
        .call(
            "audio_source_retention_preview",
            json!({"projectId": project_id, "sourceId": source_id}),
        )
        .unwrap_err();
    assert_eq!(inspect_error["kind"], "missing", "{inspect_error}");
    // A second attempt must never silently succeed after restart.
    let repeated = restarted
        .call(
            "audio_source_remove_confirmed",
            json!({
                "projectId": project_id,
                "sourceId": source_id,
                "expectedDigest": expected_digest,
                "confirmation": format!("REMOVE {source_id} FROM ACTIVE VAULT"),
            }),
        )
        .unwrap_err();
    assert_eq!(repeated["kind"], "missing", "{repeated}");
}

#[test]
fn every_surface_runs_against_real_core() {
    let h = Harness::new("all");

    // Workspace gate: nothing works before a vault is open.
    let err = h.call("patients_list", json!({})).unwrap_err();
    assert_eq!(err["kind"], "unavailable", "{err}");
    let status = h.ok("workspace_status", json!({}));
    assert_eq!(status["open"], false);
    assert_eq!(status["sample_workspace_exists"], false);

    // Open the synthetic workspace: fixtures are ingested and promoted.
    let ws = h.ok("workspace_open_synthetic", json!({}));
    assert_eq!(ws["subjects"], 2, "{ws}");
    assert_eq!(
        h.ok("workspace_status", json!({}))["sample_workspace_exists"],
        true
    );

    // Display preferences outlive the WebView, and only known values are kept.
    let prefs = h.ok("workspace_status", json!({}))["ui_prefs"].clone();
    assert_eq!(prefs["theme"], Value::Null, "{prefs}");
    h.ok(
        "ui_prefs_set",
        json!({ "theme": "light", "density": "compact" }),
    );
    let prefs = h.ok("workspace_status", json!({}))["ui_prefs"].clone();
    assert_eq!(prefs["theme"], "light", "{prefs}");
    assert_eq!(prefs["density"], "compact", "{prefs}");
    let err = h
        .call(
            "ui_prefs_set",
            json!({ "theme": "<script>", "density": "compact" }),
        )
        .unwrap_err();
    assert_eq!(err["kind"], "invalid", "{err}");
    assert!(ws["sources"].as_u64().unwrap() >= 10);
    assert_eq!(
        h.ok("get_shell_status", json!({}))["coreConnection"],
        "connected"
    );

    // Patients: real brief/timeline/coverage from Core.
    let patients = h.ok("patients_list", json!({}));
    let subjects = patients["subjects"].as_array().unwrap();
    assert_eq!(subjects.len(), 2);
    let ada = subjects
        .iter()
        .find(|s| s["subject_ref"] == "synthetic-subject-ada")
        .unwrap();
    assert!(
        ada["display_name"].as_str().unwrap().contains("Ada"),
        "{ada}"
    );
    let detail = h.ok(
        "patient_detail",
        json!({ "subjectRef": "synthetic-subject-ada" }),
    );
    assert!(!detail["timeline"].as_array().unwrap().is_empty());
    assert!(
        detail["contracts"]["coverage"]["slots"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["status"] == "unsupported_resource_type"),
        "{}",
        detail["contracts"]["coverage"]
    );
    let other = h.ok(
        "patient_detail",
        json!({ "subjectRef": "synthetic-subject-coverage" }),
    );
    assert!(
        other["contracts"]["coverage"]["slots"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["status"] != "present")
    );
    // A subject outside this workspace is denied, never empty.
    assert_eq!(
        h.call("patient_detail", json!({ "subjectRef": "someone-else" }))
            .unwrap_err()["kind"],
        "denied"
    );
    assert_eq!(
        h.call("patient_detail", json!({ "subjectRef": "../etc" }))
            .unwrap_err()["kind"],
        "invalid"
    );

    // Documents, evidence, insights.
    assert!(
        h.ok("documents_list", json!({}))["sources"]
            .as_array()
            .unwrap()
            .len()
            >= 10
    );
    let corpus = h.ok("evidence_corpus", json!({}));
    assert!(!corpus["documents"].as_array().unwrap().is_empty());
    assert_eq!(
        corpus["origin"], "bundled_synthetic_fixture",
        "the Evidence page must say this is the bundled sample"
    );
    let hits = h.ok(
        "evidence_search",
        json!({ "query": "diabetes", "includeRetracted": false }),
    );
    assert!(hits["relevance_is_not_authority"].as_bool().unwrap_or(true));
    let insights = h.ok("insights_overview", json!({}));
    assert_eq!(insights["cohort_size"], 2, "{insights}");
    // Grounded answers: cited sentences from the corpus, or an abstention.
    let grounded = h.ok(
        "insights_ask",
        json!({ "query": "metformin dose in diabetes" }),
    );
    assert_eq!(grounded["answer"]["abstained"], false, "{grounded}");
    assert_eq!(
        grounded["answer"]["citations"][0]["doc_id"], "doc-dm",
        "{grounded}"
    );
    assert!(grounded["answer"]["citations"][0]["content_digest"].is_string());
    // The only statin document is retracted, so nothing supports it.
    let retracted = h.ok("insights_ask", json!({ "query": "statin myopathy" }));
    assert_eq!(retracted["answer"]["abstained"], true, "{retracted}");

    // Projects.
    let project = h.ok(
        "project_create",
        json!({ "name": "Feature study", "description": null }),
    );
    let pid = project["id"].as_str().unwrap().to_owned();
    assert!(
        h.ok("projects_list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == pid)
    );
    h.ok(
        "experiment_create",
        json!({ "projectId": pid, "name": "Coverage pass" }),
    );
    assert_eq!(
        h.ok("project_detail", json!({ "projectId": pid }))["experiment_count"],
        1
    );

    // Data: sample source → snapshot → page → transform.
    let source = h.ok("data_add_sample_source", json!({ "projectId": pid }));
    let sid = source["source_id"].as_str().unwrap().to_owned();
    assert_eq!(
        h.ok("data_sources", json!({ "projectId": pid }))
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let snap = h.ok("data_import_snapshot", json!({ "sourceId": sid }));
    assert_eq!(snap["rows"], 4);
    let snap_id = snap["id"].as_str().unwrap().to_owned();
    let page = h.ok("data_page", json!({ "snapshotId": snap_id }));
    assert!(page["schema_line"].as_str().unwrap().contains("label"));
    h.ok("data_transform", json!({ "snapshotId": snap_id, "columns": ["label"], "filterColumn": null, "filterOp": null, "filterValue": null, "sort": null }));

    // Analytics: read-only query over the snapshot; writes are denied.
    let q = h.ok("analytics_query", json!({ "projectId": pid, "sql": "SELECT label FROM t", "bindings": format!("t={snap_id}") }));
    assert!(!q["summary"].as_str().unwrap().is_empty());
    let denied = h.ok(
        "analytics_query",
        json!({ "projectId": pid, "sql": "DELETE FROM t", "bindings": format!("t={snap_id}") }),
    );
    assert!(
        denied["summary"]
            .as_str()
            .unwrap()
            .contains("not_read_only"),
        "{denied}"
    );
    assert!(
        !h.ok("analytics_receipts", json!({ "projectId": pid }))
            .as_array()
            .unwrap()
            .is_empty()
    );

    // Knowledge.
    h.ok("knowledge_build", json!({ "projectId": pid }));
    let found = h.ok(
        "knowledge_search",
        json!({ "projectId": pid, "query": "alpha" }),
    );
    h.ok("knowledge_overview", json!({ "projectId": pid }));

    // Research Canvas (R3): create, note, cite a search hit, link, inspect.
    let receipt_id = found["citable"]["receipt_id"].as_str().unwrap().to_owned();
    let first_rank = found["citable"]["hits"][0]["rank"]
        .as_u64()
        .expect("the search has a citable hit");
    let v = h.ok(
        "canvas_create",
        json!({ "projectId": pid, "title": "Alpha review" }),
    );
    let cid = v["canvas"]["header"]["id"].as_str().unwrap().to_owned();
    let rev = |v: &Value| v["canvas"]["revision"].as_u64().unwrap();
    let v = h.ok(
        "canvas_add_note",
        json!({ "canvasId": cid, "revision": rev(&v), "text": "Alpha appears in the data" }),
    );
    assert_eq!(v["unsupported_notes"], json!(["n1"]), "{v}");
    let v = h.ok(
        "canvas_cite",
        json!({ "canvasId": cid, "revision": rev(&v), "receiptId": receipt_id, "rank": first_rank }),
    );
    assert_eq!(v["resolutions"][0]["key"], "e1");
    assert_eq!(v["resolutions"][0]["freshness"], "current");
    let v = h.ok(
        "canvas_link",
        json!({ "canvasId": cid, "revision": rev(&v), "from": "e1", "to": "n1", "relation": "supports" }),
    );
    assert_eq!(
        v["unsupported_notes"],
        json!([]),
        "the note is now supported: {v}"
    );
    assert!(
        !v["evidence_coverage"].as_array().unwrap().is_empty(),
        "{v}"
    );
    assert!(v["coverage_hash"].as_str().unwrap().starts_with("sha256:"));
    // A stale revision is refused, never applied over newer work.
    assert!(
        h.call(
            "canvas_add_note",
            json!({ "canvasId": cid, "revision": 1, "text": "late" })
        )
        .is_err()
    );
    assert!(
        h.call(
            "canvas_link",
            json!({ "canvasId": cid, "revision": rev(&v), "from": "e1", "to": "n1", "relation": "endorses" })
        )
        .is_err(),
        "unknown relation"
    );
    let v = h.ok(
        "canvas_remove",
        json!({ "canvasId": cid, "revision": rev(&v), "key": "e1" }),
    );
    assert_eq!(v["unsupported_notes"], json!(["n1"]));
    assert_eq!(
        h.ok("canvas_view", json!({ "canvasId": cid }))["canvas"]["revision"],
        v["canvas"]["revision"]
    );

    // Browse: denied with an empty allowlist, then fetched from the offline fixture.
    let overview = h.ok("browse_overview", json!({ "projectId": pid }));
    let url = overview["fixture_url"].as_str().unwrap().to_owned();
    assert_eq!(
        h.ok("browse_fetch", json!({ "projectId": pid, "url": url }))["session"]["state"],
        "denied"
    );
    h.ok(
        "browse_allow",
        json!({ "projectId": pid, "hostName": "fixture.medscale.test", "pathPrefix": "" }),
    );
    let fetched = h.ok("browse_fetch", json!({ "projectId": pid, "url": url }));
    assert_ne!(fetched["session"]["state"], "denied", "{fetched}");

    // Research OS + privacy.
    h.ok("research_os_rows", json!({ "projectId": pid }));
    h.ok("privacy_overview", json!({ "projectId": pid }));
    let first_source = h.ok("documents_list", json!({}))["sources"][0]["source_id"]
        .as_str()
        .unwrap()
        .to_owned();
    h.ok(
        "privacy_check_egress",
        json!({ "projectId": pid, "artifactId": first_source, "boundary": "browse" }),
    );

    // Models: least-privilege pack session admits the fixture pack.
    h.ok("models_admit_fixture_pack", json!({}));
    assert!(
        !h.ok("models_overview", json!({}))["models"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    // MedAgent: create → start → execute on the local ONNX fixture runtime.
    let run = h.ok(
        "medagent_create_run",
        json!({ "projectId": pid, "prompt": "summarize the bound sources" }),
    );
    assert_eq!(run["status"], "pending");
    let rid = run["id"].as_str().unwrap().to_owned();
    let started = h.ok(
        "medagent_start",
        json!({ "runId": rid, "revision": run["revision"] }),
    );
    assert_eq!(started["status"], "running", "{started}");
    let executed = h.ok("medagent_execute", json!({ "runId": rid }));
    assert!(executed["proposal"].is_object(), "{executed}");
    assert!(
        !h.ok("medagent_turns", json!({ "runId": rid }))
            .as_array()
            .unwrap()
            .is_empty()
    );

    // Model fleet: two lanes → fleet → dispatch → execute → compare.
    let lanes = h.ok("fleet_setup_lanes", json!({ "projectId": pid }));
    let lane_ids: Vec<String> = lanes["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(lane_ids.len(), 2);
    let fleet = h.ok(
        "fleet_create",
        json!({ "projectId": pid, "prompt": "summarize" }),
    );
    let fid = fleet["id"].as_str().unwrap().to_owned();
    h.ok(
        "fleet_dispatch",
        json!({ "fleetId": fid, "revision": fleet["revision"], "laneIds": lane_ids }),
    );
    for lane in &lane_ids {
        h.ok(
            "fleet_execute_lane",
            json!({ "fleetId": fid, "laneId": lane }),
        );
    }
    let report = h.ok("fleet_compare", json!({ "fleetId": fid }));
    assert!(report["id"].is_string(), "{report}");
    assert!(h.ok("fleet_detail", json!({ "fleetId": fid }))["report"].is_object());

    // Collaboration.
    let room = h.ok(
        "collab_create_room",
        json!({ "projectId": pid, "name": "Review room" }),
    );
    let room_id = room["id"].as_str().unwrap().to_owned();
    let thread = h.ok(
        "collab_open_thread",
        json!({ "roomId": room_id, "artifactId": first_source }),
    );
    let tid = thread["id"].as_str().unwrap().to_owned();
    h.ok(
        "collab_post_message",
        json!({ "threadId": tid, "body": "Coverage gap on medication." }),
    );
    assert_eq!(
        h.ok("collab_messages", json!({ "threadId": tid }))
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let task = h.ok(
        "collab_create_task",
        json!({ "roomId": room_id, "title": "Check conflict" }),
    );
    h.ok(
        "collab_complete_task",
        json!({ "taskId": task["id"], "revision": task["revision"] }),
    );
    h.ok("collab_room_detail", json!({ "roomId": room_id }));

    // Workflows, audio, governance, about.
    assert_eq!(
        h.ok("workflow_overview", json!({}))["steps"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    let audio = h.ok("audio_import_synthetic", json!({ "projectId": pid }));
    h.ok(
        "audio_segment",
        json!({ "projectId": pid, "sourceId": audio["source_id"] }),
    );
    assert!(
        !h.ok("audio_overview", json!({ "projectId": pid }))["sources"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let gov = h.ok("governance_overview", json!({}));
    assert!(!gov["settings_rows"].as_array().unwrap().is_empty());
    assert!(gov["fhir_support"].is_object());
    let about = h.ok("about_info", json!({}));
    assert_eq!(about["product"], "MedScale");
    // The product name drops "Preview"; the unqualified state stays explicit.
    assert_eq!(about["release_ready"], false);

    // Final read of every surface (also the visual-QA replay snapshot).
    for (cmd, args) in [
        ("workspace_status", json!({})),
        ("projects_list", json!({})),
        ("medagent_runs", json!({ "projectId": pid })),
        ("medagent_turns", json!({ "runId": rid })),
        ("fleet_overview", json!({ "projectId": pid })),
        ("collab_rooms", json!({ "projectId": pid })),
        ("data_sources", json!({ "projectId": pid })),
        ("data_snapshots", json!({ "sourceId": sid })),
        ("analytics_receipts", json!({ "projectId": pid })),
        ("knowledge_overview", json!({ "projectId": pid })),
        ("browse_overview", json!({ "projectId": pid })),
        ("research_os_rows", json!({ "projectId": pid })),
        ("privacy_overview", json!({ "projectId": pid })),
        ("models_overview", json!({})),
        ("workflow_overview", json!({})),
        ("audio_overview", json!({ "projectId": pid })),
        ("governance_overview", json!({})),
        ("documents_list", json!({})),
        ("patients_list", json!({})),
        ("insights_overview", json!({})),
        ("evidence_corpus", json!({})),
        ("about_info", json!({})),
    ] {
        h.ok(cmd, args);
    }
    h.dump();

    // Lock: the session is dropped and reads become unavailable again.
    h.ok("workspace_lock", json!({}));
    assert_eq!(
        h.call("patients_list", json!({})).unwrap_err()["kind"],
        "unavailable"
    );
}

#[test]
fn orphaned_encrypted_seed_marker_is_not_a_vault() {
    let h = Harness::new("orphan-encrypted-seed");
    let root = std::env::temp_dir().join(format!(
        "medscale-tauri-feature-orphan-encrypted-seed-{}",
        std::process::id()
    ));
    let marker = root.join("encrypted-workspace.desktop-seed.json");
    let original = b"{\"subjects\":[],\"sources\":[]}";
    std::fs::write(&marker, original).unwrap();

    let status = h.ok("workspace_status", json!({}));
    assert_eq!(status["encrypted_vault_exists"], false);
    assert_eq!(status["open"], false);

    let missing = h
        .call(
            "workspace_unlock",
            json!({ "passphrase": "fictional test only" }),
        )
        .unwrap_err();
    assert_eq!(missing["kind"], "missing", "{missing}");
    assert_eq!(std::fs::read(&marker).unwrap(), original);
    assert!(!root.join("encrypted-workspace").exists());

    // A partially written vault header without sealed Core metadata is
    // not an unlockable vault either; do not open, delete, or rewrite it.
    let vault_root = root.join("encrypted-workspace");
    std::fs::create_dir_all(&vault_root).unwrap();
    let header = vault_root.join("vault_header.json");
    std::fs::write(&header, b"{}").unwrap();
    assert_eq!(
        h.ok("workspace_status", json!({}))["encrypted_vault_exists"],
        false
    );
    let incomplete = h
        .call(
            "workspace_unlock",
            json!({ "passphrase": "fictional test only" }),
        )
        .unwrap_err();
    assert_eq!(incomplete["kind"], "corrupt", "{incomplete}");
    assert_eq!(std::fs::read(&header).unwrap(), b"{}");
    assert_eq!(std::fs::read(&marker).unwrap(), original);
}

#[test]
fn the_desktop_describes_itself_not_the_legacy_shell() {
    let h = Harness::new("doctor-values");
    let status = h.ok("workspace_status", json!({}));
    let egress = status["egress"].as_str().expect("egress");
    assert!(egress.contains("approve"), "{egress}");
    assert!(egress.contains("allowlist"), "{egress}");

    let report = crate::cmd_core::doctor(&crate::host::State::default());
    assert_eq!(report.desktop_shell, "tauri_webview");
    assert!(report.tauri_admitted);
    assert!(report.packs_runtime.online_download_authorized);
    assert!(
        !report.notes.iter().any(|note| note.contains("Slint")),
        "{:?}",
        report.notes
    );
    // Still honest about what is not cleared.
    assert!(!report.real_phi_authorized);
    assert!(!report.release_qualification.release_ready);
}

#[test]
fn recovery_commands_list_refuse_bad_ids_and_need_an_encrypted_vault() {
    let h = Harness::new("recovery-commands");
    h.ok("workspace_open_synthetic", json!({}));
    assert_eq!(
        h.call("vault_recovery_items", json!({})).unwrap_err()["kind"],
        "invalid",
        "a sample workspace has no recovery state"
    );
    h.ok("workspace_lock", json!({}));
    h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    assert_eq!(h.ok("vault_recovery_items", json!({})), json!([]));
    assert!(
        h.call(
            "vault_recovery_delete",
            json!({ "kind": "pre_recovery_copy", "id": "../meta.sealed" })
        )
        .is_err()
    );
    assert!(
        h.call(
            "vault_recovery_delete",
            json!({ "kind": "anything", "id": "1" })
        )
        .is_err()
    );
    assert!(
        h.call("vault_recovery_restore", json!({ "id": "a".repeat(64) }))
            .is_err(),
        "no such copy"
    );
    assert_eq!(
        h.ok("workspace_status", json!({}))["open"],
        true,
        "a refused restore leaves the vault open"
    );
    h.ok("workspace_lock", json!({}));
}

/// B3: the passphrase can be changed and recovery codes replaced, each only
/// with the current passphrase. Afterwards the old passphrase and old codes
/// fail and the new ones open the vault.
#[test]
fn passphrase_change_and_code_replacement() {
    let h = Harness::new("enc-rekey");
    let created = h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    let old_code = created["recovery_codes"][0].as_str().unwrap().to_owned();
    assert!(
        h.call(
            "vault_change_passphrase",
            json!({ "current": "wrong passphrase", "newPassphrase": "a new passphrase" })
        )
        .is_err()
    );
    assert!(
        h.call(
            "vault_change_passphrase",
            json!({ "current": "correct horse battery", "newPassphrase": "short" })
        )
        .is_err(),
        "the new passphrase follows the creation rule"
    );
    h.ok(
        "vault_change_passphrase",
        json!({ "current": "correct horse battery", "newPassphrase": "a new passphrase" }),
    );
    assert!(
        h.call(
            "vault_replace_recovery_codes",
            json!({ "current": "correct horse battery" })
        )
        .is_err()
    );
    let replaced = h.ok(
        "vault_replace_recovery_codes",
        json!({ "current": "a new passphrase" }),
    );
    let new_code = replaced["recovery_codes"][0].as_str().unwrap().to_owned();
    assert_ne!(new_code, old_code);
    h.ok("workspace_lock", json!({}));

    assert!(
        h.call(
            "workspace_unlock",
            json!({ "passphrase": "correct horse battery" })
        )
        .is_err()
    );
    assert!(
        h.call(
            "workspace_unlock_with_recovery_code",
            json!({ "code": old_code })
        )
        .is_err()
    );
    h.ok(
        "workspace_unlock_with_recovery_code",
        json!({ "code": new_code }),
    );
    h.ok("workspace_lock", json!({}));
    h.ok(
        "workspace_unlock",
        json!({ "passphrase": "a new passphrase" }),
    );
    h.ok("workspace_lock", json!({}));
}

/// B2: a Bundle is stored once and each entry becomes its own record, so
/// its observations appear one by one, decimals exactly as written. It is
/// listed as one source, also after the vault is locked and unlocked.
#[test]
fn a_fhir_bundle_is_split_into_its_entries() {
    let h = Harness::new("enc-bundle");
    h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    let outside =
        std::env::temp_dir().join(format!("medscale-tauri-bundle-src-{}", std::process::id()));
    std::fs::create_dir_all(&outside).unwrap();
    let file = outside.join("bundle.json");
    std::fs::write(
        &file,
        br#"{"resourceType":"Bundle","type":"collection","entry":[
{"resource":{"resourceType":"Patient","id":"b-pat","name":[{"text":"Bundle Synthetic"}]}},
{"resource":{"resourceType":"Observation","id":"b-obs-1","status":"final","code":{"text":"Synthetic potassium"},"valueQuantity":{"value":5.40,"unit":"mmol/L","code":"mmol/L"},"effectiveDateTime":"2026-01-02"}},
{"resource":{"resourceType":"Observation","id":"b-obs-2","status":"final","code":{"text":"Synthetic sodium"},"valueQuantity":{"value":139,"unit":"mmol/L","code":"mmol/L"},"effectiveDateTime":"2026-01-03"}},
{"resource":{"resourceType":"Condition","id":"b-cond","code":{"text":"Synthetic condition"}}}]}"#,
    )
    .unwrap();
    let imported = h.ok(
        "documents_import_fhir",
        json!({ "path": file.display().to_string(), "subjectRef": "bundle-subject" }),
    );
    assert_eq!(imported["resource_type"], "Bundle", "{imported}");
    let detail = h.ok("patient_detail", json!({ "subjectRef": "bundle-subject" }));
    let timeline = detail["timeline"].as_array().unwrap().len();
    assert!(timeline >= 2, "each entry is its own record: {detail}");
    assert!(
        detail.to_string().contains("5.40"),
        "the decimal is kept exactly: {detail}"
    );
    let sources = |h: &Harness| {
        h.ok("documents_list", json!({}))["sources"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["source_id"] == imported["source_id"])
            .count()
    };
    assert_eq!(sources(&h), 1, "one source for the whole Bundle");
    h.ok("workspace_lock", json!({}));
    h.ok(
        "workspace_unlock",
        json!({ "passphrase": "correct horse battery" }),
    );
    assert_eq!(sources(&h), 1, "still one source after unlock");

    for (name, body) in [
        ("empty.json", &br#"{"resourceType":"Bundle","type":"collection","entry":[]}"#[..]),
        ("untyped.json", &br#"{"resourceType":"Bundle","entry":[{"resource":{"id":"x"}}]}"#[..]),
        ("nested.json", &br#"{"resourceType":"Bundle","entry":[{"resource":{"resourceType":"Bundle","entry":[]}}]}"#[..]),
    ] {
        let path = outside.join(name);
        std::fs::write(&path, body).unwrap();
        assert_eq!(
            h.call(
                "documents_import_fhir",
                json!({ "path": path.display().to_string(), "subjectRef": "bundle-subject" }),
            )
            .unwrap_err()["kind"],
            "invalid",
            "{name} is refused"
        );
    }
    h.ok("workspace_lock", json!({}));
    let _ = std::fs::remove_dir_all(&outside);
}

/// B2: a Bundle over the 8 MiB gate is imported entry by entry, each entry
/// stored as its own source, and an NDJSON export one line per resource.
#[test]
fn a_large_bundle_and_ndjson_are_imported_entry_by_entry() {
    let h = Harness::new("enc-large");
    h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    let outside =
        std::env::temp_dir().join(format!("medscale-tauri-large-src-{}", std::process::id()));
    std::fs::create_dir_all(&outside).unwrap();
    // Three Observations of about 3 MiB each: over the gate as a whole.
    let pad = "a".repeat(3 * 1024 * 1024);
    let entries: Vec<String> = (0..3)
        .map(|i| {
            format!(
                r#"{{"resource":{{"resourceType":"Observation","id":"big-{i}","status":"final","code":{{"text":"Large synthetic {i}"}},"valueQuantity":{{"value":1.{i}0,"unit":"mmol/L"}},"note":[{{"text":"{pad}"}}]}}}}"#
            )
        })
        .collect();
    let big = format!(
        r#"{{"resourceType":"Bundle","type":"collection","entry":[{}]}}"#,
        entries.join(",")
    );
    assert!(big.len() as u64 > crate::host::FHIR_IMPORT_MAX_BYTES);
    let file = outside.join("large.json");
    std::fs::write(&file, &big).unwrap();
    let before = h.ok("documents_list", json!({}))["sources"]
        .as_array()
        .unwrap()
        .len();
    let imported = h.ok(
        "documents_import_fhir",
        json!({ "path": file.display().to_string(), "subjectRef": "large-subject" }),
    );
    assert_eq!(imported["resource_type"], "Bundle", "{imported}");
    let after = h.ok("documents_list", json!({}))["sources"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(after - before, 3, "one source per entry");

    let nd = outside.join("export.ndjson");
    std::fs::write(
        &nd,
        "{\"resourceType\":\"Observation\",\"id\":\"n1\",\"valueQuantity\":{\"value\":2.50}}\r\n\n{\"resourceType\":\"Condition\",\"id\":\"n2\"}\n",
    )
    .unwrap();
    let imported = h.ok(
        "documents_import_fhir",
        json!({ "path": nd.display().to_string(), "subjectRef": "large-subject" }),
    );
    assert_eq!(imported["resource_type"], "NDJSON", "{imported}");
    assert_eq!(
        h.ok("documents_list", json!({}))["sources"]
            .as_array()
            .unwrap()
            .len()
            - after,
        2,
        "one source per line"
    );

    // Not JSON, or over the gate and not even JSON: refused, nothing written.
    let not_json = outside.join("not-json.json");
    std::fs::write(&not_json, b"not json").unwrap();
    assert_eq!(
        h.call(
            "documents_import_fhir",
            json!({ "path": not_json.display().to_string(), "subjectRef": "large-subject" }),
        )
        .unwrap_err()["kind"],
        "corrupt"
    );
    let spaces = outside.join("spaces.json");
    std::fs::write(
        &spaces,
        vec![b' '; crate::host::FHIR_IMPORT_MAX_BYTES as usize + 1],
    )
    .unwrap();
    assert_eq!(
        h.call(
            "documents_import_fhir",
            json!({ "path": spaces.display().to_string(), "subjectRef": "large-subject" }),
        )
        .unwrap_err()["kind"],
        "invalid"
    );
    // Over the gate and not a Bundle, or one resource over the gate: refused.
    let bad = outside.join("big-patient.json");
    std::fs::write(
        &bad,
        format!(
            r#"{{"resourceType":"Patient","id":"x","text":{{"div":"{}"}}}}"#,
            "b".repeat(9 * 1024 * 1024)
        ),
    )
    .unwrap();
    assert_eq!(
        h.call(
            "documents_import_fhir",
            json!({ "path": bad.display().to_string(), "subjectRef": "large-subject" }),
        )
        .unwrap_err()["kind"],
        "invalid"
    );
    h.ok("workspace_lock", json!({}));
    let _ = std::fs::remove_dir_all(&outside);
}

/// B1: FHIR import into an encrypted vault. The resource and the patient list
/// stay sealed: after lock and unlock the patient is listed again from Core,
/// and no file outside the sealed vault holds the subject or the resource.
#[test]
fn fhir_import_into_an_encrypted_vault_stays_sealed() {
    let h = Harness::new("enc-import");
    let data_dir = h
        ._app
        .state::<crate::host::Host>()
        .state
        .lock()
        .unwrap()
        .data_dir
        .clone()
        .unwrap();
    h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    let outside = std::env::temp_dir().join(format!(
        "medscale-tauri-enc-import-src-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&outside).unwrap();
    let file = outside.join("condition.json");
    std::fs::write(
        &file,
        br#"{"resourceType":"Condition","id":"cond-sealed","code":{"text":"Marker sealed condition zq7"},"subject":{"reference":"Patient/enc-marker-subject-zq7"}}"#,
    )
    .unwrap();
    let imported = h.ok(
        "documents_import_fhir",
        json!({ "path": file.display().to_string(), "subjectRef": "enc-marker-subject-zq7" }),
    );
    assert_eq!(imported["resource_type"], "Condition", "{imported}");
    let listed = |h: &Harness| {
        h.ok("patients_list", json!({}))["subjects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s.to_string().contains("enc-marker-subject-zq7"))
    };
    assert!(listed(&h), "listed after import");
    h.ok("workspace_lock", json!({}));
    h.ok(
        "workspace_unlock",
        json!({ "passphrase": "correct horse battery" }),
    );
    assert!(listed(&h), "listed again after unlock, from Core");
    assert!(
        h.ok("documents_list", json!({}))["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["source_id"] == imported["source_id"]),
        "the source is listed after unlock"
    );
    h.ok("workspace_lock", json!({}));

    // Nothing in the data folder holds the subject or the resource in plaintext.
    let mut stack = vec![data_dir.clone()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap_or_default();
                for marker in [
                    &b"enc-marker-subject-zq7"[..],
                    &b"Marker sealed condition zq7"[..],
                ] {
                    assert!(
                        !bytes.windows(marker.len()).any(|w| w == marker),
                        "{} holds plaintext {}",
                        path.display(),
                        String::from_utf8_lossy(marker)
                    );
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&outside);
}

/// Settings "Lock and back up" and the lock screen's "Restore from a backup":
/// the backup locks an open vault first, restore is refused while a vault is
/// open, and the replaced vault is kept beside the restored one.
#[test]
fn encrypted_vault_backup_and_restore_through_ipc() {
    let h = Harness::new("enc-backup");
    let data_dir = h
        ._app
        .state::<crate::host::Host>()
        .state
        .lock()
        .unwrap()
        .data_dir
        .clone()
        .unwrap();
    let backups = data_dir.join("backups-chosen");
    std::fs::create_dir_all(&backups).unwrap();
    let folder = backups.display().to_string();

    assert_eq!(
        h.call("vault_backup", json!({ "folder": folder }))
            .unwrap_err()["kind"],
        "missing",
        "nothing to back up before a vault exists"
    );
    h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    assert_eq!(
        h.call("vault_backup", json!({ "folder": "relative/folder" }))
            .unwrap_err()["kind"],
        "invalid"
    );
    let made = h.ok("vault_backup", json!({ "folder": folder }));
    assert_eq!(
        h.ok("workspace_status", json!({}))["open"],
        false,
        "backing up locks the vault first"
    );
    let path = made["path"].as_str().unwrap().to_owned();
    assert!(path.contains("MedScale-backup-"), "{path}");
    assert!(made["files"].as_u64().unwrap() >= 2);
    assert!(
        std::path::Path::new(&path)
            .join("vault_header.json")
            .is_file()
    );

    h.ok(
        "workspace_unlock",
        json!({ "passphrase": "correct horse battery" }),
    );
    assert_eq!(
        h.call("vault_restore", json!({ "folder": path }))
            .unwrap_err()["kind"],
        "invalid",
        "restore only from the lock screen"
    );
    h.ok("workspace_lock", json!({}));
    assert_eq!(
        h.call("vault_restore", json!({ "folder": folder }))
            .unwrap_err()["kind"],
        "invalid",
        "the parent folder is not a backup"
    );

    let restored = h.ok("vault_restore", json!({ "folder": path }));
    let kept = restored["previous_kept_at"].as_str().unwrap().to_owned();
    assert!(kept.contains(".before-restore-"), "{kept}");
    assert!(std::path::Path::new(&kept).join("meta.sealed").is_file());
    h.ok(
        "workspace_unlock",
        json!({ "passphrase": "correct horse battery" }),
    );
    h.ok("workspace_lock", json!({}));
}

#[test]
fn encrypted_vault_create_lock_unlock_and_wrong_passphrase() {
    let h = Harness::new("enc");
    assert_eq!(
        h.call(
            "workspace_unlock",
            json!({ "passphrase": "correct horse battery" })
        )
        .unwrap_err()["kind"],
        "missing"
    );
    assert_eq!(
        h.call(
            "workspace_create_encrypted",
            json!({ "passphrase": "short" })
        )
        .unwrap_err()["kind"],
        "invalid"
    );
    let created = h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    assert_eq!(created["workspace"]["kind"], "encrypted");
    // Core admits FHIR ingest into synthetic vaults only; an encrypted vault starts empty.
    assert_eq!(
        h.ok("patients_list", json!({}))["subjects"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    let project = h.ok(
        "project_create",
        json!({ "name": "Encrypted study", "description": null }),
    );
    let vault_root = std::env::temp_dir()
        .join(format!("medscale-tauri-feature-enc-{}", std::process::id()))
        .join("encrypted-workspace");
    assert!(
        vault_root.join("meta.work.sqlite3").exists(),
        "work DB exists while unlocked"
    );
    h.ok("workspace_lock", json!({}));
    assert!(
        !vault_root.join("meta.work.sqlite3").exists(),
        "lock must seal and remove the working DB"
    );
    assert_eq!(
        h.call(
            "workspace_unlock",
            json!({ "passphrase": "wrong passphrase!" })
        )
        .unwrap_err()["kind"],
        "denied"
    );
    // A recovery code issued at creation opens the vault; a wrong one does not.
    assert_eq!(
        h.call(
            "workspace_unlock_with_recovery_code",
            json!({ "code": "not-a-real-code" })
        )
        .unwrap_err()["kind"],
        "denied"
    );
    let code = created["recovery_codes"][0]
        .as_str()
        .expect("code")
        .to_owned();
    h.ok(
        "workspace_unlock_with_recovery_code",
        json!({ "code": code }),
    );
    assert_eq!(
        h.ok("projects_list", json!({})).as_array().unwrap().len(),
        1,
        "the recovery code reached the same vault"
    );
    h.ok("workspace_lock", json!({}));
    h.ok(
        "workspace_unlock",
        json!({ "passphrase": "correct horse battery" }),
    );
    // Lock seals the vault through Core: writes survive and no unsealed working DB remains.
    let listed = h.ok("projects_list", json!({}));
    assert_eq!(
        listed.as_array().unwrap().len(),
        1,
        "projects after unlock: {listed}"
    );
    assert_eq!(listed[0]["id"], project["id"]);
    assert_eq!(
        h.call(
            "workspace_create_encrypted",
            json!({ "passphrase": "another passphrase" })
        )
        .unwrap_err()["kind"],
        "conflict"
    );
}

#[test]
fn encrypted_vault_refuses_plaintext_sample_csv() {
    let h = Harness::new("enc-no-csv");
    h.ok(
        "workspace_create_encrypted",
        json!({ "passphrase": "correct horse battery" }),
    );
    let project = h.ok(
        "project_create",
        json!({ "name": "Encrypted CSV guard", "description": null }),
    );
    let pid = project["id"].as_str().unwrap().to_owned();
    let err = h
        .call("data_add_sample_source", json!({ "projectId": pid }))
        .expect_err("encrypted vault must refuse writing plaintext sample CSV");
    assert_eq!(err["kind"], "denied");
    let vault_root = std::env::temp_dir()
        .join(format!(
            "medscale-tauri-feature-enc-no-csv-{}",
            std::process::id()
        ))
        .join("encrypted-workspace");
    assert!(
        !vault_root.join("synthetic-fixture-table.csv").exists(),
        "plaintext sample CSV must never be created inside encrypted vault root"
    );
}

#[test]
fn medagent_workbench_agent_context_evidence_and_resume() {
    let pid;
    let rid;
    let agent_id;
    {
        let h = Harness::new("medagent");
        h.ok("workspace_open_synthetic", json!({}));
        let project = h.ok(
            "project_create",
            json!({ "name": "Agent study", "description": null }),
        );
        pid = project["id"].as_str().unwrap().to_owned();

        // Model selection: the bundled fixture Pack is admitted and runnable.
        let models = h.ok("medagent_models", json!({}));
        let fixture = models
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["fixture"] == true)
            .unwrap_or_else(|| panic!("{models}"))
            .clone();
        assert_eq!(fixture["runnable"], true);
        let pack_id = fixture["id"].as_str().unwrap().to_owned();

        // A relative or missing folder is refused before Core sees it.
        assert_eq!(
            h.call("medagent_admit_pack", json!({ "path": "relative/pack" }))
                .unwrap_err()["kind"],
            "invalid"
        );

        // Agent creation: name, Pack and granted tools; unknown tools refused.
        assert_eq!(
            h.call(
                "medagent_create_agent",
                json!({ "projectId": pid, "name": "x", "packId": pack_id, "tools": ["shell"] }),
            )
            .unwrap_err()["kind"],
            "invalid"
        );
        let agent = h.ok(
            "medagent_create_agent",
            json!({
                "projectId": pid,
                "name": "Synthetic summarizer",
                "packId": pack_id,
                "tools": ["read_context_artifact", "search_context_artifacts"],
            }),
        );
        assert_eq!(agent["label"], "Synthetic summarizer");
        assert_eq!(agent["pack_id"], pack_id.as_str());
        assert_eq!(agent["tools"].as_array().unwrap().len(), 2, "{agent}");
        agent_id = agent["id"].as_str().unwrap().to_owned();

        // Context creation: exactly the chosen ingested source.
        let sources = h.ok("medagent_sources", json!({}));
        let first = sources[0]["id"].as_str().unwrap().to_owned();
        assert_eq!(
            h.call(
                "medagent_create_run",
                json!({ "projectId": pid, "prompt": "p", "agentId": agent_id, "sourceIds": ["not-a-source"] }),
            )
            .unwrap_err()["kind"],
            "invalid"
        );
        let run = h.ok(
            "medagent_create_run",
            json!({
                "projectId": pid,
                "prompt": "summarize the observation",
                "agentId": agent_id,
                "sourceIds": [first],
            }),
        );
        rid = run["id"].as_str().unwrap().to_owned();
        let detail = h.ok("medagent_run_detail", json!({ "runId": rid }));
        assert_eq!(detail["agent"]["id"], agent_id.as_str());
        let evidence = detail["evidence"].as_array().unwrap();
        assert_eq!(evidence.len(), 1, "{detail}");
        assert_eq!(evidence[0]["id"], first.as_str());
        assert!(evidence[0]["fixture"].is_string(), "{detail}");

        h.ok(
            "medagent_start",
            json!({ "runId": rid, "revision": run["revision"] }),
        );
        let executed = h.ok("medagent_execute", json!({ "runId": rid }));
        assert!(executed["proposal"].is_object(), "{executed}");
        let running = h.ok("medagent_run_detail", json!({ "runId": rid }));
        let done = h.ok(
            "medagent_complete",
            json!({ "runId": rid, "revision": running["run"]["revision"] }),
        );
        assert_eq!(done["status"], "completed", "{done}");
        assert!(done["receipt"].is_object(), "{done}");
        // Closing the window releases the vault lease (a new process starts
        // with none); the mock app outlives this scope, so lock explicitly.
        h.ok("workspace_lock", json!({}));
    }

    // Restart: a new app process on the same data directory resumes the
    // session from the vault — agent, run, turns and evidence.
    let h = Harness::restart("medagent");
    h.ok("workspace_open_synthetic", json!({}));
    let runs = h.ok("medagent_runs", json!({ "projectId": pid }));
    let resumed = runs["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == rid.as_str())
        .unwrap_or_else(|| panic!("{runs}"))
        .clone();
    assert_eq!(resumed["status"], "completed", "{resumed}");
    assert!(
        runs["agents"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["id"] == agent_id.as_str())
    );
    assert!(
        h.ok("medagent_turns", json!({ "runId": rid }))
            .as_array()
            .unwrap()
            .len()
            >= 2
    );
    let detail = h.ok("medagent_run_detail", json!({ "runId": rid }));
    assert_eq!(detail["evidence"].as_array().unwrap().len(), 1);

    // Revocation keeps history and stops new execution on that agent.
    let revoked = h.ok(
        "medagent_revoke_agent",
        json!({ "agentId": agent_id, "revision": detail["agent"]["revision"] }),
    );
    assert_eq!(revoked["status"], "revoked", "{revoked}");
    // With every agent revoked, a run without an agent gets a new active one.
    let fresh = h.ok(
        "medagent_create_run",
        json!({ "projectId": pid, "prompt": "follow-up question" }),
    );
    let fresh_detail = h.ok("medagent_run_detail", json!({ "runId": fresh["id"] }));
    assert_eq!(fresh_detail["agent"]["status"], "active", "{fresh_detail}");
    assert_ne!(fresh_detail["agent"]["id"], agent_id.as_str());
    assert!(
        !h.ok("medagent_turns", json!({ "runId": rid }))
            .as_array()
            .unwrap()
            .is_empty()
    );
    // Model catalog: the pinned catalog snapshot lists through Core with 5-tier qualification.
    let page = h.ok("models_catalog", json!({}));
    assert_eq!(page["total_rows"], 2266, "{}", page["total_rows"]);
    assert_eq!(page["rows"].as_array().unwrap().len(), 50);
    assert_eq!(page["qualification_counts"]["cataloged"], 2266);
    assert!(
        page["rows"][0]["qualification"]["highest_tier"]
            .as_str()
            .is_some(),
        "catalog row must expose qualification tier: {}",
        page["rows"][0]
    );
    assert!(
        page["rows"][0]["runtime_explanation"]
            .as_str()
            .is_some_and(|s| !s.is_empty()),
        "catalog row must expose runtime explanation"
    );
    let pii = h.ok("models_catalog", json!({ "text": "PII", "offset": 0 }));
    assert!(pii["total_matching"].as_u64().unwrap() > 0);
    assert!(pii["total_matching"].as_u64().unwrap() < 2266);

    // Evaluate: the fixture Pack on synthetic text, default and word decoding.
    let models = h.ok("medagent_models", json!({}));
    let fixture_id = models
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["fixture"] == true)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let eval = h.ok(
        "models_evaluate",
        json!({ "packId": fixture_id, "input": "alice visited clinic today" }),
    );
    assert_eq!(eval["evidence_only"], true, "{eval}");
    let worded = h.ok(
        "models_evaluate",
        json!({ "packId": fixture_id, "input": "alice visited clinic today", "decoding": "word_first" }),
    );
    assert_eq!(
        worded["proposal_payload"]["aggregation"], "word_first",
        "{worded}"
    );
    let recommended = h.ok(
        "models_evaluate",
        json!({ "packId": fixture_id, "input": "alice visited clinic today", "decoding": "recommended" }),
    );
    assert_eq!(
        recommended["proposal_payload"]["aggregation"], "word_first",
        "{recommended}"
    );
    assert_eq!(
        h.call(
            "models_evaluate",
            json!({ "packId": fixture_id, "input": "x", "decoding": "best" }),
        )
        .unwrap_err()["kind"],
        "invalid"
    );

    // MedScale v4: hardware-tier recommend, Model Card, preflight, and batch eval.
    let rec = h.ok(
        "models_recommend",
        json!({ "deviceTier": "phone", "task": "token-classification", "limit": 10 }),
    );
    assert_eq!(rec["device_tier"], "phone");
    let rec_repo = rec["items"][0]["repo_id"].as_str().unwrap().to_owned();
    let card = h.ok("models_card", json!({ "repoId": rec_repo }));
    assert!(card["markdown"].as_str().unwrap().contains(&rec_repo));
    let pre = h.ok(
        "models_preflight",
        json!({ "repoId": rec_repo, "deviceTier": "phone" }),
    );
    assert_eq!(pre["repo_id"], rec_repo);
    let alias_card = h.ok(
        "models_card",
        json!({ "repoId": "medscale/anatomy-medium-209m" }),
    );
    assert_eq!(
        alias_card["medscale_catalog_id"],
        "medscale/anatomy-medium-209m"
    );
    assert_eq!(alias_card["display_name"], "MedScale Anatomy Medium — 209M");
    let alias_pre = h.ok(
        "models_preflight",
        json!({ "repoId": "medscale/anatomy-medium-209m", "deviceTier": "laptop" }),
    );
    assert_eq!(
        alias_pre["medscale_catalog_id"],
        "medscale/anatomy-medium-209m"
    );
    let batch = h.ok(
        "models_evaluate_batch",
        json!({
            "packId": fixture_id,
            "inputs": ["alice visited clinic today", "bob called clinic"]
        }),
    );
    assert_eq!(batch["evidence_only"], true);
    assert_eq!(batch["items"].as_array().unwrap().len(), 2);

    // Model Fleet: a lane on a chosen agent (and Pack) and sources executes
    // on that agent's Pack.
    let lane_agent = h.ok(
        "medagent_create_agent",
        json!({ "projectId": pid, "name": "Fleet reviewer", "packId": fixture_id, "tools": ["read_context_artifact"] }),
    );
    let fleet_sources = h.ok("medagent_sources", json!({}));
    let lane = h.ok(
        "fleet_create_lane",
        json!({ "projectId": pid, "role": "primary reviewer", "agentId": lane_agent["id"], "sourceIds": [fleet_sources[0]["id"]] }),
    );
    assert_eq!(lane["role_label"], "primary reviewer", "{lane}");
    let second = h.ok(
        "fleet_create_lane",
        json!({ "projectId": pid, "role": "second reviewer", "agentId": lane_agent["id"], "sourceIds": [fleet_sources[1]["id"]] }),
    );
    let fleet = h.ok(
        "fleet_create",
        json!({ "projectId": pid, "prompt": "review the bound source" }),
    );
    let dispatched = h.ok(
        "fleet_dispatch",
        json!({ "fleetId": fleet["id"], "revision": fleet["revision"], "laneIds": [lane["id"], second["id"]] }),
    );
    assert_eq!(dispatched["status"], "running", "{dispatched}");
    let executed = h.ok(
        "fleet_execute_lane",
        json!({ "fleetId": fleet["id"], "laneId": lane["id"] }),
    );
    assert!(executed["status"].is_string(), "{executed}");

    // B1: the sample workspace holds only its bundled synthetic records. A
    // FHIR file is refused, with or without the old confirmation, and
    // nothing is written; imports go into an encrypted vault.
    let dir = std::env::temp_dir().join(format!("medscale-tauri-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let obs = dir.join("observation-import.json");
    std::fs::write(
        &obs,
        br#"{"resourceType":"Observation","id":"obs-import","status":"final","code":{"text":"Heart rate"},"valueQuantity":{"value":72,"unit":"beats/minute"}}"#,
    )
    .unwrap();
    let sources = |h: &Harness| {
        h.ok("documents_list", json!({}))["sources"]
            .as_array()
            .unwrap()
            .len()
    };
    let before = sources(&h);
    for extra in [json!({}), json!({ "sampleConfirmed": true })] {
        let mut args =
            json!({ "path": obs.display().to_string(), "subjectRef": "synthetic-subject-import" });
        args.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let refused = h.call("documents_import_fhir", args).unwrap_err();
        assert_eq!(refused["kind"], "denied", "{refused}");
        assert!(
            refused["message"]
                .as_str()
                .unwrap()
                .contains("encrypted vault"),
            "{refused}"
        );
    }
    assert_eq!(
        sources(&h),
        before,
        "nothing was written to the sample workspace"
    );
    assert_eq!(
        h.call(
            "documents_import_fhir",
            json!({ "path": "relative.json", "subjectRef": "synthetic-subject-import" }),
        )
        .unwrap_err()["kind"],
        "invalid"
    );

    // AudioFlow (Spec 106): admit an Audio Pack, import a WAV, transcribe on
    // the local ASR route, correct a segment.
    let asr_dir = std::env::temp_dir().join(format!("medscale-tauri-asr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&asr_dir);
    medscale_pack::asr_fixtures::synthetic_audio_pack(&asr_dir);
    let status = h.ok("audio_asr_status", json!({}));
    assert!(
        status["routes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["route"] == "local_asr_pack" && r["available"] == false),
        "{status}"
    );
    h.ok(
        "audio_admit_asr_pack",
        json!({ "path": asr_dir.display().to_string() }),
    );
    let status = h.ok("audio_asr_status", json!({}));
    assert!(
        status["routes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["route"] == "local_asr_pack" && r["available"] == true),
        "{status}"
    );
    let wav_path = dir.join("dictation.wav");
    std::fs::write(
        &wav_path,
        medscale_core::CliSession::synthetic_wav(
            medscale_contracts::audio::PcmFormat::mono_16k(),
            &[(300, false), (900, true), (300, false)],
        ),
    )
    .unwrap();
    // Desktop and Core share the same 32 MiB WAV limit. Reject one byte
    // beyond the contract before attempting to parse or persist a source.
    let oversized_wav = dir.join("oversized-recording.wav");
    std::fs::File::create(&oversized_wav)
        .unwrap()
        .set_len(medscale_contracts::audio::MAX_AUDIO_BYTES as u64 + 1)
        .unwrap();
    let err = h
        .call(
            "audio_import_wav",
            json!({ "projectId": pid, "path": oversized_wav.display().to_string(), "sampleConfirmed": true }),
        )
        .unwrap_err();
    assert_eq!(err["kind"], "invalid", "{err}");
    assert!(
        err["message"]
            .as_str()
            .unwrap_or_default()
            .contains("33554432"),
        "oversized recording must be refused at Core's exact bound: {err}"
    );
    std::fs::remove_file(&oversized_wav).unwrap();

    // The sample workspace is plaintext: no recording without the confirmation.
    let refused = h
        .call(
            "audio_import_wav",
            json!({ "projectId": pid, "path": wav_path.display().to_string() }),
        )
        .unwrap_err();
    assert_eq!(refused["kind"], "denied", "{refused}");
    let imported = h.ok(
        "audio_import_wav",
        json!({ "projectId": pid, "path": wav_path.display().to_string(), "sampleConfirmed": true }),
    );
    let preview = h.ok(
        "audio_source_retention_preview",
        json!({ "projectId": pid, "sourceId": imported["source_id"] }),
    );
    assert_eq!(preview["source_id"], imported["source_id"]);
    assert_eq!(preview["source_kind"], "imported_file");
    assert!(preview["recording_bytes"].as_u64().unwrap() > 44);
    assert_eq!(preview["revision_count"], 0);
    assert_eq!(preview["receipt_count"], 0);
    assert_eq!(preview["delete_available"], true);
    assert_eq!(preview["imported_file"], true);
    assert_eq!(preview["unreferenced_imported_file"], true);
    assert_eq!(preview["has_huddle_media_link"], false);
    assert_eq!(preview["has_capture_reference"], false);
    assert_eq!(preview["active_vault_only"], true);
    assert_eq!(preview["older_backups_may_retain_recording"], true);
    assert_eq!(
        preview["linked_evidence_requires_separate_retention_policy"],
        true
    );
    assert!(
        preview["expected_digest"]
            .as_str()
            .is_some_and(|d| d.len() == 64)
    );
    assert_eq!(
        h.call(
            "audio_source_retention_preview",
            json!({ "projectId": "wrong-project", "sourceId": imported["source_id"] }),
        )
        .unwrap_err()["kind"],
        "invalid",
        "source metadata cannot be read using an unrelated selected project"
    );
    // Qualify a separate, unreferenced real WAV with the actual native
    // command. The first source remains intact for genuine Whisper ASR QA.
    let disposable = h.ok(
        "audio_import_wav",
        json!({ "projectId": pid, "path": wav_path.display().to_string(), "sampleConfirmed": true }),
    );
    let candidate = h.ok(
        "audio_source_retention_preview",
        json!({ "projectId": pid, "sourceId": disposable["source_id"] }),
    );
    assert_eq!(candidate["delete_available"], true);
    let cmd_args = json!({
        "projectId": pid, "sourceId": disposable["source_id"],
        "expectedDigest": candidate["expected_digest"],
        "confirmation": "not confirmed"
    });
    let refusal = h
        .call("audio_source_remove_confirmed", cmd_args.clone())
        .unwrap_err();
    assert_eq!(
        refusal["kind"], "invalid",
        "native removal refusal must be typed and diagnostic: {refusal}"
    );
    // No mutation occurred after a refused confirmation.
    assert_eq!(
        h.ok(
            "audio_source_retention_preview",
            json!({ "projectId": pid, "sourceId": disposable["source_id"] })
        )["expected_digest"],
        candidate["expected_digest"]
    );
    let confirmed = h.ok(
        "audio_source_remove_confirmed",
        json!({
            "projectId": pid, "sourceId": disposable["source_id"],
            "expectedDigest": candidate["expected_digest"],
            "confirmation": format!("REMOVE {} FROM ACTIVE VAULT",
                disposable["source_id"].as_str().unwrap()),
        }),
    );
    assert!(confirmed["receipt_id"].is_string());
    assert_eq!(confirmed["removed_bytes"], candidate["recording_bytes"]);
    assert_eq!(confirmed["older_backups_may_retain_recording"], true);
    assert!(
        h.call(
            "audio_source_retention_preview",
            json!({ "projectId": pid, "sourceId": disposable["source_id"] }),
        )
        .is_err()
    );
    let transcribed = h.ok(
        "audio_transcribe",
        json!({ "projectId": pid, "sourceId": imported["source_id"], "route": "local_asr_pack", "language": "en" }),
    );
    assert_eq!(transcribed["decision"]["outcome"], "allow", "{transcribed}");
    assert_eq!(transcribed["engine"]["is_fixture"], false, "{transcribed}");
    // The locally installed English-only Audio Pack must refuse Arabic.
    // This ensures language is forwarded all the way through Core's engine
    // instead of silently falling back to English.
    assert!(
        h.call(
            "audio_transcribe",
            json!({ "projectId": pid, "sourceId": imported["source_id"],
                     "route": "local_asr_pack", "language": "ar" })
        )
        .is_err(),
        "English-only Whisper Audio Pack must reject unsupported Arabic"
    );
    let revision = transcribed["transcript"]["revision_id"].clone();
    let corrected = h.ok(
        "audio_correct",
        json!({ "revisionId": revision, "seq": 1, "text": "patient has fever", "reason": "reviewed against the recording" }),
    );
    assert_eq!(corrected["revision_no"], 2, "{corrected}");
    assert_eq!(corrected["segments"][0]["text"], "patient has fever");
    // Reopening returns the newest revision with the engine that produced it,
    // so a transcript survives leaving the page; a read changes nothing.
    let reopened = h.ok(
        "audio_transcript_latest",
        json!({ "projectId": pid, "sourceId": imported["source_id"] }),
    );
    assert_eq!(reopened["transcript"]["revision_no"], 2, "{reopened}");
    assert_eq!(reopened["transcript"], corrected, "{reopened}");
    assert_eq!(reopened["engine"], transcribed["engine"], "{reopened}");
    assert_eq!(reopened["decision"]["outcome"], "allow", "{reopened}");
    assert!(
        h.call(
            "audio_transcript_latest",
            json!({ "projectId": "project-that-does-not-own-it", "sourceId": imported["source_id"] })
        )
        .is_err(),
        "a source is only readable through its own project"
    );
    let persisted = h.ok(
        "audio_source_retention_preview",
        json!({ "projectId": pid, "sourceId": imported["source_id"] }),
    );
    assert_eq!(persisted["revision_count"], 2, "{persisted}");
    assert_eq!(persisted["receipt_count"], 1, "{persisted}");
    assert_eq!(persisted["delete_available"], false);
    assert_eq!(persisted["has_transcript_revisions"], true);
    assert_eq!(persisted["has_audit_receipts"], true);
    assert_eq!(persisted["unreferenced_imported_file"], false);
    assert_eq!(persisted["expected_digest"], preview["expected_digest"]);
    // A second read must not consume or mutate lineage.
    assert_eq!(
        persisted,
        h.ok(
            "audio_source_retention_preview",
            json!({ "projectId": pid, "sourceId": imported["source_id"] }),
        )
    );
    // Draft note from the corrected revision with the fixture Pack: items
    // cite their segment; the draft stays a proposal.
    let draft = h.ok(
        "audio_draft_note",
        json!({ "revisionId": corrected["revision_id"], "packId": fixture_id }),
    );
    assert_eq!(draft["status"], "proposal", "{draft}");
    assert_eq!(draft["segments_evaluated"], 1, "{draft}");
    let items: Vec<&Value> = draft["sections"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|v| v.as_array().unwrap())
        .collect();
    assert!(!items.is_empty(), "{draft}");
    assert!(items.iter().all(|i| i["segment_seq"] == 1), "{draft}");
    // Optional speaker grouping labels every segment anonymously.
    let grouped = h.ok(
        "audio_transcribe",
        json!({ "projectId": pid, "sourceId": imported["source_id"], "route": "segmentation_only", "diarize": true }),
    );
    assert_eq!(
        grouped["transcript"]["segments"][0]["speaker"]["kind"], "anonymous",
        "{grouped}"
    );
    assert_eq!(
        h.call(
            "audio_transcribe",
            json!({ "projectId": pid, "sourceId": imported["source_id"], "route": "cloud" })
        )
        .unwrap_err()["kind"],
        "invalid"
    );
    // Reject arbitrary or malformed UI language values before model execution.
    for invalid_language in ["en-US", "AR", "<|ar|>", ""] {
        assert_eq!(
            h.call(
                "audio_transcribe",
                json!({ "projectId": pid, "sourceId": imported["source_id"],
                         "route": "local_asr_pack", "language": invalid_language })
            )
            .unwrap_err()["kind"],
            "invalid",
            "malformed language {invalid_language:?} must be refused"
        );
    }
    // Recovery path: previously downloaded app-owned model Packs are
    // re-admitted via the SAME signed Core boundary, not merely trusted
    // because an app-data directory happens to contain a manifest.
    let stored = h
        ._app
        .state::<crate::host::Host>()
        .state
        .lock()
        .unwrap()
        .data_dir()
        .unwrap()
        .join("audio-models")
        .join("whisper-tiny-en");
    std::fs::create_dir_all(&stored).unwrap();
    // The native command must refuse any existing app-owned cache before
    // spawning an HTTP worker, even if a user approves a second download.
    // This checks the actual named IPC handler; no network is ever opened.
    assert_eq!(
        h.call(
            "audio_model_download_start",
            json!({ "modelId": "whisper-tiny-en", "consent": true })
        )
        .unwrap_err()["kind"],
        "conflict",
        "a partial cached model cannot be silently overwritten"
    );
    std::fs::write(stored.join("pack.manifest.json"), b"{}").unwrap();
    let rejected = h.call(
        "audio_model_activate_existing",
        json!({ "modelId": "whisper-tiny-en" }),
    );
    assert!(
        rejected.is_err(),
        "Core must reject an unsigned saved model"
    );
    assert_eq!(
        h.call(
            "audio_model_activate_existing",
            json!({ "modelId": "../../arbitrary" })
        )
        .unwrap_err()["kind"],
        "invalid",
        "model IDs may never become arbitrary filesystem paths"
    );
    std::fs::remove_dir_all(&stored).unwrap();
    medscale_pack::asr_fixtures::synthetic_audio_pack(&stored);
    let catalog = h.ok("audio_model_catalog", json!({}));
    assert!(
        catalog
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == "whisper-tiny-en" && m["pack_files_present"] == true),
        "downloaded Pack must remain discoverable after relaunch: {catalog}"
    );
    // The signed synthetic Audio Pack correctly identifies the pinned
    // Whisper tiny.en provenance; change only an app-owned test copy of
    // model.meta.json to simulate a mislabeled local model. This must fail
    // before reaching Core; then restore exact original bytes for admission.
    let provenance_path = stored.join("model.meta.json");
    let original_provenance = std::fs::read(&provenance_path).unwrap();
    let mut altered: Value = serde_json::from_slice(&original_provenance).unwrap();
    altered["repository"] = json!("openai/whisper-tiny");
    std::fs::write(&provenance_path, serde_json::to_vec(&altered).unwrap()).unwrap();
    let wrong_source = h.call(
        "audio_model_activate_existing",
        json!({ "modelId": "whisper-tiny-en" }),
    );
    assert_eq!(
        wrong_source.unwrap_err()["kind"],
        "denied",
        "even an otherwise signed Pack cannot masquerade as another pinned model"
    );
    std::fs::write(&provenance_path, original_provenance).unwrap();
    // A genuine signed Pack with matching provenance now passes both the
    // allowlist preflight and Core's independent signature/digest admission.
    let recovered = h.ok(
        "audio_model_activate_existing",
        json!({ "modelId": "whisper-tiny-en" }),
    );
    assert_eq!(recovered["installed"], true, "{recovered}");

    // Restart again: Core re-verifies and restores the remembered Audio
    // Pack without any network request.
    h.ok("workspace_lock", json!({}));
    {
        let again = Harness::restart("medagent");
        again.ok("workspace_open_synthetic", json!({}));
        let status = again.ok("audio_asr_status", json!({}));
        assert!(
            status["routes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["route"] == "local_asr_pack" && r["available"] == true),
            "local ASR resumes after restart: {status}"
        );
        again.ok("workspace_lock", json!({}));
    }
    h.ok("workspace_open_synthetic", json!({}));

    // Exports: a subject's loss-aware FHIR export appends its disclosure.
    let before = h.ok("governance_overview", json!({}))["audit_rows"]
        .as_array()
        .map_or(0, Vec::len);
    let exported = h.ok(
        "exports_subject",
        json!({ "subjectRef": "synthetic-subject-ada", "purpose": "synthetic interchange review" }),
    );
    assert!(
        !exported["exports"].as_array().unwrap().is_empty(),
        "{exported}"
    );
    assert_eq!(exported["disclosure"]["scope"], "fhir_r4_loss_aware_export");
    let after = h.ok("governance_overview", json!({}))["audit_rows"]
        .as_array()
        .map_or(0, Vec::len);
    assert_eq!(
        after,
        before + 1,
        "the disclosure appears in the Audit Trail"
    );
    assert_eq!(
        h.call(
            "exports_subject",
            json!({ "subjectRef": "nobody", "purpose": "x" })
        )
        .unwrap_err()["kind"],
        "missing"
    );

    // Reads the MedAgent page makes, recorded for visual QA replay.
    for (cmd, args) in [
        ("workspace_status", json!({})),
        ("get_shell_status", json!({})),
        ("projects_list", json!({})),
        ("medagent_runs", json!({ "projectId": pid })),
        ("medagent_models", json!({})),
        ("medagent_sources", json!({})),
        ("models_overview", json!({})),
        ("models_catalog", json!({})),
        ("medagent_run_detail", json!({ "runId": rid })),
    ] {
        h.ok(cmd, args);
    }
    h.dump();
}

/// Explicit macOS real-human-speech qualification, never run in routine CI.
/// A disposable hosted runner supplies verified public LibriSpeech and signed
/// immutable Whisper Pack. The production Tauri IPC and Rust Core execute;
/// MockRuntime replaces only the OS WebView (not actual GUI automation).
#[test]
#[ignore = "requires disposable macOS runner, licensed human speech and pinned real Whisper"]
fn verified_public_human_wav_transcribes_via_native_tauri() {
    if std::env::var("MEDSCALE_QUAL_REAL_MAC_AUDIO").as_deref() != Ok("1") {
        return;
    }
    if std::env::consts::OS != "macos" {
        panic!("must run on a macOS hosted runner");
    }
    let wav = std::env::var("MEDSCALE_E2E_REAL_WAV_PATH")
        .expect("source-verified LibriSpeech WAV required");
    let pack = std::env::var("MEDSCALE_E2E_REAL_ASR_PACK_PATH")
        .expect("pinned signed Whisper Pack required");
    assert!(std::path::Path::new(&wav).is_file());
    assert!(
        std::path::Path::new(&pack)
            .join("pack.manifest.json")
            .is_file()
    );

    let h = Harness::new("mac-real-human-audio");
    h.call("workspace_open_synthetic", json!({}))
        .unwrap_or_else(|_| panic!("macOS workspace open failed"));
    let project = h
        .call(
            "project_create",
            json!({"name": "Public real audio qualification", "description": null}),
        )
        .unwrap_or_else(|_| panic!("macOS project creation failed"));
    let project_id = project["id"].as_str().expect("project ID");
    h.call("audio_admit_asr_pack", json!({"path": pack}))
        .unwrap_or_else(|_| panic!("native Core refused verified Pack"));
    let imported = h
        .call(
            "audio_import_wav",
            json!({"projectId": project_id, "path": wav, "sampleConfirmed": true}),
        )
        .unwrap_or_else(|_| panic!("native WAV import failed"));
    let source_id = imported["source_id"].as_str().expect("audio source ID");
    let transcribed = h
        .call(
            "audio_transcribe",
            json!({"projectId": project_id, "sourceId": source_id,
                   "route": "local_asr_pack", "language": "en"}),
        )
        .unwrap_or_else(|_| panic!("real Whisper transcription failed on macOS"));
    assert_eq!(transcribed["decision"]["outcome"], "allow");
    assert_eq!(transcribed["engine"]["is_fixture"], false);
    let revision = &transcribed["transcript"];
    let segments = revision["segments"]
        .as_array()
        .expect("transcript segments");
    assert!(
        segments
            .iter()
            .any(|s| s["text"].as_str().is_some_and(|t| t.trim().len() > 8)),
        "public human WAV did not produce local Whisper text"
    );
    assert!(revision["revision_id"].is_string());
    // A real model returning text is not enough: source bytes, transcript
    // revision and audit receipt must survive an actual app workspace restart.
    // Reuse the merged project-scoped, read-only native storage inspection.
    let before_restart = h.ok(
        "audio_source_retention_preview",
        json!({"projectId": project_id, "sourceId": source_id}),
    );
    assert_eq!(before_restart["source_id"], source_id);
    assert_eq!(before_restart["revision_count"], 1);
    assert_eq!(before_restart["receipt_count"], 1);
    assert!(before_restart["recording_bytes"].as_u64().unwrap() > 44);
    assert_eq!(before_restart["delete_available"], false);

    h.call("workspace_lock", json!({}))
        .unwrap_or_else(|_| panic!("macOS workspace failed to seal"));
    let restored = Harness::restart("mac-real-human-audio");
    restored
        .call("workspace_open_synthetic", json!({}))
        .unwrap_or_else(|_| panic!("macOS workspace did not reopen"));
    let status = restored
        .call("audio_asr_status", json!({}))
        .unwrap_or_else(|_| panic!("ASR status unavailable after restart"));
    assert!(
        status["routes"].as_array().is_some_and(|routes| routes
            .iter()
            .any(|r| r["route"] == "local_asr_pack" && r["available"] == true)),
        "native macOS did not restore the signed Whisper engine"
    );
    let after_restart = restored.ok(
        "audio_source_retention_preview",
        json!({"projectId": project_id, "sourceId": source_id}),
    );
    assert_eq!(
        after_restart, before_restart,
        "restart changed stored real source, transcript or receipt lineage"
    );
    // Only aggregate proof; do not print voice, transcript, speaker or paths.
    println!("MAC_NATIVE_REAL_HUMAN_ASR_OK clips=1 model=whisper-tiny-en restart=true");
}

#[test]
fn a_packaged_build_refuses_a_remembered_pack_folder_from_an_earlier_build() {
    use crate::cmd_ops::remembered_pack_dir;
    let root = std::env::temp_dir().join(format!("medscale-remembered-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let outside = root.join("elsewhere");
    std::fs::create_dir_all(&outside).unwrap();
    let dirs = || {
        std::collections::BTreeMap::from([(
            "old-pack".to_owned(),
            outside.to_string_lossy().into_owned(),
        )])
    };
    let refused = remembered_pack_dir(dirs(), "old-pack", &root, false).unwrap_err();
    assert_eq!(refused.kind, "denied");
    #[cfg(windows)]
    {
        let network = std::collections::BTreeMap::from([(
            "old-pack".to_owned(),
            r"\\host\share\pack".to_owned(),
        )]);
        let refused = remembered_pack_dir(network, "old-pack", &root, true).unwrap_err();
        assert_eq!(refused.kind, "denied", "a network path is never contacted");
    }
    let unknown = remembered_pack_dir(dirs(), "other-pack", &root, false).unwrap_err();
    assert_eq!(unknown.kind, "unavailable");
    assert_eq!(
        remembered_pack_dir(dirs(), "old-pack", &root, true).unwrap(),
        outside.to_string_lossy()
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_packaged_build_admits_packs_only_from_its_own_model_folder() {
    use crate::host::pack_dir_allowed;
    let root = std::env::temp_dir().join(format!("medscale-pack-dir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let data = root.join("data");
    let inside = data.join("audio-models").join("whisper-tiny-en");
    let inside_catalog = data.join("catalog-models").join("openmed-ner-tiny");
    let outside = root.join("elsewhere");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&inside_catalog).unwrap();
    std::fs::create_dir_all(&outside).unwrap();

    assert!(pack_dir_allowed(&inside, &data, false));
    assert!(pack_dir_allowed(&inside_catalog, &data, false));
    assert!(!pack_dir_allowed(&outside, &data, false));
    assert!(
        !pack_dir_allowed(&data.join("audio-models"), &data, false),
        "the folder itself is not a Pack"
    );
    assert!(
        !pack_dir_allowed(&data.join("catalog-models"), &data, false),
        "the catalog-models folder itself is not a Pack"
    );
    assert!(
        !pack_dir_allowed(
            &inside.join("..").join("..").join("..").join("elsewhere"),
            &data,
            false
        ),
        "parent steps can't climb out"
    );
    assert!(!pack_dir_allowed(
        &data.join("audio-models").join("missing"),
        &data,
        false
    ));
    assert!(!pack_dir_allowed(&outside, &root.join("no-data"), false));
    assert!(
        pack_dir_allowed(&outside, &data, true),
        "test builds may admit any folder"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_interrupted_vault_creation_is_moved_aside_and_a_real_vault_never_is() {
    use crate::host::{only_unfinished_vault_files, set_aside_unfinished_vault};
    let base = std::env::temp_dir().join(format!("medscale-unfinished-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let root = base.join("encrypted");
    let manifest = base.join("encrypted.desktop-seed.json");

    assert!(only_unfinished_vault_files(&root), "nothing there at all");

    std::fs::create_dir(&root).unwrap();
    for name in [
        "vault_header.json",
        "meta.work.sqlite3",
        ".writer.lock",
        ".session.lock",
    ] {
        std::fs::write(root.join(name), name).unwrap();
    }
    assert!(only_unfinished_vault_files(&root));

    // A seal means a real vault, whatever else is there.
    std::fs::write(root.join("meta.sealed"), b"sealed").unwrap();
    assert!(!only_unfinished_vault_files(&root));
    std::fs::remove_file(root.join("meta.sealed")).unwrap();

    // So does anything creation doesn't write.
    std::fs::write(root.join("something-else"), b"keep").unwrap();
    assert!(!only_unfinished_vault_files(&root));
    std::fs::remove_file(root.join("something-else")).unwrap();
    std::fs::create_dir(root.join("sealed_blobs")).unwrap();
    assert!(
        !only_unfinished_vault_files(&root),
        "a folder isn't a creation file"
    );
    std::fs::remove_dir(root.join("sealed_blobs")).unwrap();

    // Moved, not deleted, and a second interrupted creation doesn't collide.
    std::fs::write(&manifest, b"{}").unwrap();
    let first = set_aside_unfinished_vault(&root, &manifest).unwrap();
    assert!(!root.exists());
    assert!(!manifest.exists());
    assert_eq!(
        std::fs::read(first.join("vault_header.json")).unwrap(),
        b"vault_header.json",
        "the moved files are intact"
    );
    assert!(first.join("encrypted.desktop-seed.json").is_file());

    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("vault_header.json"), b"second").unwrap();
    let second = set_aside_unfinished_vault(&root, &manifest).unwrap();
    assert_ne!(first, second);
    assert!(first.exists());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn wave2_privacy_clinical_and_units_ipc_roundtrip() {
    let h = Harness::new("wave2-ipc");

    let presets = h.ok("privacy_v4_presets", json!({}));
    assert_eq!(presets["presets"].as_array().unwrap().len(), 25);

    let deid = h.ok(
        "privacy_v4_deidentify",
        json!({
            "text": "المريض أحمد حضر بتاريخ 2026-11-28، Diabetes mellitus، SSN 123-45-6789.",
            "policyName": "saudi_pdpl",
            "calendar": "gregorian",
            "dateShiftDays": 14,
            "rtlIsolate": true,
            "clinicalProtect": true,
            "safetySweep": true
        }),
    );
    assert_eq!(deid["receipt_verified"], true);
    assert_eq!(deid["rtl_isolated"], true);
    assert!(
        deid["redacted_text"]
            .as_str()
            .unwrap()
            .contains("2026-12-12")
    );

    let risk = h.ok(
        "privacy_v4_risk",
        json!({
            "records": [
                { "age": "30-39", "zip": "100**", "dx": "asthma" },
                { "age": "30-39", "zip": "100**", "dx": "diabetes" },
                { "age": "40-49", "zip": "200**", "dx": "asthma" }
            ],
            "quasiIdentifiers": ["age", "zip"],
            "sensitiveAttributes": ["dx"]
        }),
    );
    assert_eq!(risk["record_count"], 3);
    assert_eq!(risk["k_min"], 1);

    let clin = h.ok(
        "clinical_v4_analyze",
        json!({
            "text": "Assessment:\nDenies chest pain.\nMedications:\nMetformin 500 mg tablet by mouth twice daily for 30 days"
        }),
    );
    assert!(!clin["sections"].as_array().unwrap().is_empty());
    assert_eq!(clin["parsed_sigs"].as_array().unwrap().len(), 1);
    assert_eq!(clin["parsed_sigs"][0]["frequency_per_day"], 2.0);

    let units = h.ok(
        "units_v4_convert",
        json!({
            "value": 90.0,
            "fromUnit": "mg/dL",
            "toUnit": "mmol/L",
            "analyte": "glucose"
        }),
    );
    assert_eq!(units["conversion"]["status"], "ok");
}

#[test]
fn wave3_multimodal_interop_agent_and_eval_ipc_roundtrip() {
    let h = Harness::new("wave3-ipc");

    // 1. Multimodal HTML scrub + GPL .msg refusal
    let html = h.ok(
        "multimodal_v4_process",
        json!({
            "request": {
                "format": "html",
                "text": "<html><body><p>SSN 123-45-6789</p><script>alert(1)</script></body></html>"
            }
        }),
    );
    assert_eq!(html["status"], "processed");
    assert!(
        !html["scrubbed_text"]
            .as_str()
            .unwrap()
            .contains("123-45-6789")
    );

    let msg_err = h
        .call(
            "multimodal_v4_process",
            json!({
                "request": {
                    "format": "msg",
                    "text": "synthetic msg"
                }
            }),
        )
        .expect_err("msg must refuse");
    assert_eq!(msg_err["kind"], "invalid");

    // 2. Native Part 10 DICOM PS3.15 de-identification
    let mut dcm = vec![0u8; 128];
    dcm.extend_from_slice(b"DICM");
    let push_short = |buf: &mut Vec<u8>, g: u16, e: u16, vr: &[u8; 2], mut val: Vec<u8>| {
        if val.len() % 2 == 1 {
            val.push(b' ');
        }
        buf.extend_from_slice(&g.to_le_bytes());
        buf.extend_from_slice(&e.to_le_bytes());
        buf.extend_from_slice(vr);
        buf.extend_from_slice(&(val.len() as u16).to_le_bytes());
        buf.extend_from_slice(&val);
    };
    push_short(
        &mut dcm,
        0x0002,
        0x0010,
        b"UI",
        b"1.2.840.10008.1.2.1".to_vec(),
    );
    push_short(&mut dcm, 0x0008, 0x0018, b"UI", b"1.2.840.999.202".to_vec());
    push_short(&mut dcm, 0x0010, 0x0010, b"PN", b"Example^Jane".to_vec());
    push_short(&mut dcm, 0x0010, 0x0020, b"LO", b"MRN-554433".to_vec());
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut dcm_b64 = String::with_capacity(dcm.len().div_ceil(3) * 4);
    for chunk in dcm.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        dcm_b64.push(TBL[b0 >> 2] as char);
        dcm_b64.push(TBL[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        dcm_b64.push(if chunk.len() > 1 {
            TBL[((b1 & 0x0F) << 2) | (b2 >> 6)] as char
        } else {
            '='
        });
        dcm_b64.push(if chunk.len() > 2 {
            TBL[b2 & 0x3F] as char
        } else {
            '='
        });
    }
    let dcm_res = h.ok(
        "dicom_v4_deidentify",
        json!({
            "request": {
                "base64_payload": dcm_b64,
                "date_shift_days": 7
            }
        }),
    );
    assert_eq!(dcm_res["residual_clean"], true);
    assert!(dcm_res["uids_remapped"].as_u64().unwrap() >= 1);

    // 3. Interop SMART audit + GPL sdcmicro refusal
    let smart = h.ok(
        "interop_v4_process",
        json!({
            "request": {
                "operation": "smart_audit",
                "workflow_id": "patient_summary",
                "required_scopes": ["patient/Patient.r"],
                "declared_scopes": ["patient/Patient.r", "system/*.cruds"]
            }
        }),
    );
    assert_eq!(smart["status"], "excessive");

    let bridge_err = h
        .call(
            "interop_v4_process",
            json!({
                "request": {
                    "operation": "bridge_check",
                    "bridge_name": "sdcmicro"
                }
            }),
        )
        .expect_err("sdcmicro GPL bridge must refuse");
    assert_eq!(bridge_err["kind"], "invalid");

    // 4. Agent governance: phase gate + injection guard + non-authorizing trial draft
    let phase_denied = h.ok(
        "agent_v4_govern",
        json!({
            "request": {
                "operation": "check_phase",
                "current_phase": "waiting_review",
                "target_phase": "preflight",
                "reviewed": false
            }
        }),
    );
    assert_eq!(phase_denied["allowed"], false);

    let trial = h.ok(
        "agent_v4_govern",
        json!({
            "request": {
                "operation": "trial_eligibility_draft",
                "trial_id": "NCT-SYNTH-IPC",
                "criteria": [{ "criterion_id": "c1", "rule_state": "met", "model_state": "unmet" }]
            }
        }),
    );
    assert_eq!(trial["result"]["authorizes_enrollment"], false);

    // 5. MCP SSRF metadata block + consent receipt
    let ssrf = h.ok(
        "mcp_v4_policy_check",
        json!({
            "request": {
                "operation": "validate_endpoint",
                "endpoint": "https://169.254.169.254/latest",
                "resolved_ips": ["169.254.169.254"],
                "allowed_origins": ["https://169.254.169.254"]
            }
        }),
    );
    assert_eq!(ssrf["allowed"], false);

    // 6. Eval span F1 & restricted terminology quarantine
    let spans = h.ok(
        "eval_v4_run",
        json!({
            "request": {
                "operation": "score_spans",
                "gold_spans": [{ "start": 0, "end": 7, "label": "Drug" }],
                "pred_spans": [{ "start": 0, "end": 7, "label": "Drug" }]
            }
        }),
    );
    assert_eq!(spans["passed"], true);
    assert_eq!(spans["result"]["strict"]["f1"], 1.0);

    let snomed = h.ok(
        "eval_v4_run",
        json!({
            "request": {
                "operation": "terminology_guard",
                "terminology_name": "snomed_ct"
            }
        }),
    );
    assert_eq!(snomed["passed"], false);

    // 7. Governed Clinical Skills discovery & execution
    let skills = h.ok(
        "skills_v4_execute",
        json!({ "request": { "operation": "list_skills" } }),
    );
    assert_eq!(skills["allowed"], true);
    assert_eq!(skills["result"]["total"], 74);

    let py = h.ok(
        "python_worker_execute",
        json!({ "request": { "op": "capabilities" } }),
    );
    assert!(py["ok"] == true || py["unavailable"] == true);
}

#[test]
fn models_local_storage_sweep_and_remove_work_under_core_bounds() {
    let h = Harness::new("models-storage");
    h.ok("workspace_open_synthetic", json!({}));

    let data_dir = h
        ._app
        .state::<crate::host::Host>()
        .state
        .lock()
        .unwrap()
        .data_dir()
        .unwrap()
        .to_path_buf();
    let initial = h.ok("models_local_storage", json!({}));
    assert_eq!(initial["storage_scope"], "catalog-models", "{initial}");
    assert!(
        initial.get("root").is_none(),
        "IPC must not expose host storage root path: {initial}"
    );
    assert!(
        initial["free_disk_bytes"].as_u64().is_some_and(|b| b > 0)
            || initial["free_disk_bytes"].is_null(),
        "{initial}"
    );
    let packs_root = data_dir.join("catalog-models");

    let orphan_dir = packs_root.join("orphan-download");
    std::fs::create_dir_all(&orphan_dir).unwrap();
    std::fs::write(orphan_dir.join(".medscale-staging"), b"partial\n").unwrap();
    std::fs::write(orphan_dir.join("weights.bin.part"), b"0123456789").unwrap();

    let fake_pack_dir = packs_root.join("sample-ner-pack");
    std::fs::create_dir_all(&fake_pack_dir).unwrap();
    std::fs::write(
        fake_pack_dir.join("pack.manifest.json"),
        json!({
            "pack_id": "sample-ner-pack",
            "version": "0.1.0",
            "promotion_state": "installed"
        })
        .to_string(),
    )
    .unwrap();

    // Packaged-build policy (allow_external = false) allows catalog-models and
    // verified child removal by dir_name while refusing ID mismatches, traversal,
    // audio-models, fixture-packs, and external paths.
    assert!(crate::host::pack_storage_root_allowed(
        &packs_root,
        &data_dir,
        false
    ));
    assert!(crate::cmd_ops::resolve_pack_storage_root(&data_dir, None, false).is_ok());
    assert!(
        crate::cmd_ops::validate_pack_removal_target(
            &data_dir,
            "sample-ner-pack",
            Some("sample-ner-pack"),
            None,
            false,
        )
        .is_ok()
    );
    assert!(
        crate::cmd_ops::validate_pack_removal_target(
            &data_dir,
            "wrong-pack-id",
            Some("sample-ner-pack"),
            None,
            false,
        )
        .is_err()
    );
    assert!(
        crate::cmd_ops::validate_pack_removal_target(
            &data_dir,
            "sample-ner-pack",
            Some("../bystander"),
            None,
            false,
        )
        .is_err()
    );
    assert_eq!(
        crate::host::sanitize_error_message("C:/Users/alice/vault failed (OS ERROR 5)"),
        "the operation could not be completed on local storage"
    );
    assert_eq!(
        crate::host::sanitize_error_message("/opt/medscale/secret/file"),
        "the operation could not be completed on local storage"
    );

    let storage = h.ok("models_local_storage", json!({}));
    assert_eq!(storage["packs"].as_array().unwrap().len(), 1, "{storage}");
    assert_eq!(storage["packs"][0]["pack_id"], "sample-ner-pack");
    assert_eq!(storage["packs"][0]["dir_name"], "sample-ner-pack");
    assert!(storage["packs"][0].get("path").is_none());
    assert_eq!(
        storage["partials"].as_array().unwrap().len(),
        1,
        "{storage}"
    );
    assert_eq!(storage["partials"][0]["dir_name"], "orphan-download");
    assert!(storage["partials"][0].get("path").is_none());

    let swept = h.ok("models_sweep_partials", json!({}));
    assert_eq!(swept["swept_count"], 1, "{swept}");
    assert_eq!(swept["swept_dir_names"][0], "orphan-download");
    assert!(swept.get("swept_partial_dirs").is_none());
    assert!(!orphan_dir.exists(), "orphan partial dir must be deleted");
    assert!(
        fake_pack_dir.exists(),
        "verified pack dir must remain intact"
    );

    // Fixture pack cannot be deleted whether workspace is open or locked.
    h.ok("models_admit_fixture_pack", json!({}));
    let models = h.ok("medagent_models", json!({}));
    let fixture_id = models
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["fixture"] == true)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let fixture_err = h
        .call("models_remove_pack", json!({ "packId": fixture_id }))
        .unwrap_err();
    assert_eq!(fixture_err["kind"], "denied", "{fixture_err}");
    h.ok("workspace_lock", json!({}));
    let locked_fixture_err = h
        .call("models_remove_pack", json!({ "packId": fixture_id }))
        .unwrap_err();
    assert_eq!(locked_fixture_err["kind"], "denied", "{locked_fixture_err}");
    h.ok("workspace_open_synthetic", json!({}));

    // Standalone local pack directory is safely removed via dirName (no host path in IPC).
    let removed = h.ok(
        "models_remove_pack",
        json!({
            "packId": "sample-ner-pack",
            "dirName": "sample-ner-pack",
        }),
    );
    assert!(
        removed["freed_disk_bytes"].as_u64().unwrap() > 0,
        "{removed}"
    );
    assert!(!fake_pack_dir.exists());
}
