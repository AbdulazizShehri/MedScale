//! MedScale v4 multimodal, DICOM, interop, eval,
//! `batch` JSONL streaming, opt-in stdio MCP server & loopback-only `serve` CLI surface.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::{Args, Subcommand};
use medscale_contracts::clinical_privacy_v4::{
    ClinicalV4AnalyzeRequest, PrivacyV4DeidentifyBatchRequest, PrivacyV4DeidentifyRequest,
};
use medscale_contracts::envelopes::AuthorityError;
use medscale_contracts::intelligence_interop_v4::{
    AgentV4GovernRequest, DicomV4DeidentifyRequest, EvalV4RunRequest, InteropV4ProcessRequest,
    McpV4PolicyCheckRequest, MultimodalV4ProcessRequest, SkillsV4Request,
};
use medscale_core::CliSession;
use medscale_core::compute_supervisor::CancelHandle;
use medscale_core::python_bridge::{
    PythonBridgeError, PythonWorkerClient, PythonWorkerOp, discover_python_worker_config,
};
use serde_json::{Value, json};

use super::{fail_json, print_json_or_debug};

fn cli_fail(err: &AuthorityError, json: bool) -> anyhow::Error {
    let message = match err {
        AuthorityError::InvalidArgument { message } => message.clone(),
        other => format!("{other:?}"),
    };
    let code = match err {
        AuthorityError::InvalidArgument { .. } => "invalid",
        AuthorityError::Unauthorized
        | AuthorityError::SessionDenied
        | AuthorityError::SessionRequired => "denied",
        _ => "internal",
    };
    fail_json(code, message, json)
}

fn read_text_or_file(
    text: Option<String>,
    file: Option<PathBuf>,
    json: bool,
) -> anyhow::Result<String> {
    match (text, file) {
        (Some(t), None) => Ok(t),
        (None, Some(p)) => std::fs::read_to_string(&p)
            .map_err(|e| fail_json("invalid", format!("cannot read file: {}", e.kind()), json)),
        _ => Err(fail_json(
            "invalid",
            "provide exactly one of --text or --file".to_owned(),
            json,
        )),
    }
}

fn read_json_file(path: &PathBuf, label: &str, json: bool) -> anyhow::Result<Value> {
    let raw = std::fs::read_to_string(path).map_err(|e| {
        fail_json(
            "invalid",
            format!("cannot read {label}: {}", e.kind()),
            json,
        )
    })?;
    serde_json::from_str(&raw)
        .map_err(|e| fail_json("invalid", format!("invalid {label} JSON: {e}"), json))
}

fn encode_b64(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        out.push(TBL[b0 >> 2] as char);
        out.push(TBL[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        if chunk.len() > 1 {
            out.push(TBL[((b1 & 0x0F) << 2) | (b2 >> 6)] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TBL[b2 & 0x3F] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[derive(Debug, Subcommand)]
pub enum MultimodalCmd {
    /// Extract, scrub & verify metadata residuals for HTML/MD/RTF/EML/CSV/ChatLog/OOXML/PDF/PNG/JPEG/WAV/MP3/EDF/HL7-aECG/WFDB.
    Process {
        #[arg(long)]
        format: String,
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        policy: Option<String>,
        #[arg(long, default_value_t = false)]
        no_scrub: bool,
        #[arg(long)]
        json: bool,
    },
    /// Inspect an archive member manifest JSON file for traversal/bomb violations.
    CheckArchive {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum DicomCmd {
    /// Native DICOM Part 10 + PS3.15 tag scrub, Safe Private creator retention, 2.25.<u128> UID remap, SR redaction & pixel blackout.
    Deidentify {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        secret: Option<String>,
        #[arg(long, default_value_t = 0)]
        date_shift_days: i64,
        #[arg(long)]
        retain_safe_private: Vec<String>,
        #[arg(long)]
        policy: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum InteropCmd {
    /// Run a Wave 3/4 interop pipeline (`fhir_deidentify`, `fhir_r5_deidentify`, `fhir_bulk_ndjson`, `fhir_integrity`, `smart_audit`, `hl7v2_redact`, `cda_redact`, `x12_redact`, `omop_project`, `dhis2_project`, `openehr_scrub`, `bridge_check`).
    Run {
        #[arg(long)]
        operation: String,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        text: Option<String>,
        #[arg(long, default_value_t = 0)]
        date_shift_days: i64,
        #[arg(long)]
        workflow_id: Option<String>,
        #[arg(long)]
        required_scope: Vec<String>,
        #[arg(long)]
        declared_scope: Vec<String>,
        #[arg(long)]
        bridge: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
#[allow(clippy::enum_variant_names)]
pub enum EvalCmd {
    /// Check whether a credentialed DUA dataset path sits safely outside the repository root.
    DuaCheck {
        #[arg(long)]
        dataset: String,
        #[arg(long)]
        path: String,
        #[arg(long, default_value_t = false)]
        network_fetch: bool,
        #[arg(long)]
        json: bool,
    },
    /// Check restricted terminology license boundary (rejects SNOMED/CPT/full UMLS/LOINC bundles).
    TerminologyCheck {
        #[arg(long)]
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Compute train/eval overlap leakage count over a JSON `{ "train": [...], "eval": [...] }` file.
    LeakageCheck {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Args)]
pub struct BatchArgs {
    /// JSONL file path (`-` for stdin), each object containing `text` (and optional `policy`).
    #[arg(long, default_value = "-")]
    pub input: String,
    #[arg(long, default_value = "hipaa_safe_harbor")]
    pub policy: String,
    #[arg(long, default_value_t = 1000)]
    pub max_lines: usize,
}

#[derive(Debug, Args)]
pub struct McpArgs {
    #[arg(long, default_value_t = false)]
    pub list_tools: bool,
    #[arg(long)]
    pub check_endpoint: Option<String>,
    #[arg(long)]
    pub resolved_ip: Vec<String>,
    #[arg(long, default_value_t = false)]
    pub allow_loopback: bool,
    #[arg(long, default_value_t = false)]
    pub stdio: bool,
    #[arg(long, default_value_t = 64)]
    pub max_requests: usize,
    /// Opt-in synthetic test harness flag enabling stdio `consent/issue` (disabled by default).
    #[arg(long, default_value_t = false)]
    pub allow_stdio_consent_issue: bool,
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct ServeArgs {
    /// Default loopback IP (`127.0.0.1:<port>` or `[::1]:<port>`); non-loopback requires `--allow-non-loopback` + `--auth-token` (>=16 chars).
    #[arg(long, default_value = "127.0.0.1:0")]
    pub bind: String,
    /// Number of HTTP requests to serve before exiting (`0` runs persistently).
    #[arg(long, default_value_t = 1)]
    pub max_requests: usize,
    /// Optional Bearer authentication token required on API routes.
    #[arg(long)]
    pub auth_token: Option<String>,
    /// Environment variable holding a Bearer authentication token (preferred over CLI argv).
    #[arg(long)]
    pub auth_token_env: Option<String>,
    /// Opt-in allowance for non-loopback bind addresses (only accepted alongside a >=16 char token).
    #[arg(long, default_value_t = false)]
    pub allow_non_loopback: bool,
    /// Opt-in allowance for `POST /v1/agent/govern` (`operation=issue_token`) without `--auth-token` (synthetic/test harnesses only).
    #[arg(long, default_value_t = false)]
    pub allow_serve_token_issue: bool,
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Subcommand)]
pub enum SkillsCmd {
    /// List curated Skill Packs from `packs/manifest.json` along with total skill count.
    Packs {
        #[arg(long)]
        skills_root: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// List validated `SKILL.md` skills (all 75 local skills; filter optionally by `--pack`).
    List {
        #[arg(long)]
        skills_root: Option<String>,
        #[arg(long)]
        pack: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect metadata, SHA-256 digest, headings, and markdown body of a skill.
    Inspect {
        #[arg(long)]
        slug: String,
        #[arg(long)]
        skills_root: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Verify a skill on disk and run its deterministic MedScale pipeline.
    Run {
        #[arg(long)]
        slug: String,
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        policy: Option<String>,
        #[arg(long)]
        skills_root: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum PythonWorkerCmd {
    /// Ping the offline supervised Python worker.
    Ping {
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect offline Python worker module inventory and supported operations.
    Capabilities {
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run offline safety-sweep de-identification in the supervised Python worker.
    Deidentify {
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run clinical section, negation-scope, and sig analysis in the supervised Python worker.
    Analyze {
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        sig: Option<String>,
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Normalize or convert a clinical measurement using the Python UCUM reference engine.
    Ucum {
        #[arg(long)]
        value: f64,
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Reconcile medication mentions using the Python `med_reconciliation` engine.
    Reconcile {
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        mentions_json: Option<String>,
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Extract specialty profile (`radiology` | `pathology` | `discharge`) in the supervised Python worker.
    Extract {
        #[arg(long)]
        specialty: String,
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        python_exe: Option<PathBuf>,
        #[arg(long)]
        src_root: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

pub fn run_skills(cmd: SkillsCmd) -> anyhow::Result<()> {
    let mut session =
        CliSession::connect_wave3_studio("ephemeral-skills").map_err(|e| cli_fail(&e, false))?;
    match cmd {
        SkillsCmd::Packs { skills_root, json } => {
            let resp = session
                .skills_v4_execute(SkillsV4Request {
                    operation: "list_packs".to_owned(),
                    skills_root,
                    ..SkillsV4Request::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            print_json_or_debug(&resp, json)
        }
        SkillsCmd::List {
            skills_root,
            pack,
            json,
        } => {
            let resp = session
                .skills_v4_execute(SkillsV4Request {
                    operation: "list_skills".to_owned(),
                    skills_root,
                    pack,
                    ..SkillsV4Request::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            print_json_or_debug(&resp, json)
        }
        SkillsCmd::Inspect {
            slug,
            skills_root,
            json,
        } => {
            let resp = session
                .skills_v4_execute(SkillsV4Request {
                    operation: "inspect_skill".to_owned(),
                    skills_root,
                    slug: Some(slug),
                    ..SkillsV4Request::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            print_json_or_debug(&resp, json)
        }
        SkillsCmd::Run {
            slug,
            text,
            policy,
            skills_root,
            json,
        } => {
            let resp = session
                .skills_v4_execute(SkillsV4Request {
                    operation: "execute_skill".to_owned(),
                    skills_root,
                    slug: Some(slug),
                    text,
                    policy_name: policy,
                    ..SkillsV4Request::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            print_json_or_debug(&resp, json)
        }
    }
}

fn python_bridge_fail(err: &PythonBridgeError, json: bool) -> anyhow::Error {
    let code = match err {
        PythonBridgeError::NotConfigured(_) => "unavailable",
        PythonBridgeError::Cancelled => "cancelled",
        PythonBridgeError::TimedOut => "timed_out",
        PythonBridgeError::InvalidPythonExe(_)
        | PythonBridgeError::InvalidPackageRoot(_)
        | PythonBridgeError::RequestTooLarge(_) => "invalid",
        _ => "internal",
    };
    fail_json(code, err.to_string(), json)
}

pub fn run_python_worker(cmd: PythonWorkerCmd) -> anyhow::Result<()> {
    let cancel = CancelHandle::new();
    let run_op = |python_exe: Option<PathBuf>,
                  src_root: Option<PathBuf>,
                  op: PythonWorkerOp,
                  json_out: bool| {
        let cfg = discover_python_worker_config(python_exe, src_root);
        let client = PythonWorkerClient::new(cfg);
        let resp = client
            .execute(&op, &cancel)
            .map_err(|e| python_bridge_fail(&e, json_out))?;
        print_json_or_debug(&resp, json_out)
    };
    match cmd {
        PythonWorkerCmd::Ping {
            python_exe,
            src_root,
            json,
        } => run_op(python_exe, src_root, PythonWorkerOp::Ping, json),
        PythonWorkerCmd::Capabilities {
            python_exe,
            src_root,
            json,
        } => run_op(python_exe, src_root, PythonWorkerOp::Capabilities, json),
        PythonWorkerCmd::Deidentify {
            text,
            file,
            python_exe,
            src_root,
            json,
        } => {
            let content = read_text_or_file(text, file, json)?;
            run_op(
                python_exe,
                src_root,
                PythonWorkerOp::Deidentify { text: content },
                json,
            )
        }
        PythonWorkerCmd::Analyze {
            text,
            file,
            sig,
            python_exe,
            src_root,
            json,
        } => {
            let content = read_text_or_file(text, file, json)?;
            run_op(
                python_exe,
                src_root,
                PythonWorkerOp::ClinicalAnalyze { text: content, sig },
                json,
            )
        }
        PythonWorkerCmd::Ucum {
            value,
            from,
            to,
            python_exe,
            src_root,
            json,
        } => run_op(
            python_exe,
            src_root,
            PythonWorkerOp::UcumNormalize {
                value: json!(value),
                from_unit: from,
                to_unit: to,
            },
            json,
        ),
        PythonWorkerCmd::Reconcile {
            file,
            mentions_json,
            python_exe,
            src_root,
            json,
        } => {
            let mentions: Value = match (file, mentions_json) {
                (Some(p), None) => read_json_file(&p, "mentions", json)?,
                (None, Some(raw)) => serde_json::from_str(&raw).map_err(|e| {
                    fail_json("invalid", format!("invalid mentions JSON: {e}"), json)
                })?,
                _ => {
                    return Err(fail_json(
                        "invalid",
                        "provide exactly one of --file or --mentions-json".to_owned(),
                        json,
                    ));
                }
            };
            run_op(
                python_exe,
                src_root,
                PythonWorkerOp::MedReconcile { mentions },
                json,
            )
        }
        PythonWorkerCmd::Extract {
            specialty,
            text,
            file,
            python_exe,
            src_root,
            json,
        } => {
            let content = read_text_or_file(text, file, json)?;
            run_op(
                python_exe,
                src_root,
                PythonWorkerOp::SpecialtyExtract {
                    specialty,
                    text: content,
                },
                json,
            )
        }
    }
}

pub fn run_multimodal(cmd: MultimodalCmd) -> anyhow::Result<()> {
    let mut session = CliSession::connect_wave3_studio("ephemeral-multimodal")
        .map_err(|e| cli_fail(&e, false))?;
    match cmd {
        MultimodalCmd::Process {
            format,
            text,
            file,
            policy,
            no_scrub,
            json,
        } => {
            let binary_fmts = [
                "ooxml_zip",
                "docx",
                "xlsx",
                "pptx",
                "epub",
                "pdf",
                "png",
                "jpeg",
                "wav",
                "mp3",
                "edf",
                "msg",
            ];
            let is_bin = binary_fmts.contains(&format.to_ascii_lowercase().as_str());
            let (raw_text, b64) = if is_bin {
                let path = file.ok_or_else(|| {
                    fail_json("invalid", "binary format requires --file".to_owned(), json)
                })?;
                let bytes = std::fs::read(&path).map_err(|e| {
                    fail_json("invalid", format!("cannot read file: {}", e.kind()), json)
                })?;
                (None, Some(encode_b64(&bytes)))
            } else {
                (Some(read_text_or_file(text, file, json)?), None)
            };
            let resp = session
                .multimodal_v4_process(MultimodalV4ProcessRequest {
                    format,
                    text: raw_text,
                    base64_payload: b64,
                    archive_members: Vec::new(),
                    scrub: !no_scrub,
                    policy_name: policy,
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!(
                "format={} status={} sha256={}",
                resp.format, resp.status, resp.output_sha256
            );
            println!("{}", resp.scrubbed_text);
            Ok(())
        }
        MultimodalCmd::CheckArchive { file, json } => {
            let val = read_json_file(&file, "archive members", json)?;
            let members = serde_json::from_value(val).map_err(|e| {
                fail_json(
                    "invalid",
                    format!("invalid archive members array: {e}"),
                    json,
                )
            })?;
            let resp = session
                .multimodal_v4_process(MultimodalV4ProcessRequest {
                    format: "archive_meta".to_owned(),
                    archive_members: members,
                    ..MultimodalV4ProcessRequest::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!(
                "archive_status={} reasons={:?}",
                resp.status, resp.removed_segments
            );
            Ok(())
        }
    }
}

pub fn run_dicom(cmd: DicomCmd) -> anyhow::Result<()> {
    let mut session =
        CliSession::connect_wave3_studio("ephemeral-dicom").map_err(|e| cli_fail(&e, false))?;
    match cmd {
        DicomCmd::Deidentify {
            file,
            secret,
            date_shift_days,
            retain_safe_private,
            policy,
            json,
        } => {
            let bytes = std::fs::read(&file).map_err(|e| {
                fail_json("invalid", format!("cannot read DICOM: {}", e.kind()), json)
            })?;
            let resp = session
                .dicom_v4_deidentify(DicomV4DeidentifyRequest {
                    base64_payload: encode_b64(&bytes),
                    uid_hmac_secret: secret,
                    date_shift_days,
                    blackout_rects: Vec::new(),
                    retain_safe_private_creators: retain_safe_private,
                    policy_name: policy,
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!(
                "transfer_syntax={} residual_clean={} uids_remapped={} sr_scrubbed={}",
                resp.transfer_syntax_uid,
                resp.residual_clean,
                resp.uids_remapped,
                resp.sr_items_scrubbed
            );
            Ok(())
        }
    }
}

pub fn run_interop(cmd: InteropCmd) -> anyhow::Result<()> {
    let mut session =
        CliSession::connect_wave3_studio("ephemeral-interop").map_err(|e| cli_fail(&e, false))?;
    match cmd {
        InteropCmd::Run {
            operation,
            file,
            text,
            date_shift_days,
            workflow_id,
            required_scope,
            declared_scope,
            bridge,
            json,
        } => {
            let mut payload = Value::Null;
            let mut raw_text = text;
            if let Some(p) = file {
                let content = std::fs::read_to_string(&p).map_err(|e| {
                    fail_json("invalid", format!("cannot read input: {}", e.kind()), json)
                })?;
                if content.trim_start().starts_with('{') {
                    payload = serde_json::from_str(&content)
                        .map_err(|e| fail_json("invalid", format!("invalid JSON: {e}"), json))?;
                } else {
                    raw_text = Some(content);
                }
            }
            let resp = session
                .interop_v4_process(InteropV4ProcessRequest {
                    operation,
                    payload,
                    raw_text,
                    date_shift_days,
                    reference_year: Some(2026),
                    workflow_id,
                    required_scopes: required_scope,
                    declared_scopes: declared_scope,
                    bridge_name: bridge,
                    policy_name: None,
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!(
                "operation={} status={} redactions={}",
                resp.operation, resp.status, resp.redaction_count
            );
            Ok(())
        }
    }
}

pub fn run_eval(cmd: EvalCmd) -> anyhow::Result<()> {
    let mut session =
        CliSession::connect_wave3_studio("ephemeral-eval").map_err(|e| cli_fail(&e, false))?;
    match cmd {
        EvalCmd::DuaCheck {
            dataset,
            path,
            network_fetch,
            json,
        } => {
            let resp = session
                .eval_v4_run(EvalV4RunRequest {
                    operation: "dua_path_guard".to_owned(),
                    dataset_name: Some(dataset),
                    dataset_path: Some(path),
                    network_fetch,
                    ..EvalV4RunRequest::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!("passed={} result={}", resp.passed, resp.result);
            Ok(())
        }
        EvalCmd::TerminologyCheck { name, json } => {
            let resp = session
                .eval_v4_run(EvalV4RunRequest {
                    operation: "terminology_guard".to_owned(),
                    terminology_name: Some(name),
                    ..EvalV4RunRequest::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!("passed={} result={}", resp.passed, resp.result);
            Ok(())
        }
        EvalCmd::LeakageCheck { file, json } => {
            let val = read_json_file(&file, "leakage input", json)?;
            let train_texts = val
                .get("train")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let eval_texts = val
                .get("eval")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let resp = session
                .eval_v4_run(EvalV4RunRequest {
                    operation: "leakage_check".to_owned(),
                    train_texts,
                    eval_texts,
                    ..EvalV4RunRequest::default()
                })
                .map_err(|e| cli_fail(&e, json))?;
            if json {
                return print_json_or_debug(&resp, true);
            }
            println!("passed={} result={}", resp.passed, resp.result);
            Ok(())
        }
    }
}

pub fn run_batch(args: BatchArgs) -> anyhow::Result<()> {
    let mut session =
        CliSession::connect_wave2_studio("ephemeral-batch").map_err(|e| cli_fail(&e, true))?;
    let reader: Box<dyn BufRead> = if args.input == "-" {
        Box::new(BufReader::new(std::io::stdin()))
    } else {
        let f = std::fs::File::open(&args.input).map_err(|e| {
            fail_json(
                "invalid",
                format!("cannot open batch input: {}", e.kind()),
                true,
            )
        })?;
        Box::new(BufReader::new(f))
    };
    let mut stdout = std::io::stdout().lock();
    let mut chunk: Vec<PrivacyV4DeidentifyRequest> = Vec::with_capacity(256);
    let mut flush_chunk = |items: &mut Vec<PrivacyV4DeidentifyRequest>| -> anyhow::Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        let batch = std::mem::take(items);
        let resp = session
            .privacy_v4_deidentify_batch(PrivacyV4DeidentifyBatchRequest { items: batch })
            .map_err(|e| cli_fail(&e, true))?;
        for res in resp.results {
            let out_row = json!({
                "redacted_text": res.redacted_text,
                "policy_name": res.policy_name,
                "base_direction": res.base_direction,
                "span_count": res.detected_spans.len(),
                "receipt_sha256": res.receipt.receipt_sha256,
                "receipt_verified": res.receipt_verified,
            });
            writeln!(stdout, "{}", serde_json::to_string(&out_row)?)?;
        }
        Ok(())
    };
    for (idx, line) in reader.lines().take(args.max_lines).enumerate() {
        let raw = line.map_err(|e| fail_json("invalid", e.to_string(), true))?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let item: Value = serde_json::from_str(trimmed)
            .map_err(|e| fail_json("invalid", format!("line {idx}: invalid JSON: {e}"), true))?;
        let text = item
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let policy = item
            .get("policy")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| args.policy.clone());
        chunk.push(PrivacyV4DeidentifyRequest {
            text,
            policy_name: Some(policy),
            calendar: None,
            date_shift_days: None,
            patient_key: None,
            shift_secret: None,
            max_shift_days: None,
            rtl_isolate: false,
            clinical_protect: true,
            safety_sweep: true,
        });
        if chunk.len() >= 256 {
            flush_chunk(&mut chunk)?;
        }
    }
    flush_chunk(&mut chunk)?;
    stdout.flush()?;
    Ok(())
}

fn privacy_req_from_json(val: &Value) -> PrivacyV4DeidentifyRequest {
    PrivacyV4DeidentifyRequest {
        text: val
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        policy_name: val
            .get("policy_name")
            .or_else(|| val.get("policy"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        calendar: val
            .get("calendar")
            .and_then(Value::as_str)
            .map(str::to_owned),
        date_shift_days: val.get("date_shift_days").and_then(Value::as_i64),
        patient_key: val
            .get("patient_key")
            .and_then(Value::as_str)
            .map(str::to_owned),
        shift_secret: val
            .get("shift_secret")
            .and_then(Value::as_str)
            .map(str::to_owned),
        max_shift_days: val.get("max_shift_days").and_then(Value::as_i64),
        rtl_isolate: val
            .get("rtl_isolate")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        clinical_protect: val
            .get("clinical_protect")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        safety_sweep: val
            .get("safety_sweep")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    }
}

pub fn run_mcp(args: McpArgs) -> anyhow::Result<()> {
    let mut session =
        CliSession::connect_wave3_studio("ephemeral-mcp").map_err(|e| cli_fail(&e, args.json))?;
    if args.list_tools {
        let resp = session
            .mcp_v4_policy_check(McpV4PolicyCheckRequest {
                operation: "list_tools".to_owned(),
                ..McpV4PolicyCheckRequest::default()
            })
            .map_err(|e| cli_fail(&e, args.json))?;
        return print_json_or_debug(&resp.result, args.json);
    }
    if let Some(url) = args.check_endpoint {
        let resp = session
            .mcp_v4_policy_check(McpV4PolicyCheckRequest {
                operation: "validate_endpoint".to_owned(),
                endpoint: Some(url),
                resolved_ips: args.resolved_ip,
                allow_loopback: args.allow_loopback,
                ..McpV4PolicyCheckRequest::default()
            })
            .map_err(|e| cli_fail(&e, args.json))?;
        return print_json_or_debug(&resp, args.json);
    }

    fn dispatch_mcp_tool(session: &mut CliSession, name: &str, args: &Value) -> Value {
        match name {
            "medscale.privacy.deidentify" | "medscale.privacy.cascade_route" => {
                match session.privacy_v4_deidentify(privacy_req_from_json(args)) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.clinical.analyze"
            | "medscale.clinical.ground_term"
            | "medscale.clinical.verify_output"
            | "medscale.clinical.compile_cohort" => {
                let text = args
                    .get("text")
                    .or_else(|| args.get("term"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let specialty = args
                    .get("specialty")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let claims: Vec<medscale_contracts::clinical_privacy_v4::ClaimDto> = args
                    .get("claims")
                    .cloned()
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
                match session.clinical_v4_analyze(ClinicalV4AnalyzeRequest {
                    text,
                    specialty,
                    claims,
                    ..ClinicalV4AnalyzeRequest::default()
                }) {
                    Ok(r) => json!({"tool": name, "analysis": r}),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.multimodal.inspect" => {
                let req = MultimodalV4ProcessRequest {
                    format: args
                        .get("format")
                        .and_then(Value::as_str)
                        .unwrap_or("html")
                        .to_owned(),
                    text: args.get("text").and_then(Value::as_str).map(str::to_owned),
                    base64_payload: args
                        .get("base64_payload")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    scrub: args.get("scrub").and_then(Value::as_bool).unwrap_or(true),
                    policy_name: args
                        .get("policy_name")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    archive_members: args
                        .get("archive_members")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok())
                        .unwrap_or_default(),
                };
                match session.multimodal_v4_process(req) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.dicom.inspect" | "medscale.dicom.deidentify" => {
                let req = DicomV4DeidentifyRequest {
                    base64_payload: args
                        .get("base64_payload")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned(),
                    uid_hmac_secret: args
                        .get("uid_hmac_secret")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    date_shift_days: args
                        .get("date_shift_days")
                        .and_then(Value::as_i64)
                        .unwrap_or(0),
                    retain_safe_private_creators: args
                        .get("retain_safe_private_creators")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok())
                        .unwrap_or_default(),
                    policy_name: args
                        .get("policy_name")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    ..DicomV4DeidentifyRequest::default()
                };
                match session.dicom_v4_deidentify(req) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.agent.scan_injection"
            | "medscale.agent.validate_graph"
            | "medscale.agent.workflow_draft" => {
                let op = match name {
                    "medscale.agent.scan_injection" => "scan_injection",
                    "medscale.agent.validate_graph" => "validate_graph",
                    _ => "workflow_snapshot",
                };
                let req = AgentV4GovernRequest {
                    operation: op.to_owned(),
                    text: args.get("text").and_then(Value::as_str).map(str::to_owned),
                    strict: args.get("strict").and_then(Value::as_bool).unwrap_or(true),
                    nodes: args
                        .get("nodes")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default(),
                    workflow_id: args
                        .get("workflow_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    run_id: args
                        .get("run_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    receipt_digest: args
                        .get("receipt_digest")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    cancel: args.get("cancel").and_then(Value::as_bool).unwrap_or(false),
                    ..AgentV4GovernRequest::default()
                };
                match session.agent_v4_govern(req) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.interop.transform" => {
                let req = InteropV4ProcessRequest {
                    operation: args
                        .get("operation")
                        .and_then(Value::as_str)
                        .unwrap_or("fhir_deidentify")
                        .to_owned(),
                    payload: args.get("payload").cloned().unwrap_or(Value::Null),
                    raw_text: args
                        .get("raw_text")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    date_shift_days: args
                        .get("date_shift_days")
                        .and_then(Value::as_i64)
                        .unwrap_or(0),
                    reference_year: args
                        .get("reference_year")
                        .and_then(Value::as_i64)
                        .map(|n| n as i32),
                    workflow_id: args
                        .get("workflow_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    required_scopes: args
                        .get("required_scopes")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok())
                        .unwrap_or_default(),
                    declared_scopes: args
                        .get("declared_scopes")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok())
                        .unwrap_or_default(),
                    ..InteropV4ProcessRequest::default()
                };
                match session.interop_v4_process(req) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.eval.score" | "medscale.eval.fairness" => {
                let default_op = if name == "medscale.eval.fairness" {
                    "subgroup_fairness"
                } else {
                    "score_spans"
                };
                let req = EvalV4RunRequest {
                    operation: args
                        .get("operation")
                        .and_then(Value::as_str)
                        .unwrap_or(default_op)
                        .to_owned(),
                    gold_spans: args
                        .get("gold_spans")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default(),
                    pred_spans: args
                        .get("pred_spans")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default(),
                    metric_scores: args
                        .get("metric_scores")
                        .cloned()
                        .and_then(|v| serde_json::from_value(v).ok())
                        .unwrap_or_default(),
                    resamples: args
                        .get("resamples")
                        .and_then(Value::as_u64)
                        .map(|n| n as usize),
                    seed: args.get("seed").and_then(Value::as_u64),
                    subgroups: args
                        .get("subgroups")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default(),
                    max_gap: args.get("max_gap").and_then(Value::as_f64),
                    ..EvalV4RunRequest::default()
                };
                match session.eval_v4_run(req) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            "medscale.skills.discover" => {
                let req = SkillsV4Request {
                    operation: args
                        .get("operation")
                        .and_then(Value::as_str)
                        .unwrap_or("list_skills")
                        .to_owned(),
                    skills_root: None,
                    pack: args.get("pack").and_then(Value::as_str).map(str::to_owned),
                    slug: args.get("slug").and_then(Value::as_str).map(str::to_owned),
                    text: args.get("text").and_then(Value::as_str).map(str::to_owned),
                    policy_name: args
                        .get("policy_name")
                        .or_else(|| args.get("policy"))
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                };
                match session.skills_v4_execute(req) {
                    Ok(r) => json!(r),
                    Err(e) => json!({"error": {"code": "invalid", "message": format!("{e:?}")}}),
                }
            }
            other => {
                json!({"error": {"code": "unknown_tool", "message": format!("unknown MCP tool `{other}`")}})
            }
        }
    }

    if args.stdio {
        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout().lock();
        let list_resp = session
            .mcp_v4_policy_check(McpV4PolicyCheckRequest {
                operation: "list_tools".to_owned(),
                ..McpV4PolicyCheckRequest::default()
            })
            .map_err(|e| cli_fail(&e, true))?;
        let tools_map: BTreeMap<String, bool> = list_resp
            .result
            .get("tools")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| {
                        let name = t.get("name")?.as_str()?.to_owned();
                        let gated = t.get("requires_consent_receipt")?.as_bool()?;
                        Some((name, gated))
                    })
                    .collect()
            })
            .unwrap_or_default();

        const MAX_MCP_FRAME_BYTES: usize = 4 * 1024 * 1024;
        enum McpLineError {
            TooLarge(usize),
            InvalidUtf8,
        }

        fn read_bounded_mcp_line<R: std::io::BufRead>(
            reader: &mut R,
            max_bytes: usize,
        ) -> std::io::Result<Option<Result<String, McpLineError>>> {
            let mut buf = Vec::new();
            let mut total = 0usize;
            let mut overflow = false;
            loop {
                let chunk = reader.fill_buf()?;
                if chunk.is_empty() {
                    if total == 0 {
                        return Ok(None);
                    }
                    break;
                }
                let newline_pos = chunk.iter().position(|&b| b == b'\n');
                let take_len = newline_pos.map_or(chunk.len(), |i| i + 1);
                total = total.saturating_add(take_len);
                if !overflow {
                    let trimmed = chunk[..take_len]
                        .strip_suffix(b"\n")
                        .unwrap_or(&chunk[..take_len]);
                    if buf.len().saturating_add(trimmed.len()) > max_bytes.saturating_add(1) {
                        overflow = true;
                        buf.clear();
                    } else {
                        buf.extend_from_slice(trimmed);
                    }
                }
                reader.consume(take_len);
                if newline_pos.is_some() {
                    break;
                }
            }
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
            if buf.len() > max_bytes {
                overflow = true;
                buf.clear();
            }
            if overflow {
                Ok(Some(Err(McpLineError::TooLarge(total))))
            } else {
                match String::from_utf8(buf) {
                    Ok(s) => Ok(Some(Ok(s))),
                    Err(_) => Ok(Some(Err(McpLineError::InvalidUtf8))),
                }
            }
        }

        let mut stdin_reader = std::io::BufReader::new(stdin.lock());
        for _ in 0..args.max_requests {
            let line = match read_bounded_mcp_line(&mut stdin_reader, MAX_MCP_FRAME_BYTES)? {
                None => break,
                Some(Err(McpLineError::TooLarge(total))) => {
                    let err_reply = json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": {
                            "code": -32600,
                            "message": format!("request frame of {total} bytes exceeds {MAX_MCP_FRAME_BYTES} byte limit")
                        }
                    });
                    writeln!(stdout, "{err_reply}")?;
                    stdout.flush()?;
                    continue;
                }
                Some(Err(McpLineError::InvalidUtf8)) => {
                    let err_reply = json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": {
                            "code": -32700,
                            "message": "parse error: request frame is not valid UTF-8"
                        }
                    });
                    writeln!(stdout, "{err_reply}")?;
                    stdout.flush()?;
                    continue;
                }
                Some(Ok(line)) => line,
            };
            if line.trim().is_empty() {
                continue;
            }
            let req: Value = match serde_json::from_str(&line) {
                Ok(val) => val,
                Err(_) => {
                    let err_reply = json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": {"code": -32700, "message": "parse error: invalid JSON"}
                    });
                    writeln!(stdout, "{err_reply}")?;
                    stdout.flush()?;
                    continue;
                }
            };
            let id = req.get("id").cloned().unwrap_or(Value::Null);
            let method = req.get("method").and_then(Value::as_str).unwrap_or("");
            let reply = match method {
                "initialize" => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {"protocolVersion": "2025-03-26", "serverInfo": {"name": "medscale-mcp", "version": env!("CARGO_PKG_VERSION")}}
                }),
                "tools/list" => json!({"jsonrpc": "2.0", "id": id, "result": list_resp.result}),
                "consent/issue" => {
                    if !args.allow_stdio_consent_issue {
                        json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": {
                                "code": -32001,
                                "message": "consent/issue over stdio is disabled by default; pass --allow-stdio-consent-issue for synthetic/test harnesses"
                            }
                        })
                    } else {
                        let params = req.get("params").cloned().unwrap_or(Value::Null);
                        let tool = params
                            .get("tool")
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
                        let client = params
                            .get("client")
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        match session.mcp_v4_policy_check(McpV4PolicyCheckRequest {
                            operation: "issue_consent".to_owned(),
                            client,
                            tool,
                            arguments,
                            ..McpV4PolicyCheckRequest::default()
                        }) {
                            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r.result}),
                            Err(e) => {
                                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32602, "message": format!("{e:?}")}})
                            }
                        }
                    }
                }
                "tools/call" => {
                    let params = req.get("params").cloned().unwrap_or(Value::Null);
                    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
                    let Some(&requires_consent) = tools_map.get(name) else {
                        let err_reply = json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": {"code": -32602, "message": format!("unknown MCP tool `{name}`")}
                        });
                        writeln!(stdout, "{err_reply}")?;
                        stdout.flush()?;
                        continue;
                    };
                    let mut receipt_opt = params
                        .get("_meta")
                        .and_then(|m| m.get("consent_receipt"))
                        .cloned();
                    let clean_args = if receipt_opt.is_none()
                        && let Some(obj) = arguments.as_object()
                        && let Some(rcpt) = obj.get("consent_receipt")
                    {
                        receipt_opt = Some(rcpt.clone());
                        let mut stripped = obj.clone();
                        stripped.remove("consent_receipt");
                        Value::Object(stripped)
                    } else {
                        arguments
                    };
                    if requires_consent {
                        let Some(rcpt) = receipt_opt else {
                            let err_reply = json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "error": {"code": -32001, "message": format!("consent_receipt required for tool `{name}`")}
                            });
                            writeln!(stdout, "{err_reply}")?;
                            stdout.flush()?;
                            continue;
                        };
                        let check = session.mcp_v4_policy_check(McpV4PolicyCheckRequest {
                            operation: "verify_consent".to_owned(),
                            tool: Some(name.to_owned()),
                            arguments: clean_args.clone(),
                            receipt: Some(rcpt),
                            ..McpV4PolicyCheckRequest::default()
                        });
                        match check {
                            Ok(r) if r.allowed => {}
                            Ok(r) => {
                                let err_reply = json!({
                                    "jsonrpc": "2.0",
                                    "id": id,
                                    "error": {"code": -32001, "message": "consent verification denied", "data": r.result}
                                });
                                writeln!(stdout, "{err_reply}")?;
                                stdout.flush()?;
                                continue;
                            }
                            Err(e) => {
                                let err_reply = json!({
                                    "jsonrpc": "2.0",
                                    "id": id,
                                    "error": {"code": -32001, "message": format!("{e:?}")}
                                });
                                writeln!(stdout, "{err_reply}")?;
                                stdout.flush()?;
                                continue;
                            }
                        }
                    }
                    let out = dispatch_mcp_tool(&mut session, name, &clean_args);
                    json!({"jsonrpc": "2.0", "id": id, "result": out})
                }
                other => {
                    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("unsupported method {other}")}})
                }
            };
            writeln!(stdout, "{reply}")?;
            stdout.flush()?;
        }
        stdout.flush()?;
    }
    Ok(())
}

const MAX_HTTP_HEADER_BYTES: usize = 16 * 1024;
const MAX_HTTP_BODY_BYTES: usize = 64 * 1024;

fn error_envelope(code: &str, message: impl Into<String>) -> Value {
    json!({
        "error": {
            "code": code,
            "message": message.into(),
            "details": Value::Null,
        }
    })
}

fn constant_time_bearer_ok(header_val: &str, expected: &str) -> bool {
    let trimmed = header_val.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() < 7 || !bytes[..7].eq_ignore_ascii_case(b"bearer ") {
        return false;
    }
    let provided = trimmed[7..].trim();
    let a = provided.as_bytes();
    let b = expected.as_bytes();
    let n = a.len().max(b.len());
    let len_xor = a.len() ^ b.len();
    let mut diff: u8 = ((len_xor & 0xff) as u8) | (((len_xor >> 8) & 0xff) as u8);
    for i in 0..n {
        let x = if i < a.len() { a[i] } else { 0 };
        let y = if i < b.len() { b[i] } else { 0 };
        diff |= x ^ y;
    }
    diff == 0
}

fn is_valid_token_secret(tok: &str) -> bool {
    if tok.len() < 16 || tok.chars().count() < 16 {
        return false;
    }
    if tok.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let distinct: std::collections::BTreeSet<u8> = tok.bytes().collect();
    distinct.len() >= 4
}

fn is_sha256_prefixed_hex(s: &str) -> bool {
    s.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

fn canonical_ascii_json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => {
            let mut out = String::with_capacity(s.len() + 2);
            out.push('"');
            for ch in s.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\u{08}' => out.push_str("\\b"),
                    '\u{0C}' => out.push_str("\\f"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 || (c as u32) >= 0x7f => {
                        let mut buf = [0u16; 2];
                        for unit in c.encode_utf16(&mut buf) {
                            out.push_str(&format!("\\u{unit:04x}"));
                        }
                    }
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        }
        Value::Array(arr) => {
            let parts: Vec<String> = arr.iter().map(canonical_ascii_json).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    let k_json = canonical_ascii_json(&Value::String(k.clone()));
                    let v_json = canonical_ascii_json(&map[k]);
                    format!("{k_json}:{v_json}")
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

struct ParsedHttp {
    method: String,
    path: String,
    version: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

fn read_http_request(
    stream: &mut std::net::TcpStream,
    carry: &mut Vec<u8>,
    stop: &std::sync::atomic::AtomicBool,
) -> Result<Option<ParsedHttp>, (u16, Value)> {
    let mut raw = std::mem::take(carry);
    let mut chunk = [0u8; 4096];
    let idle_started = Instant::now();
    let mut req_deadline: Option<Instant> =
        (!raw.is_empty()).then(|| Instant::now() + Duration::from_secs(5));
    let mut search_from = 0usize;
    let header_end = loop {
        if let Some(rel) = raw[search_from..].windows(4).position(|w| w == b"\r\n\r\n") {
            let pos = search_from + rel;
            if pos > MAX_HTTP_HEADER_BYTES {
                return Err((
                    431,
                    error_envelope("headers_too_large", "request headers exceed 16384 bytes"),
                ));
            }
            break pos;
        }
        search_from = raw.len().saturating_sub(3);
        if raw.len() > MAX_HTTP_HEADER_BYTES {
            return Err((
                431,
                error_envelope("headers_too_large", "request headers exceed 16384 bytes"),
            ));
        }
        match stream.read(&mut chunk) {
            Ok(0) => {
                if raw.is_empty() {
                    return Ok(None);
                }
                return Err((400, error_envelope("bad_request", "truncated HTTP request")));
            }
            Ok(n) => {
                if req_deadline.is_none() {
                    req_deadline = Some(Instant::now() + Duration::from_secs(5));
                }
                raw.extend_from_slice(&chunk[..n]);
            }
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                if stop.load(std::sync::atomic::Ordering::Acquire) && raw.is_empty() {
                    return Ok(None);
                }
                if let Some(dl) = req_deadline {
                    if Instant::now() >= dl {
                        return Err((
                            408,
                            error_envelope("request_timeout", "HTTP request timed out"),
                        ));
                    }
                } else if idle_started.elapsed() >= Duration::from_secs(5) {
                    return Ok(None);
                }
            }
            Err(_) => {
                return Err((400, error_envelope("bad_request", "socket read failed")));
            }
        }
    };
    let head_str = std::str::from_utf8(&raw[..header_end]).map_err(|_| {
        (
            400,
            error_envelope("bad_request", "invalid UTF-8 in HTTP headers"),
        )
    })?;
    let mut lines = head_str.split("\r\n");
    let first_line = lines
        .next()
        .ok_or_else(|| (400, error_envelope("bad_request", "missing request line")))?;
    if first_line.contains('\n') || first_line.contains('\r') {
        return Err((400, error_envelope("bad_request", "malformed request line")));
    }
    let first_parts: Vec<&str> = first_line.split(' ').collect();
    if first_parts.len() != 3 {
        return Err((
            400,
            error_envelope(
                "bad_request",
                "request line must have method, target, and version",
            ),
        ));
    }
    let method = first_parts[0];
    let raw_target = first_parts[1];
    let version = first_parts[2];
    if method.is_empty()
        || !method.bytes().all(|b| b.is_ascii_uppercase())
        || raw_target.is_empty()
        || raw_target.bytes().any(|b| b <= 0x20 || b == 0x7f)
        || !(version == "HTTP/1.1" || version == "HTTP/1.0")
    {
        return Err((
            400,
            error_envelope("bad_request", "unsupported HTTP method, target, or version"),
        ));
    }
    let path = raw_target.split('?').next().unwrap_or("/").to_owned();
    let method = method.to_owned();
    let version = version.to_owned();

    let mut headers = BTreeMap::new();
    let mut seen_content_length: Option<usize> = None;
    for line in lines {
        if line.contains('\n') || line.contains('\r') {
            return Err((
                400,
                error_envelope("bad_request", "bare newline in HTTP header"),
            ));
        }
        let Some((k, v)) = line.split_once(':') else {
            return Err((
                400,
                error_envelope("bad_request", "malformed HTTP header line"),
            ));
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim().to_owned();
        if key.is_empty()
            || !key
                .bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
            || val.bytes().any(|b| b == 0 || b == b'\r' || b == b'\n')
        {
            return Err((
                400,
                error_envelope("bad_request", "invalid HTTP header name or value"),
            ));
        }
        if key == "transfer-encoding" {
            return Err((
                400,
                error_envelope(
                    "unsupported_transfer_encoding",
                    "Transfer-Encoding is not supported; send explicit Content-Length",
                ),
            ));
        }
        if key == "content-length" {
            if val.is_empty() || !val.bytes().all(|b| b.is_ascii_digit()) {
                return Err((
                    400,
                    error_envelope("invalid_content_length", "invalid Content-Length header"),
                ));
            }
            let parsed_len = val.parse::<usize>().map_err(|_| {
                (
                    400,
                    error_envelope("invalid_content_length", "invalid Content-Length header"),
                )
            })?;
            if let Some(prev) = seen_content_length
                && prev != parsed_len
            {
                return Err((
                    400,
                    error_envelope(
                        "invalid_content_length",
                        "conflicting Content-Length headers",
                    ),
                ));
            }
            seen_content_length = Some(parsed_len);
        }
        if (key == "authorization" || key == "host") && headers.contains_key(&key) {
            return Err((
                400,
                error_envelope("bad_request", format!("duplicate `{key}` header")),
            ));
        }
        headers.insert(key, val);
    }
    if version == "HTTP/1.1" && !headers.contains_key("host") {
        return Err((
            400,
            error_envelope("bad_request", "HTTP/1.1 request missing Host header"),
        ));
    }
    let content_length = seen_content_length.unwrap_or(0);
    if content_length > MAX_HTTP_BODY_BYTES {
        return Err((
            413,
            error_envelope("payload_too_large", "request body exceeds 65536 bytes"),
        ));
    }
    let body_start = header_end + 4;
    let body_end = body_start.saturating_add(content_length);
    let body_deadline = req_deadline.unwrap_or_else(|| Instant::now() + Duration::from_secs(5));
    while raw.len() < body_end {
        let to_read = (body_end - raw.len()).min(chunk.len());
        match stream.read(&mut chunk[..to_read]) {
            Ok(0) => return Err((400, error_envelope("bad_request", "truncated HTTP body"))),
            Ok(n) => raw.extend_from_slice(&chunk[..n]),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                if Instant::now() >= body_deadline {
                    return Err((
                        408,
                        error_envelope("request_timeout", "incomplete request body timed out"),
                    ));
                }
            }
            Err(_) => {
                return Err((
                    400,
                    error_envelope("bad_request", "incomplete request body"),
                ));
            }
        }
    }
    let body = raw[body_start..body_end].to_vec();
    if raw.len() > body_end {
        *carry = raw[body_end..].to_vec();
    }
    Ok(Some(ParsedHttp {
        method,
        path,
        version,
        headers,
        body,
    }))
}

struct ServeWorkflowState {
    workflow_runs: BTreeMap<String, Value>,
    workflow_run_order: VecDeque<String>,
    issued_tokens: BTreeMap<String, String>,
    issued_tokens_order: VecDeque<String>,
    used_workflow_tokens: BTreeSet<String>,
    used_tokens_order: VecDeque<String>,
    recorded_workflow_receipts: BTreeSet<(String, String, String, String)>,
    recorded_receipts_order: VecDeque<(String, String, String, String)>,
}

impl ServeWorkflowState {
    fn record_workflow_receipt(&mut self, entry: (String, String, String, String)) {
        if self.recorded_workflow_receipts.insert(entry.clone()) {
            while self.recorded_workflow_receipts.len() > 4096 {
                let Some(old) = self.recorded_receipts_order.pop_front() else {
                    break;
                };
                self.recorded_workflow_receipts.remove(&old);
            }
            self.recorded_receipts_order.push_back(entry);
        }
    }

    fn insert_workflow_run(&mut self, run_id: String, snapshot: Value) -> Result<(), Value> {
        if !self.workflow_runs.contains_key(&run_id) {
            while self.workflow_runs.len() >= 256 {
                let evict_pos = self.workflow_run_order.iter().position(|id| {
                    self.workflow_runs
                        .get(id)
                        .and_then(|v| v.get("phase").and_then(Value::as_str))
                        .is_some_and(|p| p == "completed" || p == "aborted")
                });
                let Some(pos) = evict_pos else {
                    return Err(error_envelope(
                        "workflow_unavailable",
                        "active workflow run table full; complete or cancel existing runs first",
                    ));
                };
                if let Some(old_id) = self.workflow_run_order.remove(pos) {
                    self.workflow_runs.remove(&old_id);
                    self.recorded_workflow_receipts
                        .retain(|(_, r_id, _, _)| r_id != &old_id);
                    self.recorded_receipts_order
                        .retain(|(_, r_id, _, _)| r_id != &old_id);
                }
            }
            self.workflow_run_order.push_back(run_id.clone());
        }
        self.workflow_runs.insert(run_id, snapshot);
        Ok(())
    }

    fn record_issued_token(&mut self, token_digest: String, action_digest: String) {
        if !self.issued_tokens.contains_key(&token_digest) {
            while self.issued_tokens.len() >= 4096 {
                let Some(old) = self.issued_tokens_order.pop_front() else {
                    break;
                };
                self.issued_tokens.remove(&old);
            }
            self.issued_tokens_order.push_back(token_digest.clone());
        }
        self.issued_tokens.insert(token_digest, action_digest);
    }

    fn consume_issued_token(
        &mut self,
        token_digest: &str,
        action_digest: &str,
    ) -> Result<(), &'static str> {
        if self.used_workflow_tokens.contains(token_digest) {
            return Err("approval receipt token already consumed");
        }
        let Some(issued_action) = self.issued_tokens.get(token_digest) else {
            return Err("approval receipt token was not issued by authority");
        };
        let norm_issued = issued_action
            .strip_prefix("sha256:")
            .unwrap_or(issued_action);
        let norm_req = action_digest
            .strip_prefix("sha256:")
            .unwrap_or(action_digest);
        if norm_issued != norm_req {
            return Err("approval receipt token does not bind requested action_digest");
        }
        self.issued_tokens.remove(token_digest);
        while self.used_tokens_order.len() >= 4096 {
            let Some(old) = self.used_tokens_order.pop_front() else {
                break;
            };
            self.used_workflow_tokens.remove(&old);
        }
        self.used_workflow_tokens.insert(token_digest.to_owned());
        self.used_tokens_order.push_back(token_digest.to_owned());
        Ok(())
    }
}

pub fn run_serve(args: ServeArgs) -> anyhow::Result<()> {
    let addr: SocketAddr = args.bind.parse().map_err(|e| {
        fail_json(
            "invalid",
            format!("invalid bind SocketAddr: {e}"),
            args.json,
        )
    })?;
    let effective_token = if let Some(tok) = args.auth_token.clone() {
        Some(tok)
    } else if let Some(var_name) = args.auth_token_env.as_deref() {
        let val = std::env::var(var_name).map_err(|_| {
            fail_json(
                "invalid",
                format!("environment variable `{var_name}` for --auth-token-env is not set"),
                args.json,
            )
        })?;
        Some(val)
    } else {
        None
    };
    if !addr.ip().is_loopback()
        && !(args.allow_non_loopback
            && effective_token
                .as_deref()
                .is_some_and(is_valid_token_secret))
    {
        return Err(fail_json(
            "denied",
            "local-first serve refuses non-loopback bind unless --allow-non-loopback and a >=16-char high-entropy non-whitespace --auth-token / --auth-token-env are provided".to_owned(),
            args.json,
        ));
    }
    let listener = TcpListener::bind(addr)
        .map_err(|e| fail_json("internal", format!("bind failed: {e}"), args.json))?;
    let local = listener.local_addr()?;
    if args.json {
        println!(
            "{}",
            json!({
                "listening": local.to_string(),
                "loopback_only": local.ip().is_loopback(),
                "auth_required": effective_token.is_some(),
            })
        );
    } else {
        println!(
            "MedScale service listening on http://{local} (max_requests={}, auth_required={})",
            args.max_requests,
            effective_token.is_some()
        );
    }
    let _ = std::io::stdout().flush();

    let shared_session = std::sync::Arc::new(std::sync::Mutex::new(
        CliSession::connect_serve_studio("ephemeral-serve").map_err(|e| cli_fail(&e, args.json))?,
    ));
    let workflow_state = std::sync::Arc::new(std::sync::Mutex::new(ServeWorkflowState {
        workflow_runs: BTreeMap::new(),
        workflow_run_order: VecDeque::new(),
        issued_tokens: BTreeMap::new(),
        issued_tokens_order: VecDeque::new(),
        used_workflow_tokens: BTreeSet::new(),
        used_tokens_order: VecDeque::new(),
        recorded_workflow_receipts: BTreeSet::new(),
        recorded_receipts_order: VecDeque::new(),
    }));
    let handled = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let max_requests = args.max_requests;
    let allow_serve_token_issue = args.allow_serve_token_issue;
    let is_loopback = local.ip().is_loopback();
    let _ = listener.set_nonblocking(true);

    const SERVE_WORKERS: usize = 8;
    std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::sync_channel::<std::net::TcpStream>(32);
        let shared_rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
        for _ in 0..SERVE_WORKERS {
            let worker_session = std::sync::Arc::clone(&shared_session);
            let worker_rx = std::sync::Arc::clone(&shared_rx);
            let worker_wf = std::sync::Arc::clone(&workflow_state);
            let worker_handled = std::sync::Arc::clone(&handled);
            let worker_stop = std::sync::Arc::clone(&stop);
            let worker_token = effective_token.clone();
            scope.spawn(move || {
                loop {
                    let stream_opt = {
                        let guard = worker_rx
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        guard.recv().ok()
                    };
                    let Some(mut stream) = stream_opt else {
                        break;
                    };
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_nodelay(true);
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                    let mut carry = Vec::new();

                    while !worker_stop.load(std::sync::atomic::Ordering::Acquire)
                        && (max_requests == 0
                            || worker_handled.load(std::sync::atomic::Ordering::Acquire)
                                < max_requests)
                    {
                        let parsed = read_http_request(&mut stream, &mut carry, &worker_stop);
                        let (status, content_type, body_bytes, wants_close): (
                            u16,
                            &str,
                            Vec<u8>,
                            bool,
                        ) = match parsed {
                            Ok(None) => break,
                            Err((err_status, env)) => {
                                let overflow = if max_requests > 0 {
                                    let prev = worker_handled
                                        .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                                    if prev + 1 >= max_requests {
                                        worker_stop
                                            .store(true, std::sync::atomic::Ordering::Release);
                                    }
                                    prev >= max_requests
                                } else {
                                    false
                                };
                                if overflow {
                                    (
                                        503,
                                        "application/json",
                                        serde_json::to_vec(&error_envelope(
                                            "service_unavailable",
                                            "server request limit reached",
                                        ))
                                        .unwrap_or_default(),
                                        true,
                                    )
                                } else {
                                    (
                                        err_status,
                                        "application/json",
                                        serde_json::to_vec(&env).unwrap_or_default(),
                                        true,
                                    )
                                }
                            }
                            Ok(Some(req)) => {
                                let overflow = if max_requests > 0 {
                                    let prev = worker_handled
                                        .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                                    if prev + 1 >= max_requests {
                                        worker_stop
                                            .store(true, std::sync::atomic::Ordering::Release);
                                    }
                                    prev >= max_requests
                                } else {
                                    false
                                };
                                if overflow {
                                    (
                                        503,
                                        "application/json",
                                        serde_json::to_vec(&error_envelope(
                                            "service_unavailable",
                                            "server request limit reached",
                                        ))
                                        .unwrap_or_default(),
                                        true,
                                    )
                                } else {
                                    let conn_hdr = req
                                        .headers
                                        .get("connection")
                                        .map(|s| s.to_ascii_lowercase())
                                        .unwrap_or_default();
                                    let has_conn_tok =
                                        |tok: &str| conn_hdr.split(',').any(|p| p.trim() == tok);
                                    let client_close = has_conn_tok("close")
                                        || (!req.version.eq_ignore_ascii_case("HTTP/1.1")
                                            && !has_conn_tok("keep-alive"));

                                    let public_probe = req.method == "GET"
                                        && (req.path == "/healthz" || req.path == "/livez");
                                    let auth_ok = match worker_token.as_deref() {
                                        Some(expected) if !public_probe => req
                                            .headers
                                            .get("authorization")
                                            .is_some_and(|hv| constant_time_bearer_ok(hv, expected)),
                                        _ => true,
                                    };
                                    let limit_reached = max_requests > 0
                                        && worker_handled
                                            .load(std::sync::atomic::Ordering::Acquire)
                                            >= max_requests;
                                    let close_after = client_close || limit_reached;
                                    if !auth_ok {
                                        (
                                            401,
                                            "application/json",
                                            serde_json::to_vec(&error_envelope(
                                                "unauthorized",
                                                "missing or invalid bearer token",
                                            ))
                                            .unwrap_or_default(),
                                            close_after,
                                        )
                                    } else if let Ok(body_str) = std::str::from_utf8(&req.body) {
                                        let (st, ct, bytes) = {
                                            let mut session_guard = worker_session
                                                .lock()
                                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                                            serve_route(
                                                &mut session_guard,
                                                &worker_wf,
                                                &req.method,
                                                &req.path,
                                                body_str,
                                                is_loopback,
                                                allow_serve_token_issue,
                                            )
                                        };
                                        (st, ct, bytes, close_after)
                                    } else {
                                        (
                                            400,
                                            "application/json",
                                            serde_json::to_vec(&error_envelope(
                                                "invalid_utf8",
                                                "request body must be valid UTF-8",
                                            ))
                                            .unwrap_or_default(),
                                            close_after,
                                        )
                                    }
                                }
                            }
                        };
                        let reason = match status {
                            200 => "OK",
                            400 => "Bad Request",
                            401 => "Unauthorized",
                            403 => "Forbidden",
                            404 => "Not Found",
                            408 => "Request Timeout",
                            409 => "Conflict",
                            413 => "Payload Too Large",
                            422 => "Unprocessable Entity",
                            431 => "Request Header Fields Too Large",
                            503 => "Service Unavailable",
                            _ => "Error",
                        };
                        let conn_header = if wants_close {
                            "Connection: close\r\n"
                        } else {
                            "Connection: keep-alive\r\nKeep-Alive: timeout=5\r\n"
                        };
                        let header = format!(
                            "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{conn_header}\r\n",
                            body_bytes.len()
                        );
                        if stream.write_all(header.as_bytes()).is_err()
                            || stream.write_all(&body_bytes).is_err()
                            || stream.flush().is_err()
                        {
                            break;
                        }
                        if wants_close {
                            break;
                        }
                    }
                }
            });
        }

        loop {
            if stop.load(std::sync::atomic::Ordering::Acquire)
                || (max_requests > 0
                    && handled.load(std::sync::atomic::Ordering::Acquire) >= max_requests)
            {
                break;
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    if tx.send(stream).is_err() {
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
        drop(tx);
    });
    Ok(())
}

fn serve_route(
    session: &mut CliSession,
    workflow_state: &std::sync::Mutex<ServeWorkflowState>,
    method: &str,
    path: &str,
    body_str: &str,
    loopback: bool,
    allow_token_issue: bool,
) -> (u16, &'static str, Vec<u8>) {
    let json_resp = |status: u16, val: Value| -> (u16, &'static str, Vec<u8>) {
        (
            status,
            "application/json",
            serde_json::to_vec(&val).unwrap_or_default(),
        )
    };
    let parse_json = || -> Result<Value, (u16, &'static str, Vec<u8>)> {
        if body_str.trim().is_empty() {
            return Ok(json!({}));
        }
        serde_json::from_str::<Value>(body_str)
            .map_err(|e| json_resp(400, error_envelope("invalid_json", e.to_string())))
    };

    match (method, path) {
        ("GET", "/healthz" | "/health" | "/livez") => json_resp(
            200,
            json!({"status": "ok", "loopback_only": loopback, "service": "medscale-local"}),
        ),
        ("GET", "/readyz") => json_resp(
            200,
            json!({"status": "ready", "loopback_only": loopback, "evidence_only": true}),
        ),
        ("GET", "/models/loaded") => match session.packs_list() {
            Ok(packs) => {
                let models: Vec<Value> = packs
                    .iter()
                    .map(|p| {
                        json!({
                            "pack_id": p.pack_id.as_str(),
                            "version": p.version,
                            "runtime": p.runtime_requirements,
                            "content_digest": p.content_digest.to_hex(),
                        })
                    })
                    .collect();
                json_resp(
                    200,
                    json!({
                        "models": models,
                        "count": models.len(),
                        "max_models": 4,
                    }),
                )
            }
            Err(e) => json_resp(500, error_envelope("internal", format!("{e:?}"))),
        },
        ("GET", "/v1/skills") => match session.skills_v4_execute(SkillsV4Request {
            operation: "list_skills".to_owned(),
            ..SkillsV4Request::default()
        }) {
            Ok(res) => json_resp(200, json!(res)),
            Err(e) => json_resp(400, error_envelope("invalid_argument", format!("{e:?}"))),
        },
        ("POST", "/v1/skills/execute") => {
            let val = match parse_json() {
                Ok(v) => v,
                Err(e) => return e,
            };
            let req = SkillsV4Request {
                operation: val
                    .get("operation")
                    .and_then(Value::as_str)
                    .unwrap_or("execute_skill")
                    .to_owned(),
                skills_root: None,
                pack: val.get("pack").and_then(Value::as_str).map(str::to_owned),
                slug: val.get("slug").and_then(Value::as_str).map(str::to_owned),
                text: val.get("text").and_then(Value::as_str).map(str::to_owned),
                policy_name: val
                    .get("policy_name")
                    .or_else(|| val.get("policy"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            };
            match session.skills_v4_execute(req) {
                Ok(res) => json_resp(200, json!(res)),
                Err(e) => json_resp(400, error_envelope("invalid_argument", format!("{e:?}"))),
            }
        }
        ("POST", "/v1/privacy/deidentify" | "/pii/deidentify" | "/pii/extract") => {
            let val = match parse_json() {
                Ok(v) => v,
                Err(e) => return e,
            };
            match session.privacy_v4_deidentify(privacy_req_from_json(&val)) {
                Ok(res) => json_resp(200, json!(res)),
                Err(e) => json_resp(400, error_envelope("invalid_argument", format!("{e:?}"))),
            }
        }
        ("POST", "/pii/deidentify/stream" | "/pii/extract/stream") => {
            let val = match parse_json() {
                Ok(v) => v,
                Err(e) => return e,
            };
            let items: Vec<Value> = if let Some(arr) = val.get("texts").and_then(Value::as_array) {
                if arr.len() > 10_000 {
                    return json_resp(
                        413,
                        error_envelope(
                            "payload_too_large",
                            "stream texts array exceeds 10000 items",
                        ),
                    );
                }
                arr.iter()
                    .enumerate()
                    .map(|(i, item)| {
                        if let Some(s) = item.as_str() {
                            json!({"index": i, "text": s, "policy_name": val.get("policy_name").or_else(|| val.get("policy"))})
                        } else {
                            item.clone()
                        }
                    })
                    .collect()
            } else {
                vec![val.clone()]
            };
            let mut ndjson = String::new();
            for item in items {
                match session.privacy_v4_deidentify(privacy_req_from_json(&item)) {
                    Ok(res) => {
                        if let Ok(line) = serde_json::to_string(&res) {
                            ndjson.push_str(&line);
                            ndjson.push('\n');
                        }
                    }
                    Err(e) => {
                        return json_resp(
                            400,
                            error_envelope("invalid_argument", format!("{e:?}")),
                        );
                    }
                }
            }
            (200, "application/x-ndjson", ndjson.into_bytes())
        }
        (
            "POST",
            "/v1/clinical/analyze" | "/analyze" | "/ground" | "/brief" | "/cohort/resolve",
        ) => {
            let val = match parse_json() {
                Ok(v) => v,
                Err(e) => return e,
            };
            let text = val
                .get("text")
                .or_else(|| val.get("term"))
                .and_then(Value::as_str)
                .unwrap_or("Synthetic clinical note.")
                .to_owned();
            let req = ClinicalV4AnalyzeRequest {
                text,
                specialty: val
                    .get("specialty")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                claims: val
                    .get("claims")
                    .cloned()
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default(),
                ..ClinicalV4AnalyzeRequest::default()
            };
            match session.clinical_v4_analyze(req) {
                Ok(res) => json_resp(200, json!(res)),
                Err(e) => json_resp(400, error_envelope("invalid_argument", format!("{e:?}"))),
            }
        }
        ("POST", "/v1/agent/govern") => {
            use medscale_contracts::objects::DigestSha256;

            let val = match parse_json() {
                Ok(v) => v,
                Err(e) => return e,
            };
            let op = val
                .get("operation")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if op.trim().eq_ignore_ascii_case("issue_token") && !allow_token_issue {
                return json_resp(
                    403,
                    error_envelope(
                        "consent_required",
                        "issue_token on medscale serve is disabled unless --allow-serve-token-issue is passed",
                    ),
                );
            }
            let mut pending_receipt_consume: Option<(String, String, String, String)> = None;
            if op.trim().eq_ignore_ascii_case("workflow_snapshot")
                && let Some(rcpt_dig) = val.get("receipt_digest").and_then(Value::as_str)
            {
                let norm = rcpt_dig.trim().to_owned();
                let wf_id = val
                    .get("workflow_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let r_id = val
                    .get("run_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let act_dig = val
                    .get("action_digest")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let receipt_tuple = (wf_id, r_id, act_dig, norm);
                let wf_guard = workflow_state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if !wf_guard.recorded_workflow_receipts.contains(&receipt_tuple) {
                    return json_resp(
                        403,
                        error_envelope(
                            "workflow_receipt_unverified",
                            "workflow_snapshot receipt_digest was not committed through /v1/workflows/review-receipts for this workflow/run/action",
                        ),
                    );
                }
                pending_receipt_consume = Some(receipt_tuple);
            }
            let req = AgentV4GovernRequest {
                operation: op.clone(),
                nodes: val
                    .get("nodes")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
                current_phase: val
                    .get("current_phase")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                target_phase: val
                    .get("target_phase")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                reviewed: val
                    .get("reviewed")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                text: val.get("text").and_then(Value::as_str).map(str::to_owned),
                action_digest: val
                    .get("action_digest")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                reviewer_role: val
                    .get("reviewer_role")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                nonce: val.get("nonce").and_then(Value::as_str).map(str::to_owned),
                token: val.get("token").cloned(),
                workflow_id: val
                    .get("workflow_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                run_id: val.get("run_id").and_then(Value::as_str).map(str::to_owned),
                receipt_digest: val
                    .get("receipt_digest")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                cancel: val.get("cancel").and_then(Value::as_bool).unwrap_or(false),
                ..AgentV4GovernRequest::default()
            };
            match session.agent_v4_govern(req.clone()) {
                Ok(resp) => {
                    if let Some(receipt_tuple) = pending_receipt_consume {
                        let mut wf_guard = workflow_state
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        if !wf_guard.recorded_workflow_receipts.remove(&receipt_tuple) {
                            return json_resp(
                                403,
                                error_envelope(
                                    "workflow_receipt_unverified",
                                    "workflow_snapshot receipt_digest already consumed",
                                ),
                            );
                        }
                        wf_guard
                            .recorded_receipts_order
                            .retain(|item| item != &receipt_tuple);
                    }
                    if op.trim().eq_ignore_ascii_case("issue_token")
                        && resp.allowed
                        && let Some(action_dig) = req.action_digest.as_deref()
                    {
                        let tok_dig = format!(
                            "sha256:{}",
                            DigestSha256::of(canonical_ascii_json(&resp.result).as_bytes())
                                .to_hex()
                        );
                        let mut wf_guard = workflow_state
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        wf_guard.record_issued_token(tok_dig, action_dig.to_owned());
                    }
                    json_resp(200, json!(resp))
                }
                Err(e) => json_resp(400, error_envelope("invalid_argument", format!("{e:?}"))),
            }
        }
        (
            "POST",
            "/v1/workflows/preflight"
            | "/v1/workflows/preview"
            | "/v1/workflows/status"
            | "/v1/workflows/review-receipts"
            | "/v1/workflows/cancel",
        ) => {
            let val = match parse_json() {
                Ok(v) => v,
                Err(e) => return e,
            };
            let Some(obj) = val.as_object() else {
                return json_resp(
                    422,
                    error_envelope(
                        "workflow_invalid_input",
                        "workflow payload must be a JSON object",
                    ),
                );
            };
            if obj.get("schema_version").and_then(Value::as_str)
                == Some("medscale.service.workflow_request.v1")
            {
                use medscale_contracts::objects::DigestSha256;

                let is_review = path == "/v1/workflows/review-receipts";
                let is_cancel = path == "/v1/workflows/cancel";
                let allowed_keys = if is_review {
                    &[
                        "schema_version",
                        "run_id",
                        "workflow_id",
                        "action_digest",
                        "expected_state_digest",
                        "request_id",
                        "receipt",
                    ][..]
                } else {
                    &[
                        "schema_version",
                        "run_id",
                        "workflow_id",
                        "action_digest",
                        "expected_state_digest",
                        "request_id",
                    ][..]
                };
                if obj.keys().any(|k| !allowed_keys.contains(&k.as_str())) {
                    return json_resp(
                        422,
                        error_envelope(
                            "workflow_invalid_input",
                            "unexpected field in workflow request",
                        ),
                    );
                }
                let Some(run_id_str) = obj.get("run_id").and_then(Value::as_str) else {
                    return json_resp(
                        422,
                        error_envelope("workflow_invalid_input", "missing run_id"),
                    );
                };
                if !run_id_str.strip_prefix("run_").is_some_and(|h| {
                    h.len() == 32 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                }) {
                    return json_resp(
                        422,
                        error_envelope("workflow_invalid_input", "invalid run_id format"),
                    );
                }
                let Some(wf_id) = obj
                    .get("workflow_id")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                else {
                    return json_resp(
                        422,
                        error_envelope("workflow_invalid_input", "missing workflow_id"),
                    );
                };
                let Some(action_digest) = obj
                    .get("action_digest")
                    .and_then(Value::as_str)
                    .filter(|s| is_sha256_prefixed_hex(s))
                else {
                    return json_resp(
                        422,
                        error_envelope("workflow_invalid_input", "invalid action_digest"),
                    );
                };
                if (is_review || is_cancel)
                    && !obj
                        .get("request_id")
                        .and_then(Value::as_str)
                        .is_some_and(|s| !s.is_empty())
                {
                    return json_resp(
                        422,
                        error_envelope(
                            "workflow_invalid_input",
                            "expected_state_digest and request_id required for mutation",
                        ),
                    );
                }

                let mut wf_guard = workflow_state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(existing) = wf_guard.workflow_runs.get(run_id_str) {
                    if existing.get("workflow_id").and_then(Value::as_str) != Some(wf_id)
                        || existing.get("action_digest").and_then(Value::as_str)
                            != Some(action_digest)
                    {
                        return json_resp(
                            409,
                            error_envelope(
                                "workflow_conflict",
                                "workflow_id or action_digest mismatch for run_id",
                            ),
                        );
                    }
                    if path == "/v1/workflows/status" {
                        return json_resp(200, existing.clone());
                    }
                    let cur_phase = existing.get("phase").and_then(Value::as_str).unwrap_or("");
                    if (is_review
                        || is_cancel
                        || path == "/v1/workflows/preflight"
                        || path == "/v1/workflows/preview")
                        && (cur_phase == "completed" || cur_phase == "aborted")
                    {
                        return json_resp(
                            409,
                            error_envelope("workflow_terminal", "workflow run is already terminal"),
                        );
                    }
                    if is_review || is_cancel {
                        let exp_state = obj.get("expected_state_digest").and_then(Value::as_str);
                        if exp_state.is_none()
                            || exp_state != existing.get("state_digest").and_then(Value::as_str)
                        {
                            return json_resp(
                                409,
                                error_envelope(
                                    "workflow_conflict",
                                    "expected_state_digest mismatch or missing",
                                ),
                            );
                        }
                    }
                } else if path == "/v1/workflows/status" {
                    return json_resp(
                        503,
                        error_envelope("workflow_unavailable", "unknown workflow run_id"),
                    );
                } else if is_review || is_cancel {
                    return json_resp(
                        409,
                        error_envelope("workflow_conflict", "unknown workflow run_id for mutation"),
                    );
                }

                let act_hex = DigestSha256::of(format!("{wf_id}|{run_id_str}").as_bytes()).to_hex();
                let action_id = format!("act_{}", &act_hex[..32]);
                let tool_id = "tool:medscale.clinical/draft-proposal@1.0.0".to_owned();
                let idem_canon = canonical_ascii_json(&json!({
                    "action_id": action_id,
                    "kind": "local_tool",
                    "operation_digest": action_digest,
                    "run_id": run_id_str,
                    "tool_id": tool_id,
                }));
                let idempotency_key =
                    format!("idem_{}", DigestSha256::of(idem_canon.as_bytes()).to_hex());

                let (effect_state, commit_ev, phase, committed_count, outcome, rcpt_dig, cancelled) =
                    if is_review {
                        let Some(rcpt_val) = obj.get("receipt") else {
                            return json_resp(
                                422,
                                error_envelope(
                                    "workflow_invalid_input",
                                    "missing approval receipt",
                                ),
                            );
                        };
                        let Some(rcpt_obj) = rcpt_val.as_object() else {
                            return json_resp(
                                422,
                                error_envelope(
                                    "workflow_invalid_input",
                                    "receipt must be an object",
                                ),
                            );
                        };
                        let rcpt_keys = ["schema_version", "action_digest", "token_digest", "code"];
                        if rcpt_obj.len() != 4
                            || rcpt_keys.iter().any(|k| !rcpt_obj.contains_key(*k))
                        {
                            return json_resp(
                                422,
                                error_envelope(
                                    "workflow_invalid_input",
                                    "receipt fields must match approval_receipt.v2 schema",
                                ),
                            );
                        }
                        if rcpt_obj.get("schema_version").and_then(Value::as_str)
                            != Some("medscale.agent.approval_receipt.v2")
                            || rcpt_obj.get("code").and_then(Value::as_str) != Some("approved")
                            || rcpt_obj.get("action_digest").and_then(Value::as_str)
                                != Some(action_digest)
                        {
                            return json_resp(
                                403,
                                error_envelope(
                                    "workflow_receipt_unverified",
                                    "receipt version, code, or action_digest invalid",
                                ),
                            );
                        }
                        let Some(tok_dig) = rcpt_obj.get("token_digest").and_then(Value::as_str)
                        else {
                            return json_resp(
                                403,
                                error_envelope(
                                    "workflow_receipt_unverified",
                                    "missing token_digest",
                                ),
                            );
                        };
                        if !is_sha256_prefixed_hex(tok_dig) {
                            return json_resp(
                                403,
                                error_envelope(
                                    "workflow_receipt_unverified",
                                    "invalid token_digest",
                                ),
                            );
                        }
                        if let Err(reason) = wf_guard.consume_issued_token(tok_dig, action_digest) {
                            return json_resp(
                                403,
                                error_envelope("workflow_receipt_unverified", reason),
                            );
                        }
                        let receipt_canon = canonical_ascii_json(rcpt_val);
                        let dig = format!(
                            "sha256:{}",
                            DigestSha256::of(receipt_canon.as_bytes()).to_hex()
                        );
                        wf_guard.record_workflow_receipt((
                            wf_id.to_owned(),
                            run_id_str.to_owned(),
                            action_digest.to_owned(),
                            dig.clone(),
                        ));
                        (
                            "committed",
                            Value::String(dig.clone()),
                            "completed",
                            1usize,
                            json!({
                                "schema_version": "medscale.agent.outcome.v1",
                                "outcome_class": "success",
                                "reason_code": "completed",
                            }),
                            Value::String(dig),
                            false,
                        )
                    } else if is_cancel {
                        (
                            "pending",
                            Value::Null,
                            "aborted",
                            0usize,
                            json!({
                                "schema_version": "medscale.agent.outcome.v1",
                                "outcome_class": "abstained",
                                "reason_code": "out_of_scope",
                            }),
                            Value::Null,
                            true,
                        )
                    } else {
                        (
                            "pending",
                            Value::Null,
                            "waiting-review",
                            0usize,
                            json!({
                                "schema_version": "medscale.agent.outcome.v1",
                                "outcome_class": "review_required",
                                "reason_code": "human_gate",
                            }),
                            Value::Null,
                            false,
                        )
                    };

                let effects = json!([{
                    "action_id": action_id,
                    "approval_required": true,
                    "commit_evidence_digest": commit_ev,
                    "compensation_limit": "propose_only",
                    "idempotency_key": idempotency_key,
                    "kind": "local_tool",
                    "operation_digest": action_digest,
                    "ordinal": 0,
                    "state": effect_state,
                    "tool_id": tool_id,
                }]);
                let effects_canon = canonical_ascii_json(&effects);
                let mut prev_in = b"medscale.service.workflow_preview.v1\0".to_vec();
                prev_in.extend_from_slice(effects_canon.as_bytes());
                let preview_digest = format!("sha256:{}", DigestSha256::of(&prev_in).to_hex());
                let state_digest = format!(
                    "sha256:{}",
                    DigestSha256::of(format!("{run_id_str}|{phase}|{preview_digest}").as_bytes())
                        .to_hex()
                );
                let snapshot = json!({
                    "schema_version": "medscale.service.workflow_response.v1",
                    "run_id": run_id_str,
                    "workflow_id": wf_id,
                    "action_digest": action_digest,
                    "state_digest": state_digest,
                    "phase": phase,
                    "effects": effects,
                    "preview_digest": preview_digest,
                    "proposed_effect_count": 1,
                    "committed_effect_count": committed_count,
                    "outcome": outcome,
                    "receipt_digest": rcpt_dig,
                    "cancellation_requested": cancelled,
                });
                if let Err(env) =
                    wf_guard.insert_workflow_run(run_id_str.to_owned(), snapshot.clone())
                {
                    return json_resp(503, env);
                }
                return json_resp(200, snapshot);
            }
            json_resp(
                400,
                error_envelope(
                    "workflow_invalid_schema",
                    "workflow endpoints require schema_version medscale.service.workflow_request.v1",
                ),
            )
        }
        _ => json_resp(
            404,
            error_envelope("not_found", format!("unknown route {method} {path}")),
        ),
    }
}
