//! Authority execution handlers for MedScale v4 intelligence & interop
//! (multimodal/DICOM, healthcare interop, agent governance kernel, MCP SSRF/consent & DUA eval).

use std::collections::{BTreeSet, VecDeque};
use std::net::{IpAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use medscale_clinical::agent_eval_v4::{
    ActionNodeInput, ActionPhase, ApprovalToken, CalibrationPoint, EvalRelationItem, EvalSpanItem,
    McpConsentReceipt, PriorAuthEvidenceItem, PriorAuthRequirementSpec, SubgroupMetricsInput,
    TrialCriterionEval, build_trial_eligibility_review, check_restricted_terminology_bundle,
    check_split_overlap_leakage, compute_bootstrap_ci, compute_expected_calibration_error,
    default_mcp_tool_registry, evaluate_relation_f1, evaluate_span_f1, evaluate_subgroup_fairness,
    issue_approval_token, issue_consent_receipt, run_governed_clinical_workflow,
    scan_prompt_injection, score_prior_auth_completeness, validate_action_graph,
    validate_action_transition, validate_dua_dataset_path, validate_upstream_endpoint,
    verify_and_consume_approval_token, verify_consent_receipt,
};
use medscale_clinical::skills_v4::{
    SkillError, discover_bundled_skills, discover_skills, execute_bundled_skill,
    execute_skill as run_clinical_skill, inspect_bundled_skill, inspect_skill,
};
use medscale_contracts::clinical_privacy_v4::PrivacyV4DeidentifyRequest;
use medscale_contracts::envelopes::AuthorityError;
use medscale_contracts::intelligence_interop_v4::{
    AgentV4GovernRequest, AgentV4GovernResponse, DicomV4DeidentifyRequest,
    DicomV4DeidentifyResponse, EvalV4RunRequest, EvalV4RunResponse, InteropV4ProcessRequest,
    InteropV4ProcessResponse, McpV4PolicyCheckRequest, McpV4PolicyCheckResponse,
    MultimodalV4ProcessRequest, MultimodalV4ProcessResponse, SkillsV4Request, SkillsV4Response,
};
use medscale_fhir::interop_v4::{
    audit_smart_scopes, check_external_bridge_license, check_us_core_and_bundle_integrity,
    fhir_deidentify_resource, fhir_r5_deidentify_resource, project_dhis2_payload,
    project_fhir_bundle_to_omop_v54, redact_cda_xml, redact_hl7v2, redact_x12_edi,
    scrub_fhir_bulk_ndjson, scrub_openehr_composition,
};
use medscale_pack::dicom_v4::{DicomDeidentifyOptions, PixelBlackoutRect, deidentify_dicom_part10};
use medscale_pack::multimodal_v4::{
    ArchiveMemberMeta, ArchiveSafetyPolicy, MAX_MULTIMODAL_INPUT_BYTES, evaluate_archive_members,
    extract_html_text, extract_markdown_text, extract_rtf_text, preflight_and_scrub_pdf,
    refuse_outlook_msg_gpl3, run_sanitized_local_tesseract, scrub_chatlog_jsonl,
    scrub_edf_ecg_header, scrub_eml, scrub_hl7_aecg_xml, scrub_ical, scrub_jpeg_metadata,
    scrub_mp3_tags, scrub_ooxml_zip, scrub_png_metadata, scrub_rtf_info_and_text,
    scrub_subtitles_vtt_srt, scrub_tabular_csv, scrub_vcard, scrub_wav_metadata, scrub_wfdb_header,
    sha256_prefixed,
};
use serde_json::json;

const MAX_TRACKED_APPROVAL_NONCES: usize = 10_000;
const SCRUB_CHUNK_MAX_BYTES: usize = 500_000;

type ApprovalNonceState = (BTreeSet<String>, VecDeque<(i64, String)>);

static APPROVAL_NONCES: LazyLock<Mutex<ApprovalNonceState>> =
    LazyLock::new(|| Mutex::new((BTreeSet::new(), VecDeque::new())));

static APPROVAL_KEY: LazyLock<[u8; 32]> = LazyLock::new(medscale_keys::generate_key32);
static MCP_CONSENT_KEY: LazyLock<[u8; 32]> = LazyLock::new(medscale_keys::generate_key32);

fn now_unix_secs() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(1_700_000_000),
    )
    .unwrap_or(1_700_000_000)
}

fn generate_hex_id(prefix: &str) -> String {
    let bytes = medscale_keys::generate_key32();
    let mut out = String::with_capacity(prefix.len() + 32);
    out.push_str(prefix);
    for b in &bytes[..16] {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn invalid(msg: impl Into<String>) -> AuthorityError {
    AuthorityError::InvalidArgument {
        message: msg.into(),
    }
}

fn ends_with_phi_cue_before_space(prefix: &str) -> bool {
    let trimmed = prefix.trim_end_matches(char::is_whitespace);
    trimmed.split_whitespace().rev().take(3).any(|token| {
        if token.ends_with(':') || token.ends_with('#') {
            return true;
        }
        let clean = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.');
        let lower = clean.to_ascii_lowercase();
        matches!(
            lower.as_str(),
            "patient"
                | "name"
                | "mrn"
                | "ssn"
                | "dob"
                | "npi"
                | "zip"
                | "phone"
                | "tel"
                | "fax"
                | "email"
                | "dr"
                | "mr"
                | "mrs"
                | "ms"
                | "prof"
                | "dr."
                | "mr."
                | "mrs."
                | "ms."
                | "prof."
        )
    })
}

fn ends_with_honorific(prefix: &str) -> bool {
    let trimmed = prefix.trim_end();
    let Some(token) = trimmed.split_whitespace().last() else {
        return false;
    };
    matches!(
        token.to_ascii_lowercase().as_str(),
        "dr." | "mr." | "mrs." | "ms." | "prof." | "st."
    )
}

fn split_scrub_chunks(input: &str) -> Vec<&str> {
    if input.len() <= SCRUB_CHUNK_MAX_BYTES {
        return vec![input];
    }
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < input.len() {
        let hard_end = (start + SCRUB_CHUNK_MAX_BYTES).min(input.len());
        if hard_end == input.len() {
            chunks.push(&input[start..]);
            break;
        }
        let mut safe_end = hard_end;
        while safe_end > start && !input.is_char_boundary(safe_end) {
            safe_end -= 1;
        }
        let slice = &input[start..safe_end];
        let mut sentence_cut = None;
        for (pos, _) in slice.rmatch_indices(". ") {
            if pos > 0 && !ends_with_honorific(&slice[..pos + 1]) {
                sentence_cut = Some(start + pos + 2);
                break;
            }
        }
        let cut = slice
            .rfind("\n\n")
            .filter(|&pos| pos > 0)
            .map(|pos| start + pos + 2)
            .or_else(|| {
                slice
                    .rfind('\n')
                    .filter(|&pos| pos > 0)
                    .map(|pos| start + pos + 1)
            })
            .or(sentence_cut)
            .or_else(|| {
                slice
                    .rmatch_indices(char::is_whitespace)
                    .find(|(pos, _)| *pos > 0 && !ends_with_phi_cue_before_space(&slice[..*pos]))
                    .map(|(pos, ch)| start + pos + ch.len())
            })
            .or_else(|| {
                slice
                    .rmatch_indices(char::is_whitespace)
                    .find(|(pos, _)| *pos > 0)
                    .map(|(pos, ch)| start + pos + ch.len())
            })
            .unwrap_or(if safe_end == start {
                input.len()
            } else {
                safe_end
            });
        chunks.push(&input[start..cut]);
        start = cut;
    }
    chunks
}

struct LatchedTextScrubber<'a> {
    policy_name: Option<&'a str>,
    failure: std::cell::RefCell<Option<AuthorityError>>,
}

impl<'a> LatchedTextScrubber<'a> {
    fn new_checked(policy_name: Option<&'a str>, enabled: bool) -> Result<Self, AuthorityError> {
        if enabled {
            let probe = PrivacyV4DeidentifyRequest {
                text: String::new(),
                policy_name: policy_name.map(str::to_owned),
                calendar: None,
                date_shift_days: None,
                patient_key: None,
                shift_secret: None,
                max_shift_days: None,
                rtl_isolate: false,
                clinical_protect: true,
                safety_sweep: true,
            };
            super::clinical_privacy_v4::handle_deidentify(&probe)?;
        }
        Ok(Self {
            policy_name,
            failure: std::cell::RefCell::new(None),
        })
    }

    fn scrub(&self, input: &str) -> String {
        if input.trim().is_empty() || self.failure.borrow().is_some() {
            return input.to_owned();
        }
        let mut out = String::with_capacity(input.len());
        for chunk in split_scrub_chunks(input) {
            if chunk.trim().is_empty() {
                out.push_str(chunk);
                continue;
            }
            let req = PrivacyV4DeidentifyRequest {
                text: chunk.to_owned(),
                policy_name: self.policy_name.map(str::to_owned),
                calendar: None,
                date_shift_days: None,
                patient_key: None,
                shift_secret: None,
                max_shift_days: None,
                rtl_isolate: false,
                clinical_protect: true,
                safety_sweep: true,
            };
            match super::clinical_privacy_v4::handle_deidentify(&req) {
                Ok(r) => out.push_str(&r.redacted_text),
                Err(err) => {
                    *self.failure.borrow_mut() = Some(err);
                    return String::new();
                }
            }
        }
        out
    }

    fn ensure_ok(&self) -> Result<(), AuthorityError> {
        if let Some(err) = self.failure.borrow_mut().take() {
            return Err(err);
        }
        Ok(())
    }
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, AuthorityError> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !clean.len().is_multiple_of(4) {
        return Err(invalid("invalid base64 payload length"));
    }
    if (clean.len() / 4) * 3 > MAX_MULTIMODAL_INPUT_BYTES {
        return Err(invalid("decoded payload exceeds 32 MiB limit"));
    }
    let decode_val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let total_chunks = clean.len() / 4;
    let mut out = Vec::with_capacity(total_chunks * 3);
    for (idx, chunk) in clean.chunks_exact(4).enumerate() {
        let is_last = idx + 1 == total_chunks;
        let a = decode_val(chunk[0]).ok_or_else(|| invalid("invalid base64 byte"))?;
        let b = decode_val(chunk[1]).ok_or_else(|| invalid("invalid base64 byte"))?;
        if chunk[2] == b'=' {
            if !is_last || chunk[3] != b'=' {
                return Err(invalid("invalid base64 padding"));
            }
            out.push((a << 2) | (b >> 4));
            break;
        }
        let c = decode_val(chunk[2]).ok_or_else(|| invalid("invalid base64 byte"))?;
        out.push((a << 2) | (b >> 4));
        out.push((b << 4) | (c >> 2));
        if chunk[3] == b'=' {
            if !is_last {
                return Err(invalid("invalid base64 padding"));
            }
            break;
        }
        let d = decode_val(chunk[3]).ok_or_else(|| invalid("invalid base64 byte"))?;
        out.push((c << 6) | d);
    }
    Ok(out)
}

#[must_use]
pub fn encode_base64(data: &[u8]) -> String {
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

pub fn handle_multimodal_process(
    req: &MultimodalV4ProcessRequest,
) -> Result<MultimodalV4ProcessResponse, AuthorityError> {
    let fmt = req.format.trim().to_ascii_lowercase();
    let policy = req.policy_name.as_deref().or(Some("hipaa_safe_harbor"));
    let latched = LatchedTextScrubber::new_checked(policy, req.scrub)?;
    let scrubber = |s: &str| latched.scrub(s);
    let noop = |s: &str| s.to_owned();
    let scrub_fn: &dyn Fn(&str) -> String = if req.scrub { &scrubber } else { &noop };

    let raw_bytes = match req
        .base64_payload
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        Some(b64) => decode_base64(b64)?,
        None => req.text.as_deref().unwrap_or("").as_bytes().to_vec(),
    };
    if raw_bytes.len() > MAX_MULTIMODAL_INPUT_BYTES {
        return Err(invalid("input payload exceeds 32 MiB limit"));
    }

    let mut resp = match fmt.as_str() {
        "msg" => {
            refuse_outlook_msg_gpl3("input.msg", &raw_bytes).map_err(|e| invalid(e.message))?;
            unreachable!("msg format always refuses")
        }
        "html" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let extracted = extract_html_text(&txt);
            let scrubbed = scrub_fn(&extracted);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: extracted,
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec!["script_style_template".to_owned()],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "markdown" | "asciidoc" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let extracted = extract_markdown_text(&txt);
            let scrubbed = scrub_fn(&extracted);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: extracted,
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: Vec::new(),
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "rtf" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let extracted = extract_rtf_text(&txt);
            let scrubbed = scrub_rtf_info_and_text(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: extracted,
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec!["rtf.info".to_owned()],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "eml" => {
            refuse_outlook_msg_gpl3("email.eml", &raw_bytes).map_err(|e| invalid(e.message))?;
            let txt = String::from_utf8_lossy(&raw_bytes);
            let res = scrub_eml(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: res.body_text,
                output_sha256: sha256_prefixed(res.scrubbed_eml.as_bytes()),
                scrubbed_text: res.scrubbed_eml,
                output_base64: None,
                removed_segments: res.scrubbed_headers,
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "csv" | "tsv" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let res = scrub_tabular_csv(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(res.scrubbed_csv.as_bytes()),
                scrubbed_text: res.scrubbed_csv,
                output_base64: None,
                removed_segments: res
                    .columns
                    .into_iter()
                    .filter(|c| c.action != "keep")
                    .map(|c| format!("{}:{}", c.name, c.action))
                    .collect(),
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "chatlog_jsonl" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let scrubbed = scrub_chatlog_jsonl(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec!["speaker_pseudonym".to_owned()],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "vcard" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let scrubbed = scrub_vcard(&txt);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec!["vcard_phi".to_owned()],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "ical" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let scrubbed = scrub_ical(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec!["ical_attendee".to_owned()],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "vtt" | "srt" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let scrubbed = scrub_subtitles_vtt_srt(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec!["caption_speakers".to_owned()],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "ooxml_zip" | "docx" | "xlsx" | "pptx" | "epub" => {
            let res = scrub_ooxml_zip(&raw_bytes, scrub_fn).map_err(|e| invalid(e.message))?;
            let clean_flag = res.post_scrub_findings.is_empty();
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: res.extracted_text.clone(),
                scrubbed_text: scrub_fn(&res.extracted_text),
                output_base64: Some(encode_base64(&res.clean_zip_bytes)),
                output_sha256: sha256_prefixed(&res.clean_zip_bytes),
                removed_segments: res
                    .residual_findings
                    .iter()
                    .map(|f| f.category.clone())
                    .collect(),
                residual_findings: res
                    .post_scrub_findings
                    .into_iter()
                    .map(|f| json!(f))
                    .collect(),
                residual_clean: clean_flag,
                archive_report: None,
            })
        }
        "pdf" => {
            let res =
                preflight_and_scrub_pdf(&raw_bytes, scrub_fn).map_err(|e| invalid(e.message))?;
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: res.status,
                extracted_text: res.extracted_text.clone(),
                scrubbed_text: scrub_fn(&res.extracted_text),
                output_base64: Some(encode_base64(&res.scrubbed_pdf_bytes)),
                output_sha256: sha256_prefixed(&res.scrubbed_pdf_bytes),
                removed_segments: res.reason_codes,
                residual_findings: Vec::new(),
                residual_clean: res.residual_clean,
                archive_report: None,
            })
        }
        "hl7_aecg" | "aecg" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let (scrubbed, count) =
                scrub_hl7_aecg_xml(&txt, scrub_fn).map_err(|e| invalid(e.message))?;
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec![format!("aecg_elements:{count}")],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "wfdb" | "wfdb_hea" => {
            let txt = String::from_utf8_lossy(&raw_bytes);
            let (scrubbed, count) = scrub_wfdb_header(&txt, scrub_fn);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: "processed".to_owned(),
                extracted_text: txt.into_owned(),
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec![format!("wfdb_comments:{count}")],
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "png" | "jpeg" | "wav" | "mp3" | "edf" => {
            let rep = match fmt.as_str() {
                "png" => scrub_png_metadata(&raw_bytes),
                "jpeg" => scrub_jpeg_metadata(&raw_bytes),
                "wav" => scrub_wav_metadata(&raw_bytes),
                "mp3" => Ok(scrub_mp3_tags(&raw_bytes)),
                _ => scrub_edf_ecg_header(&raw_bytes),
            }
            .map_err(|e| invalid(e.message))?;
            Ok(MultimodalV4ProcessResponse {
                format: rep.format,
                status: "processed".to_owned(),
                extracted_text: String::new(),
                scrubbed_text: String::new(),
                output_base64: Some(encode_base64(&rep.clean_bytes)),
                output_sha256: rep.output_sha256,
                removed_segments: rep.removed_segments,
                residual_findings: Vec::new(),
                residual_clean: true,
                archive_report: None,
            })
        }
        "archive_meta" => {
            let metas: Vec<ArchiveMemberMeta> = req
                .archive_members
                .iter()
                .map(|m| ArchiveMemberMeta {
                    path: m.path.clone(),
                    compressed_size: m.compressed_size,
                    uncompressed_size: m.uncompressed_size,
                    kind: if m.kind.is_empty() {
                        "file".to_owned()
                    } else {
                        m.kind.clone()
                    },
                    link_target: m.link_target.clone(),
                })
                .collect();
            let rep = evaluate_archive_members(&metas, &ArchiveSafetyPolicy::default());
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: format!("{:?}", rep.decision).to_ascii_lowercase(),
                extracted_text: String::new(),
                scrubbed_text: String::new(),
                output_base64: None,
                output_sha256: sha256_prefixed(
                    serde_json::to_string(&rep).unwrap_or_default().as_bytes(),
                ),
                removed_segments: rep.reasons.iter().map(|r| format!("{r:?}")).collect(),
                residual_findings: Vec::new(),
                residual_clean: rep.reasons.is_empty(),
                archive_report: Some(json!(rep)),
            })
        }
        "tesseract_ocr" => {
            let ocr = run_sanitized_local_tesseract(&raw_bytes, None);
            let scrubbed = scrub_fn(&ocr.extracted_text);
            Ok(MultimodalV4ProcessResponse {
                format: fmt,
                status: if ocr.available { "ok" } else { "unavailable" }.to_owned(),
                extracted_text: ocr.extracted_text,
                output_sha256: sha256_prefixed(scrubbed.as_bytes()),
                scrubbed_text: scrubbed,
                output_base64: None,
                removed_segments: vec![ocr.reason],
                residual_findings: Vec::new(),
                residual_clean: ocr.available,
                archive_report: None,
            })
        }
        other => Err(invalid(format!("unsupported multimodal format `{other}`"))),
    }?;
    latched.ensure_ok()?;
    if req.scrub {
        resp.extracted_text = resp.scrubbed_text.clone();
    }
    Ok(resp)
}

pub fn handle_dicom_deidentify(
    req: &DicomV4DeidentifyRequest,
) -> Result<DicomV4DeidentifyResponse, AuthorityError> {
    let raw = decode_base64(&req.base64_payload)?;
    let policy = req.policy_name.as_deref().or(Some("hipaa_safe_harbor"));
    let latched = LatchedTextScrubber::new_checked(policy, true)?;
    let scrubber = |s: &str| latched.scrub(s);
    let opts = DicomDeidentifyOptions {
        uid_hmac_secret: req
            .uid_hmac_secret
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "medscale-local-dicom-uid-v1".to_owned()),
        date_shift_days: req.date_shift_days,
        blackout_rects: req
            .blackout_rects
            .iter()
            .map(|r| PixelBlackoutRect {
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
            })
            .collect(),
        retain_safe_private_creators: req.retain_safe_private_creators.clone(),
    };
    let rep = deidentify_dicom_part10(&raw, &opts, &scrubber).map_err(|e| invalid(e.message))?;
    latched.ensure_ok()?;
    Ok(DicomV4DeidentifyResponse {
        transfer_syntax_uid: rep.transfer_syntax_uid,
        explicit_vr_dataset: rep.explicit_vr_dataset,
        tags_scrubbed: rep.tags_scrubbed,
        uids_remapped: rep.uids_remapped,
        sr_items_scrubbed: rep.sr_items_scrubbed,
        blackout_regions_applied: rep.blackout_regions_applied,
        safe_private_tags_retained: rep.safe_private_tags_retained,
        burned_in_annotation_cleared: rep.burned_in_annotation_cleared,
        residual_clean: rep.residual_clean,
        input_sha256: rep.input_sha256,
        output_sha256: rep.output_sha256,
        output_base64: encode_base64(&rep.scrubbed_bytes),
    })
}

pub fn handle_interop_process(
    req: &InteropV4ProcessRequest,
) -> Result<InteropV4ProcessResponse, AuthorityError> {
    let op = req.operation.trim().to_ascii_lowercase();
    let policy = req.policy_name.as_deref().or(Some("hipaa_safe_harbor"));
    let latched = LatchedTextScrubber::new_checked(policy, true)?;
    let scrubber = |s: &str| latched.scrub(s);
    let resp = match op.as_str() {
        "bridge_check" => {
            let bridge = req.bridge_name.as_deref().unwrap_or("");
            check_external_bridge_license(bridge).map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "allowed".to_owned(),
                result: json!({"bridge": bridge, "status": "allowed"}),
                warnings: Vec::new(),
                redaction_count: 0,
            })
        }
        "fhir_deidentify" => {
            let rep = fhir_deidentify_resource(&req.payload, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "deidentified".to_owned(),
                result: json!({
                    "resource": rep.resource,
                    "operation_outcome": rep.operation_outcome,
                }),
                warnings: Vec::new(),
                redaction_count: rep.modified_paths,
            })
        }
        "fhir_integrity" => {
            let rep = check_us_core_and_bundle_integrity(&req.payload);
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: if rep.valid { "valid" } else { "invalid" }.to_owned(),
                warnings: rep.us_core_warnings.clone(),
                redaction_count: rep.dangling_paths.len(),
                result: json!(rep),
            })
        }
        "smart_audit" => {
            let rep = audit_smart_scopes(
                req.workflow_id.as_deref().unwrap_or("default"),
                &req.required_scopes,
                &req.declared_scopes,
            );
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: rep.status.clone(),
                warnings: rep.excessive_scopes.clone(),
                redaction_count: rep.missing_scopes.len() + rep.excessive_scopes.len(),
                result: json!(rep),
            })
        }
        "hl7v2_redact" => {
            let msg = req.raw_text.as_deref().unwrap_or("");
            let rep = redact_hl7v2(msg, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "redacted".to_owned(),
                redaction_count: rep.scrubbed_fields,
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        "cda_redact" => {
            let xml = req.raw_text.as_deref().unwrap_or("");
            let rep = redact_cda_xml(xml, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "redacted".to_owned(),
                redaction_count: rep.elements_scrubbed,
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        "x12_redact" => {
            let msg = req.raw_text.as_deref().unwrap_or("");
            let rep = redact_x12_edi(msg).map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "redacted".to_owned(),
                redaction_count: rep.redaction_count,
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        "fhir_r5_deidentify" => {
            let rep = fhir_r5_deidentify_resource(&req.payload, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "deidentified".to_owned(),
                result: json!({
                    "resource": rep.resource,
                    "operation_outcome": rep.operation_outcome,
                }),
                warnings: Vec::new(),
                redaction_count: rep.modified_paths,
            })
        }
        "fhir_bulk_ndjson" => {
            let raw = req.raw_text.as_deref().unwrap_or("");
            let rep = scrub_fhir_bulk_ndjson(raw, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "deidentified".to_owned(),
                redaction_count: rep.modified_paths,
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        "dhis2_project" => {
            let rep = project_dhis2_payload(&req.payload, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "projected".to_owned(),
                redaction_count: rep.cells_suppressed,
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        "openehr_scrub" => {
            let rep = scrub_openehr_composition(&req.payload, req.date_shift_days, &scrubber)
                .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "scrubbed".to_owned(),
                redaction_count: rep.scrubbed_nodes,
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        "omop_project" => {
            let rep = project_fhir_bundle_to_omop_v54(
                &req.payload,
                req.date_shift_days,
                req.reference_year.unwrap_or(2026),
                &scrubber,
            )
            .map_err(|e| invalid(e.message))?;
            Ok(InteropV4ProcessResponse {
                operation: op,
                status: "projected".to_owned(),
                redaction_count: rep.person.len() + rep.note.len(),
                warnings: Vec::new(),
                result: json!(rep),
            })
        }
        other => Err(invalid(format!("unsupported interop operation `{other}`"))),
    }?;
    latched.ensure_ok()?;
    Ok(resp)
}

pub fn handle_agent_govern(
    req: &AgentV4GovernRequest,
) -> Result<AgentV4GovernResponse, AuthorityError> {
    let op = req.operation.trim().to_ascii_lowercase();
    match op.as_str() {
        "validate_graph" => {
            let nodes: Vec<ActionNodeInput> = req
                .nodes
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid ActionNodeInput: {e}")))?;
            let rep = validate_action_graph(&nodes).map_err(|e| invalid(e.message))?;
            Ok(AgentV4GovernResponse {
                operation: op,
                allowed: rep.valid,
                result: json!(rep),
            })
        }
        "check_phase" => {
            let cur = ActionPhase::parse(req.current_phase.as_deref().unwrap_or(""))
                .map_err(|e| invalid(e.message))?;
            let tgt = ActionPhase::parse(req.target_phase.as_deref().unwrap_or(""))
                .map_err(|e| invalid(e.message))?;
            match validate_action_transition(cur, tgt, req.reviewed) {
                Ok(()) => Ok(AgentV4GovernResponse {
                    operation: op,
                    allowed: true,
                    result: json!({"status": "allowed"}),
                }),
                Err(e) => Ok(AgentV4GovernResponse {
                    operation: op,
                    allowed: false,
                    result: json!({"status": "denied", "reason": e.message}),
                }),
            }
        }
        "issue_token" => {
            let digest = req.action_digest.as_deref().unwrap_or("");
            let role = req
                .reviewer_role
                .as_deref()
                .unwrap_or("role:medscale.clinical/clinician-reviewer@1.0.0");
            let generated_nonce;
            let nonce = match req.nonce.as_deref() {
                Some(n) if !n.trim().is_empty() => n,
                _ => {
                    generated_nonce = generate_hex_id("nonce_");
                    &generated_nonce
                }
            };
            let now = now_unix_secs();
            let tok = issue_approval_token(
                &*APPROVAL_KEY,
                "medscale-local-1",
                digest,
                role,
                now,
                now.saturating_add(900),
                nonce,
            )
            .map_err(|e| invalid(e.message))?;
            Ok(AgentV4GovernResponse {
                operation: op,
                allowed: true,
                result: json!(tok),
            })
        }
        "verify_token" => {
            let val = req
                .token
                .clone()
                .ok_or_else(|| invalid("missing token object"))?;
            let tok: ApprovalToken =
                serde_json::from_value(val).map_err(|e| invalid(format!("invalid token: {e}")))?;
            let digest = req
                .action_digest
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| invalid("missing action_digest for token verification"))?;
            let role = req
                .reviewer_role
                .as_deref()
                .unwrap_or("role:medscale.clinical/clinician-reviewer@1.0.0");
            let now = now_unix_secs();
            let mut guard = APPROVAL_NONCES
                .lock()
                .map_err(|_| AuthorityError::Internal {
                    message: "approval nonce mutex poisoned".to_owned(),
                })?;
            let (ref mut nonces, ref mut expiries) = *guard;
            while let Some((exp, _)) = expiries.front() {
                if *exp <= now {
                    if let Some((_, expired_nonce)) = expiries.pop_front() {
                        nonces.remove(&expired_nonce);
                    }
                } else {
                    break;
                }
            }
            if nonces.len() >= MAX_TRACKED_APPROVAL_NONCES {
                return Err(AuthorityError::Internal {
                    message: "approval nonce capacity reached".to_owned(),
                });
            }
            match verify_and_consume_approval_token(&*APPROVAL_KEY, &tok, digest, role, now, nonces)
            {
                Ok(()) => {
                    expiries.push_back((tok.expires_at, tok.nonce.clone()));
                    Ok(AgentV4GovernResponse {
                        operation: op,
                        allowed: true,
                        result: json!({"receipt_code": "approved"}),
                    })
                }
                Err(e) => Ok(AgentV4GovernResponse {
                    operation: op,
                    allowed: false,
                    result: json!({"receipt_code": "denied", "reason": e.message}),
                }),
            }
        }
        "scan_injection" => {
            let txt = req.text.as_deref().unwrap_or("");
            let res = scan_prompt_injection(txt, req.strict);
            Ok(AgentV4GovernResponse {
                operation: op,
                allowed: !res.blocked,
                result: json!(res),
            })
        }
        "prior_auth_draft" => {
            let reqs: Vec<PriorAuthRequirementSpec> = req
                .requirements
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid prior_auth requirements: {e}")))?;
            let evs: Vec<PriorAuthEvidenceItem> = req
                .evidence
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid prior_auth evidence: {e}")))?;
            let draft = score_prior_auth_completeness(&reqs, &evs);
            Ok(AgentV4GovernResponse {
                operation: op,
                allowed: true,
                result: json!(draft),
            })
        }
        "trial_eligibility_draft" => {
            let criteria: Vec<TrialCriterionEval> = req
                .criteria
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid trial criteria: {e}")))?;
            let draft = build_trial_eligibility_review(
                req.trial_id.as_deref().unwrap_or("trial-draft"),
                &criteria,
            );
            Ok(AgentV4GovernResponse {
                operation: op,
                allowed: true,
                result: json!(draft),
            })
        }
        "workflow_snapshot" => {
            let wf = req.workflow_id.as_deref().unwrap_or("wf-clinical-draft");
            let run = req.run_id.as_deref().unwrap_or("run-1");
            let note = req.text.as_deref().unwrap_or("");
            let snap = run_governed_clinical_workflow(
                wf,
                run,
                note,
                req.receipt_digest.as_deref(),
                req.cancel,
            )
            .map_err(|e| invalid(e.message))?;
            Ok(AgentV4GovernResponse {
                operation: op,
                allowed: !snap.cancellation_requested,
                result: json!(snap),
            })
        }
        other => Err(invalid(format!(
            "unsupported agent governance op `{other}`"
        ))),
    }
}

static CONSUMED_MCP_RECEIPTS: LazyLock<Mutex<ApprovalNonceState>> =
    LazyLock::new(|| Mutex::new((BTreeSet::new(), VecDeque::new())));

pub fn handle_mcp_policy_check(
    req: &McpV4PolicyCheckRequest,
) -> Result<McpV4PolicyCheckResponse, AuthorityError> {
    let op = req.operation.trim().to_ascii_lowercase();
    match op.as_str() {
        "list_tools" => {
            let tools = default_mcp_tool_registry();
            Ok(McpV4PolicyCheckResponse {
                operation: op,
                allowed: true,
                result: json!({"tools": tools}),
            })
        }
        "validate_endpoint" => {
            let endpoint = req.endpoint.as_deref().unwrap_or("");
            let mut ips: Vec<IpAddr> = req
                .resolved_ips
                .iter()
                .map(|s| s.parse::<IpAddr>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid IP address in resolved_ips: {e}")))?;
            if ips.is_empty()
                && let Some((scheme, rest)) = endpoint.trim().split_once("://")
            {
                let scheme_lc = scheme.to_ascii_lowercase();
                let default_port = match scheme_lc.as_str() {
                    "https" => Some(443u16),
                    "http" => Some(80u16),
                    _ => None,
                };
                let authority = rest.split(&['/', '?', '#'][..]).next().unwrap_or("");
                if let Some(d_port) = default_port
                    && !authority.is_empty()
                    && !authority.contains('@')
                    && !endpoint.chars().any(char::is_control)
                    && !authority.contains('\\')
                {
                    let parsed = if authority.starts_with('[') {
                        authority.split_once(']').and_then(|(h, suffix)| {
                            let host = h.trim_start_matches('[');
                            if suffix.is_empty() {
                                Some((host, d_port))
                            } else {
                                suffix
                                    .strip_prefix(':')
                                    .and_then(|p| p.parse::<u16>().ok())
                                    .map(|port| (host, port))
                            }
                        })
                    } else if let Some((h, p)) = authority.rsplit_once(':') {
                        p.parse::<u16>().ok().map(|port| (h, port))
                    } else {
                        Some((authority, d_port))
                    };
                    if let Some((host, port)) = parsed {
                        if let Ok(ip) = host.parse::<IpAddr>() {
                            ips.push(ip);
                        } else if let Ok(addrs) = (host, port).to_socket_addrs() {
                            ips.extend(addrs.map(|sa| sa.ip()));
                        }
                    }
                }
            }
            match validate_upstream_endpoint(
                endpoint,
                &ips,
                &req.allowed_origins,
                req.allow_loopback,
            ) {
                Ok(v) => Ok(McpV4PolicyCheckResponse {
                    operation: op,
                    allowed: true,
                    result: v,
                }),
                Err(e) => Ok(McpV4PolicyCheckResponse {
                    operation: op,
                    allowed: false,
                    result: json!({"allowed": false, "reason": e.message}),
                }),
            }
        }
        "issue_consent" => {
            let now = now_unix_secs();
            let rcpt_id = generate_hex_id("rcpt-");
            let rcpt = issue_consent_receipt(
                &*MCP_CONSENT_KEY,
                "mcp-key-1",
                &rcpt_id,
                req.client.as_deref().unwrap_or("medscale-cli"),
                req.tool.as_deref().unwrap_or("medscale.privacy.deidentify"),
                "medscale://mcp",
                req.scope.as_deref().unwrap_or("mcp:state-changing"),
                &req.arguments,
                now,
                now.saturating_add(300),
            )
            .map_err(|e| invalid(e.message))?;
            Ok(McpV4PolicyCheckResponse {
                operation: op,
                allowed: true,
                result: json!(rcpt),
            })
        }
        "verify_consent" => {
            let val = req
                .receipt
                .clone()
                .ok_or_else(|| invalid("missing consent receipt"))?;
            let rcpt: McpConsentReceipt = serde_json::from_value(val)
                .map_err(|e| invalid(format!("invalid receipt: {e}")))?;
            if let Some(expected_tool) =
                req.tool.as_deref().map(str::trim).filter(|t| !t.is_empty())
                && rcpt.tool != expected_tool
            {
                return Ok(McpV4PolicyCheckResponse {
                    operation: op,
                    allowed: false,
                    result: json!({
                        "verified": false,
                        "reason": format!(
                            "consent receipt is bound to `{}` rather than `{expected_tool}`",
                            rcpt.tool
                        ),
                    }),
                });
            }
            let now = now_unix_secs();
            match verify_consent_receipt(&*MCP_CONSENT_KEY, &rcpt, &req.arguments, now) {
                Ok(()) => {
                    let mut guard = CONSUMED_MCP_RECEIPTS
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    let (seen, order) = &mut *guard;
                    while order.front().is_some_and(|(exp, _)| {
                        *exp < now || seen.len() >= MAX_TRACKED_APPROVAL_NONCES
                    }) {
                        let (_, old_id) = order.pop_front().expect("front");
                        seen.remove(&old_id);
                    }
                    if !seen.insert(rcpt.receipt_id.clone()) {
                        return Ok(McpV4PolicyCheckResponse {
                            operation: op,
                            allowed: false,
                            result: json!({
                                "verified": false,
                                "reason": "consent receipt already consumed (replay blocked)",
                            }),
                        });
                    }
                    order.push_back((rcpt.expires_at, rcpt.receipt_id.clone()));
                    Ok(McpV4PolicyCheckResponse {
                        operation: op,
                        allowed: true,
                        result: json!({"verified": true, "receipt_id": rcpt.receipt_id}),
                    })
                }
                Err(e) => Ok(McpV4PolicyCheckResponse {
                    operation: op,
                    allowed: false,
                    result: json!({"verified": false, "reason": e.message}),
                }),
            }
        }
        other => Err(invalid(format!("unsupported MCP policy op `{other}`"))),
    }
}

pub fn handle_eval_run(req: &EvalV4RunRequest) -> Result<EvalV4RunResponse, AuthorityError> {
    let op = req.operation.trim().to_ascii_lowercase();
    match op.as_str() {
        "score_spans" => {
            let gold: Vec<EvalSpanItem> = req
                .gold_spans
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid gold_spans: {e}")))?;
            let pred: Vec<EvalSpanItem> = req
                .pred_spans
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid pred_spans: {e}")))?;
            let strict = evaluate_span_f1(&gold, &pred, false);
            let relaxed = evaluate_span_f1(&gold, &pred, true);
            Ok(EvalV4RunResponse {
                operation: op,
                passed: true,
                result: json!({"strict": strict, "relaxed": relaxed}),
            })
        }
        "score_relations" => {
            let gold: Vec<EvalRelationItem> = req
                .gold_relations
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid gold_relations: {e}")))?;
            let pred: Vec<EvalRelationItem> = req
                .pred_relations
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid pred_relations: {e}")))?;
            let metrics = evaluate_relation_f1(&gold, &pred);
            Ok(EvalV4RunResponse {
                operation: op,
                passed: true,
                result: json!(metrics),
            })
        }
        "calibration_ece" => {
            let pts: Vec<CalibrationPoint> = req
                .calibration_points
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid calibration_points: {e}")))?;
            let ece = compute_expected_calibration_error(&pts, req.n_bins.unwrap_or(5));
            Ok(EvalV4RunResponse {
                operation: op,
                passed: ece <= 0.25,
                result: json!({"ece": ece, "count": pts.len()}),
            })
        }
        "leakage_check" => {
            let overlap = check_split_overlap_leakage(&req.train_texts, &req.eval_texts);
            Ok(EvalV4RunResponse {
                operation: op,
                passed: overlap == 0,
                result: json!({"overlap_count": overlap}),
            })
        }
        "dua_path_guard" => {
            let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .and_then(|p| p.parent())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            let ds = req.dataset_name.as_deref().unwrap_or("n2c2-2018");
            let cand = PathBuf::from(req.dataset_path.as_deref().unwrap_or(""));
            match validate_dua_dataset_path(ds, &cand, &repo_root, req.network_fetch) {
                Ok(()) => Ok(EvalV4RunResponse {
                    operation: op,
                    passed: true,
                    result: json!({"dataset": ds, "status": "outside_repo_ok"}),
                }),
                Err(e) => Ok(EvalV4RunResponse {
                    operation: op,
                    passed: false,
                    result: json!({"dataset": ds, "status": "blocked", "reason": e.message}),
                }),
            }
        }
        "terminology_guard" => {
            let term = req.terminology_name.as_deref().unwrap_or("");
            match check_restricted_terminology_bundle(term) {
                Ok(()) => Ok(EvalV4RunResponse {
                    operation: op,
                    passed: true,
                    result: json!({"terminology": term, "status": "allowed"}),
                }),
                Err(e) => Ok(EvalV4RunResponse {
                    operation: op,
                    passed: false,
                    result: json!({"terminology": term, "status": "blocked", "reason": e.message}),
                }),
            }
        }
        "bootstrap_ci" => {
            let rep = compute_bootstrap_ci(
                &req.metric_scores,
                req.resamples.unwrap_or(500),
                req.seed.unwrap_or(42),
            )
            .map_err(|e| invalid(e.message))?;
            Ok(EvalV4RunResponse {
                operation: op,
                passed: true,
                result: json!(rep),
            })
        }
        "subgroup_fairness" => {
            let groups: Vec<SubgroupMetricsInput> = req
                .subgroups
                .iter()
                .cloned()
                .map(serde_json::from_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| invalid(format!("invalid subgroup metrics: {e}")))?;
            let max_gap = req.max_gap.unwrap_or(0.10);
            let rep =
                evaluate_subgroup_fairness(&groups, max_gap).map_err(|e| invalid(e.message))?;
            Ok(EvalV4RunResponse {
                operation: op,
                passed: rep.passes_threshold,
                result: json!(rep),
            })
        }
        other => Err(invalid(format!("unsupported eval op `{other}`"))),
    }
}

fn map_skill_error(err: SkillError) -> AuthorityError {
    match err {
        SkillError::PathEscape(m) => invalid(format!("skill path security check failed: {m}")),
        other => invalid(other.to_string()),
    }
}

enum SkillsSource {
    Root(PathBuf),
    Bundled,
}

fn resolve_skills_source(explicit: Option<&str>) -> Result<SkillsSource, AuthorityError> {
    if let Some(raw) = explicit {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(invalid("skills_root cannot be empty"));
        }
        return Ok(SkillsSource::Root(PathBuf::from(trimmed)));
    }
    if let Some(env_root) = std::env::var_os("MEDSCALE_SKILLS_ROOT")
        && !env_root.is_empty()
    {
        return Ok(SkillsSource::Root(PathBuf::from(env_root)));
    }
    for base in std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .into_iter()
    {
        for ancestor in base.ancestors() {
            for rel in ["integrations/medscale-skills", "skills"] {
                let candidate = ancestor.join(rel);
                if candidate.join("packs").join("manifest.json").is_file() {
                    return Ok(SkillsSource::Root(candidate));
                }
            }
        }
    }
    Ok(SkillsSource::Bundled)
}

/// Governed discovery, inspection, and deterministic execution for local
/// `medscale-skills` packs and `SKILL.md` skills.
pub fn handle_skills_execute(req: &SkillsV4Request) -> Result<SkillsV4Response, AuthorityError> {
    let op = req.operation.trim();
    let source = resolve_skills_source(req.skills_root.as_deref())?;
    match op {
        "list_packs" => {
            let catalog = match &source {
                SkillsSource::Root(root) => discover_skills(root),
                SkillsSource::Bundled => discover_bundled_skills(),
            }
            .map_err(map_skill_error)?;
            Ok(SkillsV4Response {
                operation: "list_packs".to_owned(),
                allowed: true,
                result: json!({
                    "manifest_version": catalog.manifest_version,
                    "total_packs": catalog.total_packs,
                    "total_skills": catalog.total_skills,
                    "packs": catalog.packs,
                }),
            })
        }
        "list_skills" => {
            let catalog = match &source {
                SkillsSource::Root(root) => discover_skills(root),
                SkillsSource::Bundled => discover_bundled_skills(),
            }
            .map_err(map_skill_error)?;
            let pack_filter = req.pack.as_deref().map(str::trim).filter(|s| !s.is_empty());
            let filtered: Vec<_> = catalog
                .skills
                .into_iter()
                .filter(|s| {
                    pack_filter.is_none_or(|p| s.packs.iter().any(|sp| sp.eq_ignore_ascii_case(p)))
                })
                .collect();
            Ok(SkillsV4Response {
                operation: "list_skills".to_owned(),
                allowed: true,
                result: json!({
                    "total": filtered.len(),
                    "skills": filtered,
                }),
            })
        }
        "inspect_skill" => {
            let slug = req
                .slug
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| invalid("slug is required for inspect_skill"))?;
            let detail = match &source {
                SkillsSource::Root(root) => inspect_skill(root, slug),
                SkillsSource::Bundled => inspect_bundled_skill(slug),
            }
            .map_err(map_skill_error)?;
            Ok(SkillsV4Response {
                operation: "inspect_skill".to_owned(),
                allowed: true,
                result: json!(detail),
            })
        }
        "execute_skill" => {
            let slug = req
                .slug
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| invalid("slug is required for execute_skill"))?;
            let out = match &source {
                SkillsSource::Root(root) => {
                    run_clinical_skill(root, slug, req.text.as_deref(), req.policy_name.as_deref())
                }
                SkillsSource::Bundled => {
                    execute_bundled_skill(slug, req.text.as_deref(), req.policy_name.as_deref())
                }
            }
            .map_err(map_skill_error)?;
            Ok(SkillsV4Response {
                operation: "execute_skill".to_owned(),
                allowed: true,
                result: json!(out),
            })
        }
        other => Err(invalid(format!("unsupported skills op `{other}`"))),
    }
}

#[cfg(test)]
mod chunk_scrub_tests {
    use super::*;

    #[test]
    fn split_scrub_chunks_handles_multibyte_whitespace_and_preserves_phi_cue() {
        let mut s = "x".repeat(SCRUB_CHUNK_MAX_BYTES - 16);
        s.push_str("\u{00A0}Patient: Jane Doe\u{2003}end ");
        s.push_str(&"y".repeat(256));
        let chunks = split_scrub_chunks(&s);
        assert!(chunks.len() >= 2);
        assert!(
            chunks.iter().any(|c| c.contains("Patient: Jane Doe")),
            "label and PHI name must stay in the same chunk: {chunks:?}"
        );

        let scrubber = LatchedTextScrubber::new_checked(None, true).unwrap();
        let scrubbed = scrubber.scrub(&s);
        scrubber.ensure_ok().unwrap();
        assert!(!scrubbed.contains("Jane Doe"), "scrubbed leaked name");
    }
}
