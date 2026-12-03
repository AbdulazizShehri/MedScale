//! Workspace, clinical and governance commands. Every command is named and
//! typed; none accepts a capability, Core method, path or arbitrary request.

use medscale_contracts::evidence::LexicalRetrieveRequest;
use medscale_core::{CliSession, build_doctor_report, default_synthetic_corpus};
use medscale_desktop_vm::{
    patient_workspace::PatientWorkspaceVm, population_insights::PopulationInsightsVm,
    utility_surfaces::UtilitySurfacesVm,
};
use serde_json::{Value, json};

use crate::host::{self, CmdError, CmdResult, Host, State, VaultKind};

pub(crate) fn lock(host: &Host) -> CmdResult<std::sync::MutexGuard<'_, State>> {
    host.state
        .lock()
        .map_err(|_| CmdError::new("internal", "Internal: host state lock poisoned"))
}

fn vault_label(state: &State) -> Value {
    match &state.workspace {
        None => json!(null),
        Some(ws) => json!({
            "kind": ws.kind,
            "label": match ws.kind {
                VaultKind::Synthetic => "Synthetic workspace",
                VaultKind::Encrypted => "Encrypted workspace",
            },
            "vault_id": match ws.kind {
                VaultKind::Synthetic => "desktop-synthetic",
                VaultKind::Encrypted => "desktop-encrypted",
            },
            "subjects": ws.seed.subjects.len(),
            "sources": ws.seed.sources.len(),
        }),
    }
}

pub(crate) fn doctor(state: &State) -> medscale_contracts::doctor::DoctorReport {
    let root = state
        .workspace
        .as_ref()
        .map(|ws| ws.vault_root.display().to_string());
    let mut report = build_doctor_report(
        root.as_deref(),
        state.workspace.is_some(),
        medscale_core::privacy_proof_artifact_present(),
    );
    describe_this_desktop(&mut report);
    report
}

/// Core's report describes the CLI and the legacy native shell. This process
/// is the Tauri desktop, which also offers consented Whisper downloads and
/// allowlisted browsing, so say what is true of it.
fn describe_this_desktop(report: &mut medscale_contracts::doctor::DoctorReport) {
    report.desktop_shell = "tauri_webview".to_owned();
    report.tauri_admitted = true;
    report.product_runtime_egress =
        "Default deny, except a Whisper model download you approve and sites you allowlist in Browse"
            .to_owned();
    report.packs_runtime.online_download_authorized = true;
    report.network_broker.http_client = "ureq_https_no_proxy_no_redirect".to_owned();
    report.notes.retain(|note| {
        !note.starts_with("Native Slint Desktop shell")
            && !note.starts_with("Product egress DEFAULT_DENY")
            && !note.starts_with("Online packs READY_BASE")
    });
    report.notes.insert(
        0,
        "Tauri desktop: Core in process. Whisper models download only after explicit approval, from pinned revisions, checked against SHA-256 digests in source"
            .to_owned(),
    );
}

// ───────────────────────────── workspace ─────────────────────────────

/// Shell diagnostic kept for the existing invoke-boundary tests. Version 2
/// reports the real connection state instead of a fixed "unavailable".
#[tauri::command(async)]
pub fn get_shell_status(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let state = lock(&host)?;
    let open = state.workspace.is_some();
    let synthetic = state
        .workspace
        .as_ref()
        .is_none_or(|ws| ws.kind == VaultKind::Synthetic);
    Ok(json!({
        "schemaVersion": 2,
        "coreConnection": if open { "connected" } else { "idle" },
        "detail": if open {
            "Core is running in-process against the open local vault."
        } else {
            "No workspace is open. Unlock a vault or open the synthetic workspace."
        },
        "syntheticOnly": synthetic,
    }))
}

#[tauri::command(async)]
pub fn ui_prefs_set(
    host: tauri::State<'_, Host>,
    theme: String,
    density: String,
    locale: Option<String>,
) -> CmdResult<()> {
    let state = lock(&host)?;
    host::write_ui_prefs(state.data_dir()?, &theme, &density, locale.as_deref())
}

#[tauri::command(async)]
pub fn workspace_status(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    state.enforce_idle_lock();
    let report = doctor(&state);
    Ok(json!({
        "open": state.workspace.is_some(),
        "workspace": vault_label(&state),
        // A seed list is not a vault. A legacy orphaned .desktop-seed.json can
        // outlive the encrypted Core files, especially across reinstallations.
        "encrypted_vault_exists": host::encrypted_root(&state)
            .map(|root| root.join("vault_header.json").is_file() && root.join("meta.sealed").is_file())
            .unwrap_or(false),
        "set_aside_exists": state.data_dir().map(host::set_aside_exists).unwrap_or(false),
        "sample_workspace_exists": state.data_dir().map(host::sample_workspace_exists).unwrap_or(false),
        "ui_prefs": state.data_dir().map(host::read_ui_prefs).unwrap_or(Value::Null),
        "webview_inprivate": host.webview_privacy.snapshot(),
        "version": medscale_contracts::MEDSCALE_VERSION,
        "external_packs_allowed": host::EXTERNAL_PACKS_ALLOWED,
        "local_only": report.local_only,
        "real_phi_authorized": report.real_phi_authorized,
        "network_default_deny": report.network_broker.default_deny,
        "egress": report.product_runtime_egress,
    }))
}

#[tauri::command(async)]
pub fn workspace_open_synthetic(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    state.workspace = None;
    let recovered = host::open_synthetic(&mut state)?;
    let mut label = vault_label(&state);
    if let Some(object) = label.as_object_mut() {
        object.insert(
            "recovered_interrupted_seed".to_owned(),
            Value::Bool(recovered),
        );
    }
    Ok(label)
}

/// Spec 108 step 5: move an un-openable sample aside (never deletes).
#[tauri::command(async)]
pub fn workspace_set_aside_synthetic(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    host::set_aside_synthetic(&mut state)?;
    Ok(json!({ "set_aside": true }))
}

/// Spec 108 step 5: permanently delete the set-aside sample.
#[tauri::command(async)]
pub fn workspace_delete_set_aside_synthetic(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let state = lock(&host)?;
    host::delete_set_aside_synthetic(&state)?;
    Ok(json!({ "deleted": true }))
}

#[tauri::command(async)]
pub fn workspace_create_encrypted(
    host: tauri::State<'_, Host>,
    mut passphrase: String,
) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    state.workspace = None;
    let res = host::create_encrypted(&mut state, &passphrase);
    medscale_core::zeroize_string(&mut passphrase);
    let codes = res?;
    Ok(json!({ "workspace": vault_label(&state), "recovery_codes": codes }))
}

#[tauri::command(async)]
pub fn workspace_unlock(host: tauri::State<'_, Host>, mut passphrase: String) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    state.workspace = None;
    let res = host::unlock_encrypted(&mut state, &passphrase);
    medscale_core::zeroize_string(&mut passphrase);
    let outcome = res?;
    Ok(label_with_outcome(&state, outcome))
}

#[tauri::command(async)]
pub fn workspace_unlock_with_recovery_code(
    host: tauri::State<'_, Host>,
    mut code: String,
) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    state.workspace = None;
    let res = host::unlock_encrypted_with_recovery_code(&mut state, &code);
    medscale_core::zeroize_string(&mut code);
    let outcome = res?;
    Ok(label_with_outcome(&state, outcome))
}

/// Spec 109: opens after the user confirmed moving an interrupted session aside,
/// because its check could not finish. Exactly one secret is required.
#[tauri::command(async)]
pub fn workspace_unlock_moving_session_aside(
    host: tauri::State<'_, Host>,
    mut passphrase: Option<String>,
    mut code: Option<String>,
) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    state.workspace = None;
    let res = host::unlock_encrypted_moving_session_aside(
        &mut state,
        passphrase.as_deref(),
        code.as_deref(),
    );
    if let Some(ref mut p) = passphrase {
        medscale_core::zeroize_string(p);
    }
    if let Some(ref mut c) = code {
        medscale_core::zeroize_string(c);
    }
    let outcome = res?;
    Ok(label_with_outcome(&state, outcome))
}

fn label_with_outcome(
    state: &State,
    outcome: Option<medscale_contracts::envelopes::VaultOpenOutcome>,
) -> Value {
    let mut label = vault_label(state);
    if let Some(object) = label.as_object_mut() {
        object.insert("open_outcome".to_owned(), json!(outcome));
        let older = state
            .workspace
            .as_ref()
            .and_then(|ws| ws.session.last_older_copy());
        object.insert("older_copy".to_owned(), json!(older));
    }
    label
}

/// Spec 109: only an open encrypted vault has recovery state.
fn encrypted_session(state: &mut State) -> CmdResult<&mut CliSession> {
    let ws = state.workspace()?;
    if ws.kind != host::VaultKind::Encrypted {
        return Err(CmdError::invalid(
            "Invalid: only an encrypted vault keeps recovery copies",
        ));
    }
    Ok(&mut ws.session)
}

fn recovery_kind(kind: &str) -> CmdResult<medscale_contracts::envelopes::VaultRecoveryKind> {
    use medscale_contracts::envelopes::VaultRecoveryKind;
    match kind {
        "pre_recovery_copy" => Ok(VaultRecoveryKind::PreRecoveryCopy),
        "discarded_session" => Ok(VaultRecoveryKind::DiscardedSession),
        _ => Err(CmdError::invalid("Invalid: unknown recovery item kind")),
    }
}

#[tauri::command(async)]
pub fn vault_recovery_items(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    Ok(json!(
        encrypted_session(&mut state)?.vault_recovery_items()?
    ))
}

#[tauri::command(async)]
pub fn vault_recovery_delete(
    host: tauri::State<'_, Host>,
    kind: String,
    id: String,
) -> CmdResult<Value> {
    let kind = recovery_kind(&kind)?;
    let id = host::bounded_id(&id)?.to_owned();
    let mut state = lock(&host)?;
    Ok(json!(
        encrypted_session(&mut state)?.delete_vault_recovery_item(kind, id)?
    ))
}

/// Seals this session, keeps that seal, restores the chosen copy, and closes.
#[tauri::command(async)]
pub fn vault_recovery_restore(host: tauri::State<'_, Host>, id: String) -> CmdResult<()> {
    let id = host::bounded_id(&id)?.to_owned();
    let mut state = lock(&host)?;
    encrypted_session(&mut state)?.restore_vault_recovery_copy(id)?;
    state.workspace = None;
    Ok(())
}

/// The open vault's session if it is encrypted; only it has keys to change.
fn encrypted_keys(state: &mut State) -> CmdResult<&mut CliSession> {
    let ws = state.workspace()?;
    if ws.kind != host::VaultKind::Encrypted {
        return Err(CmdError::invalid(
            "Invalid: only an encrypted vault has a passphrase",
        ));
    }
    Ok(&mut ws.session)
}

/// B3: rewraps the vault key under a new passphrase. Needs the current one.
#[tauri::command(async)]
pub fn vault_change_passphrase(
    host: tauri::State<'_, Host>,
    mut current: String,
    mut new_passphrase: String,
) -> CmdResult<()> {
    let valid = host::validate_passphrase(&new_passphrase);
    if let Err(err) = valid {
        medscale_core::zeroize_string(&mut current);
        medscale_core::zeroize_string(&mut new_passphrase);
        return Err(err);
    }
    let mut state = lock(&host)?;
    let res = encrypted_keys(&mut state)?
        .change_vault_passphrase(&current, &new_passphrase)
        .map_err(rekey_err);
    medscale_core::zeroize_string(&mut current);
    medscale_core::zeroize_string(&mut new_passphrase);
    res
}

/// B3: replaces every recovery code; the new ones are returned once.
#[tauri::command(async)]
pub fn vault_replace_recovery_codes(
    host: tauri::State<'_, Host>,
    mut current: String,
) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    let res = encrypted_keys(&mut state)?
        .replace_recovery_codes(&current)
        .map_err(rekey_err);
    medscale_core::zeroize_string(&mut current);
    let codes = res?;
    Ok(json!({ "recovery_codes": codes }))
}

fn rekey_err(err: medscale_contracts::envelopes::AuthorityError) -> CmdError {
    use medscale_contracts::envelopes::AuthorityError;
    match err {
        AuthorityError::MissingKeyMaterial => {
            CmdError::invalid("Invalid: the current passphrase is wrong. Nothing changed")
        }
        AuthorityError::Unavailable { .. } => CmdError::unavailable(
            "Unavailable: MedScale could not save the new key. Nothing changed. Check free disk space and try again",
        ),
        other => CmdError::from(other),
    }
}

#[tauri::command(async)]
pub fn workspace_lock(host: tauri::State<'_, Host>) -> CmdResult<()> {
    let mut state = lock(&host)?;
    seal_and_close(&mut state)
}

fn seal_and_close(state: &mut State) -> CmdResult<()> {
    // Seal first: if Core cannot seal the encrypted vault the workspace stays
    // open so nothing written since unlock is lost, and the error is shown.
    if let Some(ws) = state.workspace.as_mut() {
        ws.close().map_err(|err| match err {
            medscale_contracts::envelopes::AuthorityError::Unavailable { .. } => CmdError::unavailable(
                "Unavailable: MedScale could not save the vault. Nothing was lost. Check free disk space and try again",
            ),
            other => CmdError::from(other),
        })?;
    }
    // Dropping the session releases the lease and the in-memory keys.
    state.workspace = None;
    Ok(())
}

/// Locks the encrypted vault if it is open, then copies its sealed files into
/// a new `MedScale-backup-<time>` folder inside the chosen folder and checks
/// every copied file. The copy stays encrypted under the same passphrase and
/// recovery codes.
#[tauri::command(async)]
pub fn vault_backup(host: tauri::State<'_, Host>, folder: String) -> CmdResult<Value> {
    let parent = chosen_folder(&folder)?;
    let mut state = lock(&host)?;
    if matches!(
        state.workspace.as_ref().map(|ws| ws.kind),
        Some(VaultKind::Encrypted)
    ) {
        seal_and_close(&mut state)?;
    }
    let root = host::encrypted_root(&state)?;
    host::backup_encrypted(&root, &parent)
}

/// Replaces the encrypted vault with a backup. The vault it replaces is kept
/// beside it, never deleted. Only from the lock screen.
#[tauri::command(async)]
pub fn vault_restore(host: tauri::State<'_, Host>, folder: String) -> CmdResult<Value> {
    let backup = chosen_folder(&folder)?;
    let state = lock(&host)?;
    if state.workspace.is_some() {
        return Err(CmdError::invalid(
            "Invalid: lock the workspace before restoring a backup",
        ));
    }
    let root = host::encrypted_root(&state)?;
    host::restore_encrypted(&backup, &root)
}

fn chosen_folder(raw: &str) -> CmdResult<std::path::PathBuf> {
    let folder = std::path::PathBuf::from(host::bounded_text(raw, 1024)?);
    if !host::is_local_absolute(&folder) || !folder.is_dir() {
        return Err(CmdError::invalid(
            "Invalid: choose an existing folder on this computer",
        ));
    }
    Ok(folder)
}

// ───────────────────────────── clinical ─────────────────────────────

fn owned_subject<'a>(state: &'a mut State, subject: &str) -> CmdResult<&'a str> {
    let ws = state.workspace()?;
    ws.seed
        .subjects
        .iter()
        .find(|s| s.as_str() == subject)
        .map(String::as_str)
        .ok_or_else(|| CmdError::new("denied", "Denied: subject is outside this workspace"))
}

fn patient_vm(session: &mut CliSession, subject: &str) -> CmdResult<(PatientWorkspaceVm, Value)> {
    let brief = session.brief(subject)?;
    let timeline = session.timeline(subject)?;
    let coverage = session.coverage(subject)?;
    let vm = PatientWorkspaceVm::from_trusted(&brief, &timeline, &coverage)
        .map_err(|_| CmdError::new("corrupt", "Corrupt: projection failed authority checks"))?;
    let raw = json!({ "brief": brief, "timeline": timeline, "coverage": coverage });
    Ok((vm, raw))
}

#[tauri::command(async)]
pub fn patients_list(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    let ws = state.workspace()?;
    let subjects = ws.seed.subjects.clone();
    let mut rows = Vec::new();
    for subject in &subjects {
        let (vm, raw) = patient_vm(&mut ws.session, subject)?;
        let sources = ws
            .seed
            .sources
            .iter()
            .filter(|s| &s.subject_ref == subject)
            .count();
        rows.push(json!({
            "subject_ref": vm.subject_ref,
            "display_name": vm.display_name,
            "birth_date": vm.birth_date,
            "condition_summary": vm.condition_summary,
            "coverage_summary": vm.coverage_summary,
            "coverage_state": vm.coverage_state,
            "coverage_slots": raw["coverage"]["slots"].as_array().map(|slots| {
                slots.iter().map(|slot| json!({
                    "concept_key": slot["concept_key"],
                    "status": slot["status"],
                })).collect::<Vec<_>>()
            }),
            "latest_event": vm.timeline.first().map(|t| t.date.clone()),
            "event_count": vm.timeline.len(),
            "source_count": sources,
        }));
    }
    Ok(json!({ "subjects": rows, "scope": "Subjects promoted into this vault by this desktop" }))
}

#[tauri::command(async)]
pub fn patient_detail(host: tauri::State<'_, Host>, subject_ref: String) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    let subject = owned_subject(&mut state, host::bounded_id(&subject_ref)?)?.to_owned();
    let ws = state.workspace()?;
    let (vm, raw) = patient_vm(&mut ws.session, &subject)?;
    let sources: Vec<Value> = ws
        .seed
        .sources
        .iter()
        .filter(|s| s.subject_ref == subject)
        .map(|s| json!({ "source_id": s.source_id, "resource_type": s.resource_type, "fixture": s.fixture, "claim_kind": s.claim_kind }))
        .collect();
    Ok(json!({
        "subject_ref": vm.subject_ref,
        "display_name": vm.display_name,
        "birth_date": vm.birth_date,
        "condition_summary": vm.condition_summary,
        "coverage_summary": vm.coverage_summary,
        "coverage_state": vm.coverage_state,
        "timeline": vm.timeline.iter().map(|t| crate::obj!(t => date, title, detail, source, status)).collect::<Vec<_>>(),
        "labs": vm.labs.iter().map(|l| crate::obj!(l => label, value, unit, status, source)).collect::<Vec<_>>(),
        "medications_state": vm.medications_state,
        "documents_state": vm.documents_state,
        "care_plan_state": vm.care_plan_state,
        "sources": sources,
        "contracts": raw,
    }))
}

#[tauri::command(async)]
pub fn documents_list(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    let ws = state.workspace()?;
    let rows: Vec<Value> = ws
        .seed
        .sources
        .iter()
        .map(|s| {
            json!({
                "source_id": s.source_id,
                "resource_type": s.resource_type,
                "fixture": s.fixture,
                "claim_kind": s.claim_kind,
                "subject_ref": s.subject_ref,
            })
        })
        .collect();
    Ok(json!({
        "sources": rows,
        "document_understanding": "No OCR, transcription or clinical-note extraction projection is admitted. Holding a source does not mean its text was extracted.",
    }))
}

/// Imports one synthetic FHIR R4 JSON file for a subject through Core's
/// governed ingest and promotion into the open vault.
#[tauri::command(async)]
pub fn documents_import_fhir(
    host: tauri::State<'_, Host>,
    path: String,
    subject_ref: String,
) -> CmdResult<Value> {
    let path = host::bounded_text(&path, 1024)?;
    let subject = host::bounded_id(&subject_ref)?.to_owned();
    let file = std::path::Path::new(&path);
    if !host::is_local_absolute(file) {
        return Err(CmdError::invalid(
            "Invalid: choose a file on this computer by its absolute path",
        ));
    }
    let mut state = lock(&host)?;
    let workspace = state.workspace()?;
    let source = host::import_fhir(workspace, file, &subject)?;
    Ok(json!(source))
}

/// Loss-aware FHIR export of one subject's assertions (Spec 020/021). Core
/// appends the disclosure record in the same step; the result is shown, not
/// written to disk by the desktop.
#[tauri::command(async)]
pub fn exports_subject(
    host: tauri::State<'_, Host>,
    subject_ref: String,
    purpose: String,
) -> CmdResult<Value> {
    let subject = host::bounded_id(&subject_ref)?.to_owned();
    let purpose = host::bounded_text(&purpose, 200)?;
    let mut state = lock(&host)?;
    let (exports, record) = state.session()?.export_subject_fhir(
        medscale_contracts::objects::OpaqueId::new(&subject),
        purpose,
    )?;
    Ok(json!({ "exports": exports, "disclosure": record }))
}

fn corpus_json() -> Value {
    let corpus = default_synthetic_corpus();
    json!({
        // The one corpus this build has: a synthetic fixture bundled with the
        // app, the same in every workspace. Nothing a person imports is in it.
        "origin": "bundled_synthetic_fixture",
        "corpus_id": corpus.corpus_id,
        "version": corpus.version,
        "source_identity": corpus.source_identity(),
        "content_digest": corpus.content_digest.to_hex(),
        "rights": corpus.rights,
        "rights_uri": corpus.rights_uri,
        "documents": corpus.documents.iter().map(|d| json!({
            "doc_id": d.doc_id,
            "text": d.text,
            "content_digest": d.content_digest.to_hex(),
            "status": d.status,
            "freshness_marker": d.freshness_marker,
            "conflict_marker": d.conflict_marker,
        })).collect::<Vec<_>>(),
    })
}

#[tauri::command(async)]
pub fn evidence_corpus() -> CmdResult<Value> {
    Ok(corpus_json())
}

#[tauri::command(async)]
pub fn evidence_search(
    host: tauri::State<'_, Host>,
    query: String,
    include_retracted: bool,
) -> CmdResult<Value> {
    let query = host::bounded_text(&query, 256)?;
    let mut state = lock(&host)?;
    let result = state.session()?.retrieve_lexical(LexicalRetrieveRequest {
        query,
        corpus_id: default_synthetic_corpus().corpus_id.clone(),
        max_hits: 20,
        include_retracted,
    })?;
    Ok(json!(result))
}

fn insights_vm(state: &mut State) -> CmdResult<PopulationInsightsVm> {
    let ws = state.workspace()?;
    let subjects = ws.seed.subjects.clone();
    let mut pairs = Vec::new();
    for subject in &subjects {
        pairs.push((ws.session.brief(subject)?, ws.session.coverage(subject)?));
    }
    let retrieval = ws.session.retrieve_lexical(LexicalRetrieveRequest {
        query: "evidence review coverage".to_owned(),
        corpus_id: default_synthetic_corpus().corpus_id.clone(),
        max_hits: 5,
        include_retracted: true,
    })?;
    PopulationInsightsVm::from_trusted(&pairs, &retrieval).map_err(|_| {
        CmdError::new(
            "corrupt",
            "Corrupt: cohort projection failed authority checks",
        )
    })
}

#[tauri::command(async)]
pub fn insights_overview(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    let vm = insights_vm(&mut state)?;
    Ok(json!({
        "synthetic_only": vm.synthetic_only,
        "cohort_size": vm.cohort_size,
        "review_attention_count": vm.review_attention_count,
        "evidence_gap_count": vm.evidence_gap_count,
        "present_count": vm.present_count,
        "condition_distribution": vm.condition_distribution.iter().map(|r| crate::obj!(r => label, value, detail, status)).collect::<Vec<_>>(),
        "coverage_distribution": vm.coverage_distribution.iter().map(|r| crate::obj!(r => label, value, detail, status)).collect::<Vec<_>>(),
        "cohorts": vm.cohorts.iter().map(|r| crate::obj!(r => subject_ref, display_name, condition, evidence_state, review_attention)).collect::<Vec<_>>(),
        "evidence": vm.evidence.iter().map(|r| crate::obj!(r => source, title, snippet, metadata)).collect::<Vec<_>>(),
        "risk_state": vm.risk_state,
        "trend_state": vm.trend_state,
        "gap_state": vm.gap_state,
        "recommendation_state": vm.recommendation_state,
        "assistant_default": vm.assistant_default,
    }))
}

#[tauri::command(async)]
/// Answers a question from the evidence corpus by extraction: Core's lexical
/// retrieval ranks documents, and the best-supported sentences are returned
/// with their document and content digest. Abstains when nothing supports
/// the question; nothing is generated.
pub fn insights_ask(host: tauri::State<'_, Host>, query: String) -> CmdResult<Value> {
    let query = host::bounded_text(&query, 256)?;
    let mut state = lock(&host)?;
    let corpus = default_synthetic_corpus();
    let result = state.session()?.retrieve_lexical(LexicalRetrieveRequest {
        query: query.clone(),
        corpus_id: corpus.corpus_id.clone(),
        max_hits: 10,
        include_retracted: false,
    })?;
    let passages: Vec<crate::synthesis::Passage<'_>> = result
        .hits
        .iter()
        .filter_map(|hit| {
            let doc = corpus
                .documents
                .iter()
                .find(|d| d.doc_id == hit.doc_id.as_str())?;
            Some(crate::synthesis::Passage {
                doc_id: &doc.doc_id,
                text: &doc.text,
                content_digest: doc.content_digest.to_hex(),
                retracted: hit.retracted,
                conflict_marker: hit.conflict_marker.clone(),
                freshness_marker: hit.freshness_marker.clone(),
            })
        })
        .collect();
    let answer = crate::synthesis::answer(&query, &passages);
    Ok(json!({
        "answer": answer,
        "corpus_id": result.corpus_id,
        "corpus_version": result.corpus_version,
        "evaluation_id": result.evaluation_id.as_str(),
    }))
}

// ───────────────────────────── governance ─────────────────────────────

fn utility(state: &mut State) -> CmdResult<UtilitySurfacesVm> {
    let report = doctor(state);
    let disclosures = match state.workspace.as_mut() {
        Some(ws) => ws.session.disclosures()?,
        None => Vec::new(),
    };
    Ok(UtilitySurfacesVm::from_doctor(&report, &disclosures))
}

#[tauri::command(async)]
pub fn governance_overview(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let mut state = lock(&host)?;
    let vm = utility(&mut state)?;
    let fhir = match state.workspace.as_mut() {
        Some(ws) => Some(ws.session.fhir_support_matrix()?),
        None => None,
    };
    Ok(json!({
        "synthetic_only": vm.synthetic_only,
        "audit_boundary": vm.audit_boundary,
        "export_boundary": vm.export_boundary,
        "settings_boundary": vm.settings_boundary,
        "integrations_boundary": vm.integrations_boundary,
        "audit_rows": vm.audit_rows.iter().map(|r| crate::obj!(r => record_id, action, subject, detail, status)).collect::<Vec<_>>(),
        "export_rows": vm.export_rows.iter().map(|r| crate::obj!(r => label, value, detail, status)).collect::<Vec<_>>(),
        "settings_rows": vm.settings_rows.iter().map(|r| crate::obj!(r => label, value, detail, status)).collect::<Vec<_>>(),
        "integration_rows": vm.integration_rows.iter().map(|r| crate::obj!(r => label, value, detail, status)).collect::<Vec<_>>(),
        "missing_release_evidence": vm.missing_release_evidence,
        "fhir_support": fhir,
    }))
}

#[tauri::command(async)]
pub fn about_info(host: tauri::State<'_, Host>) -> CmdResult<Value> {
    let state = lock(&host)?;
    let report = doctor(&state);
    Ok(json!({
        "product": "MedScale",
        "tagline": "Your local AI workspace",
        "version": medscale_contracts::MEDSCALE_VERSION,
        "shell": "Tauri 2",
        "core": "Rust Core Host, in-process",
        "local_only": report.local_only,
        "network_default_deny": report.network_broker.default_deny,
        "license": "Apache-2.0",
        "build_profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        // Qualification state comes from the Core doctor, never from the product name.
        "release_ready": report.release_qualification.release_ready,
        "webview_inprivate": host.webview_privacy.snapshot(),
        "target": std::env::consts::OS.to_owned() + "-" + std::env::consts::ARCH,
    }))
}
