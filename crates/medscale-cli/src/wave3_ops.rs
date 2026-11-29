//! OpenMed v4.0.0 Wave 3 CLI surface (`multimodal`, `dicom`, `interop`, `eval`,
//! `batch` JSONL streaming, opt-in stdio MCP server & loopback-only `serve`).

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;

use clap::{Args, Subcommand};
use medscale_contracts::envelopes::AuthorityError;
use medscale_contracts::openmed_wave2::{ClinicalV4AnalyzeRequest, PrivacyV4DeidentifyRequest};
use medscale_contracts::openmed_wave3::{
    AgentV4GovernRequest, DicomV4DeidentifyRequest, EvalV4RunRequest, InteropV4ProcessRequest,
    McpV4PolicyCheckRequest, MultimodalV4ProcessRequest,
};
use medscale_core::CliSession;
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
    /// Opt-in allowance for non-loopback bind addresses (only accepted alongside a >=16 char `--auth-token`).
    #[arg(long, default_value_t = false)]
    pub allow_non_loopback: bool,
    #[arg(long)]
    pub json: bool,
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
        let res = session
            .privacy_v4_deidentify(PrivacyV4DeidentifyRequest {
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
            })
            .map_err(|e| cli_fail(&e, true))?;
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
                let claims: Vec<medscale_contracts::openmed_wave2::ClaimDto> = args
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

        for line in stdin.lock().lines().take(args.max_requests) {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let req: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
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
    if trimmed.len() < 7 || !trimmed[..7].eq_ignore_ascii_case("bearer ") {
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

type ParsedHttp = (String, String, BTreeMap<String, String>, Vec<u8>);

fn read_http_request(stream: &mut std::net::TcpStream) -> Result<ParsedHttp, (u16, Value)> {
    let mut raw = Vec::new();
    let mut chunk = [0u8; 2048];
    let header_end = loop {
        let n = stream
            .read(&mut chunk)
            .map_err(|_| (400, error_envelope("bad_request", "socket read failed")))?;
        if n == 0 {
            return Err((400, error_envelope("bad_request", "empty HTTP request")));
        }
        raw.extend_from_slice(&chunk[..n]);
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if raw.len() > MAX_HTTP_HEADER_BYTES {
            return Err((
                431,
                error_envelope("headers_too_large", "request headers exceed 16384 bytes"),
            ));
        }
    };
    let head_str = String::from_utf8_lossy(&raw[..header_end]);
    let mut lines = head_str.lines();
    let first_line = lines.next().unwrap_or("");
    let mut first_parts = first_line.split_whitespace();
    let method = first_parts.next().unwrap_or("").to_owned();
    let raw_target = first_parts.next().unwrap_or("/");
    let path = raw_target.split('?').next().unwrap_or("/").to_owned();
    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
        }
    }
    let content_length = headers
        .get("content-length")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    if content_length > MAX_HTTP_BODY_BYTES {
        return Err((
            413,
            error_envelope("payload_too_large", "request body exceeds 65536 bytes"),
        ));
    }
    let body_start = header_end + 4;
    let mut body = Vec::with_capacity(content_length);
    let already = raw.len().saturating_sub(body_start);
    if already > 0 {
        body.extend_from_slice(&raw[body_start..body_start + already.min(content_length)]);
    }
    while body.len() < content_length {
        let remaining = content_length - body.len();
        let to_read = remaining.min(chunk.len());
        let n = stream.read(&mut chunk[..to_read]).map_err(|_| {
            (
                400,
                error_envelope("bad_request", "incomplete request body"),
            )
        })?;
        if n == 0 {
            return Err((400, error_envelope("bad_request", "truncated HTTP body")));
        }
        body.extend_from_slice(&chunk[..n]);
    }
    Ok((method, path, headers, body))
}

pub fn run_serve(args: ServeArgs) -> anyhow::Result<()> {
    let addr: SocketAddr = args.bind.parse().map_err(|e| {
        fail_json(
            "invalid",
            format!("invalid bind SocketAddr: {e}"),
            args.json,
        )
    })?;
    if !addr.ip().is_loopback()
        && !(args.allow_non_loopback && args.auth_token.as_deref().is_some_and(|t| t.len() >= 16))
    {
        return Err(fail_json(
            "denied",
            "local-first serve refuses non-loopback bind unless --allow-non-loopback and a >=16-char --auth-token are provided".to_owned(),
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
                "auth_required": args.auth_token.is_some(),
            })
        );
    } else {
        println!(
            "MedScale service listening on http://{local} (max_requests={}, auth_required={})",
            args.max_requests,
            args.auth_token.is_some()
        );
    }
    let _ = std::io::stdout().flush();

    let mut session =
        CliSession::connect_wave3_studio("ephemeral-serve").map_err(|e| cli_fail(&e, args.json))?;
    let mut workflow_runs: BTreeMap<String, Value> = BTreeMap::new();
    let mut handled = 0usize;

    loop {
        if args.max_requests > 0 && handled >= args.max_requests {
            break;
        }
        let Ok((mut stream, _)) = listener.accept() else {
            break;
        };
        handled += 1;

        let (status, content_type, body_bytes): (u16, &str, Vec<u8>) =
            match read_http_request(&mut stream) {
                Err((err_status, env)) => (
                    err_status,
                    "application/json",
                    serde_json::to_vec(&env).unwrap_or_default(),
                ),
                Ok((method, path, headers, body)) => {
                    let public_probe = method == "GET" && (path == "/healthz" || path == "/livez");
                    let auth_ok = match args.auth_token.as_deref() {
                        Some(expected) if !public_probe => headers
                            .get("authorization")
                            .is_some_and(|hv| constant_time_bearer_ok(hv, expected)),
                        _ => true,
                    };
                    if !auth_ok {
                        (
                            401,
                            "application/json",
                            serde_json::to_vec(&error_envelope(
                                "unauthorized",
                                "missing or invalid bearer token",
                            ))
                            .unwrap_or_default(),
                        )
                    } else {
                        let body_str = String::from_utf8_lossy(&body);
                        let (st, ct, bytes) = serve_route(
                            &mut session,
                            &mut workflow_runs,
                            &method,
                            &path,
                            &body_str,
                            local.ip().is_loopback(),
                        );
                        (st, ct, bytes)
                    }
                }
            };
        let reason = match status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            404 => "Not Found",
            413 => "Payload Too Large",
            431 => "Request Header Fields Too Large",
            _ => "Error",
        };
        let header = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body_bytes.len()
        );
        let _ = stream.write_all(header.as_bytes());
        let _ = stream.write_all(&body_bytes);
        let _ = stream.flush();
    }
    Ok(())
}

fn serve_route(
    session: &mut CliSession,
    workflow_runs: &mut BTreeMap<String, Value>,
    method: &str,
    path: &str,
    body_str: &str,
    loopback: bool,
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
        ("GET", "/models/loaded") => json_resp(200, json!({"models": [], "max_models": 4})),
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
            let run_id = val
                .get("run_id")
                .and_then(Value::as_str)
                .unwrap_or("run-1")
                .to_owned();
            if path == "/v1/workflows/status"
                && let Some(existing) = workflow_runs.get(&run_id)
            {
                return json_resp(200, existing.clone());
            }
            let wf_id = val
                .get("workflow_id")
                .and_then(Value::as_str)
                .unwrap_or("wf-clinical-draft")
                .to_owned();
            let note = val
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("Synthetic clinical note pending clinician review.")
                .to_owned();
            let receipt_digest = if path == "/v1/workflows/review-receipts" {
                Some(
                    val.get("receipt_digest")
                        .and_then(Value::as_str)
                        .unwrap_or(
                            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                        )
                        .to_owned(),
                )
            } else {
                None
            };
            let cancel = path == "/v1/workflows/cancel";
            match session.agent_v4_govern(AgentV4GovernRequest {
                operation: "workflow_snapshot".to_owned(),
                workflow_id: Some(wf_id),
                run_id: Some(run_id.clone()),
                text: Some(note),
                receipt_digest,
                cancel,
                ..AgentV4GovernRequest::default()
            }) {
                Ok(resp) => {
                    if workflow_runs.len() >= 256
                        && let Some(first_key) = workflow_runs.keys().next().cloned()
                    {
                        workflow_runs.remove(&first_key);
                    }
                    workflow_runs.insert(run_id, resp.result.clone());
                    json_resp(200, resp.result)
                }
                Err(e) => json_resp(400, error_envelope("invalid_argument", format!("{e:?}"))),
            }
        }
        _ => json_resp(
            404,
            error_envelope("not_found", format!("unknown route {method} {path}")),
        ),
    }
}
