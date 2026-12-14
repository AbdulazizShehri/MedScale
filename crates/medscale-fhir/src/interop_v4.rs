//! MedScale v4 healthcare interoperability engine:
//! - FHIR R4 `$de-identify`, US Core & Bundle reference integrity
//! - SMART on FHIR v1/v2 scope grammar & least-privilege audit
//! - HL7v2 (`MSH`/`PID`/`NK1`/`PV1`/`OBR`/`OBX`/`NTE`) parser & scrubber
//! - C-CDA XML header & section narrative scrubber
//! - X12 837/835 EDI subscriber/patient scrubber
//! - OMOP CDM v5.4 Safe Harbor projection (<=89 age cap & date-shift)
//! - Quarantine refusal for GPL-2.0 (`sdcMicro`) & Elastic-2.0 (`MedCAT`)

use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::BuildHasher;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use roxmltree::Document;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

static FHIR_SALT_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_fhir_run_salt() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = FHIR_SALT_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let entropy_a = RandomState::new().hash_one((nanos, seq, pid));
    let entropy_b = RandomState::new().hash_one((entropy_a, seq));
    sha256_hex(format!("{nanos}:{seq}:{pid}:{entropy_a:016x}:{entropy_b:016x}").as_bytes())[..16]
        .to_owned()
}

fn current_utc_year() -> i32 {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        .unwrap_or(0);
    days_to_civil(days).0
}

fn cap_hipaa_safe_harbor_birthdate(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if trimmed.len() >= 4
        && trimmed.as_bytes()[..4].iter().all(u8::is_ascii_digit)
        && let Ok(birth_year) = trimmed[..4].parse::<i32>()
    {
        let ref_year = current_utc_year();
        if ref_year.saturating_sub(birth_year) >= 90 {
            return (format!("{:04}-01-01", ref_year - 90), true);
        }
    }
    (trimmed.to_owned(), false)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteropErrorKind {
    InvalidInput,
    BlockedExternalRights,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{kind:?}: {message}")]
pub struct InteropError {
    pub kind: InteropErrorKind,
    pub message: String,
}

impl InteropError {
    #[must_use]
    pub fn new(kind: InteropErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

/// Explicitly refuses non-permissive external bridges quarantined per NOTICE policy.
pub fn check_external_bridge_license(bridge: &str) -> Result<(), InteropError> {
    let norm = bridge.trim().to_ascii_lowercase();
    if norm.contains("sdcmicro") {
        return Err(InteropError::new(
            InteropErrorKind::BlockedExternalRights,
            "sdcMicro bridge is excluded (GPL-2.0-or-later license); use built-in Apache-2.0 MedScale risk engine",
        ));
    }
    if norm.contains("medcat") {
        return Err(InteropError::new(
            InteropErrorKind::BlockedExternalRights,
            "MedCAT bridge is excluded (Elastic License 2.0 non-OSI); use built-in Apache-2.0 MedScale clinical NLP",
        ));
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for &b in &digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

fn civil_to_days(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(y) - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_to_civil(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let yr = y + if m <= 2 { 1 } else { 0 };
    (yr as i32, m as u32, d as u32)
}

fn is_valid_iso_time_suffix(suffix: &str) -> bool {
    if suffix.is_empty() {
        return true;
    }
    let b = suffix.as_bytes();
    if !matches!(b[0], b'T' | b't' | b' ') {
        return false;
    }
    // At least `THH:MM`
    if b.len() < 6
        || !b[1..3].iter().all(u8::is_ascii_digit)
        || b[3] != b':'
        || !b[4..6].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let hh: u8 = suffix[1..3].parse().unwrap_or(99);
    let mm: u8 = suffix[4..6].parse().unwrap_or(99);
    if hh > 23 || mm > 59 {
        return false;
    }
    let mut idx = 6usize;
    if idx < b.len() && b[idx] == b':' {
        if b.len() < idx + 3 || !b[idx + 1..idx + 3].iter().all(u8::is_ascii_digit) {
            return false;
        }
        let ss: u8 = suffix[idx + 1..idx + 3].parse().unwrap_or(99);
        if ss > 60 {
            return false;
        }
        idx += 3;
        if idx < b.len() && matches!(b[idx], b'.' | b',') {
            idx += 1;
            let frac_start = idx;
            while idx < b.len() && b[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx == frac_start {
                return false;
            }
        }
    }
    if idx == b.len() {
        return true;
    }
    if matches!(b[idx], b'Z' | b'z') {
        return idx + 1 == b.len();
    }
    if matches!(b[idx], b'+' | b'-') {
        let rest = &b[idx + 1..];
        if rest.len() == 5
            && rest[0..2].iter().all(u8::is_ascii_digit)
            && rest[2] == b':'
            && rest[3..5].iter().all(u8::is_ascii_digit)
        {
            let oh = (rest[0] - b'0') * 10 + (rest[1] - b'0');
            let om = (rest[3] - b'0') * 10 + (rest[4] - b'0');
            return oh <= 23 && om <= 59;
        }
        if rest.len() == 4 && rest.iter().all(u8::is_ascii_digit) {
            let oh = (rest[0] - b'0') * 10 + (rest[1] - b'0');
            let om = (rest[2] - b'0') * 10 + (rest[3] - b'0');
            return oh <= 23 && om <= 59;
        }
        return false;
    }
    false
}

fn shift_iso_date(raw: &str, days: i64) -> String {
    if days == 0 || raw.len() < 10 || !raw.is_char_boundary(10) {
        return raw.to_owned();
    }
    let suffix = &raw[10..];
    if !is_valid_iso_time_suffix(suffix) {
        return raw.to_owned();
    }
    let head = &raw[..10];
    let b = head.as_bytes();
    if !(b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit))
    {
        return raw.to_owned();
    }
    if let (Ok(y), Ok(m), Ok(d)) = (
        head[0..4].parse::<i32>(),
        head[5..7].parse::<u32>(),
        head[8..10].parse::<u32>(),
    ) && (1..=12).contains(&m)
        && (1..=31).contains(&d)
    {
        let (sy, sm, sd) = days_to_civil(civil_to_days(y, m, d) + days);
        return format!("{sy:04}-{sm:02}-{sd:02}{suffix}");
    }
    raw.to_owned()
}

fn shift_compact_yyyymmdd(raw: &str, days: i64) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 8
        && trimmed.as_bytes()[..8].iter().all(u8::is_ascii_digit)
        && let (Ok(y), Ok(m), Ok(d)) = (
            trimmed[0..4].parse::<i32>(),
            trimmed[4..6].parse::<u32>(),
            trimmed[6..8].parse::<u32>(),
        )
        && (1..=12).contains(&m)
        && (1..=31).contains(&d)
    {
        let (sy, sm, sd) = days_to_civil(civil_to_days(y, m, d) + days);
        return format!("{sy:04}{sm:02}{sd:02}{}", &trimmed[8..]);
    }
    raw.to_owned()
}

/* ───────────────────────── FHIR R4 $de-identify ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FhirDeidentifyReport {
    pub resource: Value,
    pub modified_paths: usize,
    pub operation_outcome: Value,
}

fn is_fhir_skip_key(key: &str) -> bool {
    matches!(
        key,
        "resourceType"
            | "id"
            | "fullUrl"
            | "reference"
            | "type"
            | "system"
            | "code"
            | "version"
            | "url"
            | "uri"
            | "profile"
            | "status"
            | "use"
            | "gender"
            | "unit"
            | "comparator"
            | "contentType"
            | "language"
            | "valueCode"
            | "valueUri"
            | "valueUrl"
            | "valueCanonical"
            | "valueId"
            | "valueOid"
            | "valueUuid"
            | "valueBase64Binary"
    )
}

fn is_fhir_temporal_key(key: &str) -> bool {
    matches!(
        key,
        "birthDate"
            | "deceasedDateTime"
            | "date"
            | "dateTime"
            | "effectiveDateTime"
            | "onsetDateTime"
            | "recordedDate"
            | "authoredOn"
            | "performedDateTime"
            | "occurrenceDateTime"
            | "abatementDateTime"
            | "collectedDateTime"
            | "created"
            | "recorded"
            | "timestamp"
            | "issued"
            | "start"
            | "end"
            | "valueDate"
            | "valueDateTime"
            | "valueInstant"
    )
}

fn deidentify_fhir_coding_item(
    node: &Value,
    run_salt: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
    modified_paths: &mut usize,
) -> Value {
    let Some(map) = node.as_object() else {
        return node.clone();
    };
    let mut out = Map::with_capacity(map.len());
    for (k, v) in map {
        if k == "display"
            && let Value::String(s) = v
        {
            let clean = scrubber(s);
            if clean != *s {
                *modified_paths += 1;
            }
            out.insert(k.clone(), Value::String(clean));
        } else if matches!(k.as_str(), "system" | "version" | "code" | "userSelected") {
            out.insert(k.clone(), v.clone());
        } else if let Value::String(s) = v {
            let clean = scrubber(s);
            if clean != *s {
                *modified_paths += 1;
            }
            out.insert(k.clone(), Value::String(clean));
        } else {
            out.insert(
                k.clone(),
                deidentify_fhir_node(
                    v,
                    &[],
                    k,
                    run_salt,
                    date_shift_days,
                    scrubber,
                    modified_paths,
                ),
            );
        }
    }
    Value::Object(out)
}

fn deidentify_fhir_coding(
    node: &Value,
    run_salt: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
    modified_paths: &mut usize,
) -> Value {
    match node {
        Value::Array(arr) => Value::Array(
            arr.iter()
                .map(|item| {
                    deidentify_fhir_coding_item(
                        item,
                        run_salt,
                        date_shift_days,
                        scrubber,
                        modified_paths,
                    )
                })
                .collect(),
        ),
        Value::Object(_) => {
            deidentify_fhir_coding_item(node, run_salt, date_shift_days, scrubber, modified_paths)
        }
        other => other.clone(),
    }
}

fn deidentify_fhir_meta(
    node: &Value,
    run_salt: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
    modified_paths: &mut usize,
) -> Value {
    let Some(map) = node.as_object() else {
        return node.clone();
    };
    let mut out = Map::with_capacity(map.len());
    for (k, v) in map {
        match (k.as_str(), v) {
            ("source", Value::String(s)) => {
                let clean = scrubber(s);
                if clean != *s {
                    *modified_paths += 1;
                    out.insert(k.clone(), Value::String("urn:medscale:redacted".to_owned()));
                } else {
                    out.insert(k.clone(), Value::String(clean));
                }
            }
            ("lastUpdated", Value::String(s)) => {
                let next = if date_shift_days != 0 {
                    let shifted = shift_iso_date(s, date_shift_days);
                    if shifted == *s { scrubber(s) } else { shifted }
                } else {
                    scrubber(s)
                };
                if next != *s {
                    *modified_paths += 1;
                }
                out.insert(k.clone(), Value::String(next));
            }
            ("tag" | "security", _) => {
                out.insert(
                    k.clone(),
                    deidentify_fhir_coding(v, run_salt, date_shift_days, scrubber, modified_paths),
                );
            }
            ("versionId" | "profile", _) => {
                out.insert(k.clone(), v.clone());
            }
            _ => {
                out.insert(
                    k.clone(),
                    deidentify_fhir_node(
                        v,
                        &[],
                        k,
                        run_salt,
                        date_shift_days,
                        scrubber,
                        modified_paths,
                    ),
                );
            }
        }
    }
    Value::Object(out)
}

fn deidentify_fhir_node(
    node: &Value,
    path: &[&str],
    parent_key: &str,
    run_salt: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
    modified_paths: &mut usize,
) -> Value {
    let parent_container = path.last().copied().unwrap_or("");
    let in_name = path.contains(&"name");
    let in_address = path.contains(&"address");
    let in_attachment = path.contains(&"attachment") || path.contains(&"photo");
    let in_identifier_or_telecom = matches!(parent_container, "identifier" | "telecom");

    match node {
        Value::Object(map) => {
            let mut out = Map::with_capacity(map.len());
            for (k, v) in map {
                if k == "coding" {
                    out.insert(
                        k.clone(),
                        deidentify_fhir_coding(
                            v,
                            run_salt,
                            date_shift_days,
                            scrubber,
                            modified_paths,
                        ),
                    );
                    continue;
                }
                if k == "meta" {
                    out.insert(
                        k.clone(),
                        deidentify_fhir_meta(
                            v,
                            run_salt,
                            date_shift_days,
                            scrubber,
                            modified_paths,
                        ),
                    );
                    continue;
                }
                if in_attachment && matches!(k.as_str(), "data" | "title" | "url") {
                    let red = if k == "data" {
                        "[REDACTED:ATTACHMENT_B64]"
                    } else {
                        "[REDACTED:ATTACHMENT]"
                    };
                    *modified_paths += 1;
                    out.insert(k.clone(), Value::String(red.to_owned()));
                    continue;
                }
                if is_fhir_skip_key(k) {
                    out.insert(k.clone(), v.clone());
                    continue;
                }
                if (in_name
                    && matches!(
                        k.as_str(),
                        "family" | "given" | "prefix" | "suffix" | "text"
                    ))
                    || matches!(k.as_str(), "family" | "given")
                        && matches!(v, Value::String(_) | Value::Array(_))
                {
                    let masked = match v {
                        Value::String(_) => Value::String("[REDACTED:NAME]".to_owned()),
                        Value::Array(items) => Value::Array(
                            items
                                .iter()
                                .map(|_| Value::String("[REDACTED:NAME]".to_owned()))
                                .collect(),
                        ),
                        _ => v.clone(),
                    };
                    *modified_paths += 1;
                    out.insert(k.clone(), masked);
                    continue;
                }
                if in_address
                    && matches!(
                        k.as_str(),
                        "line" | "city" | "district" | "state" | "postalCode" | "country" | "text"
                    )
                    && matches!(v, Value::String(_) | Value::Array(_))
                {
                    let masked = match v {
                        Value::String(_) => Value::String("[REDACTED:ADDRESS]".to_owned()),
                        Value::Array(items) => Value::Array(
                            items
                                .iter()
                                .map(|_| Value::String("[REDACTED:ADDRESS]".to_owned()))
                                .collect(),
                        ),
                        _ => v.clone(),
                    };
                    *modified_paths += 1;
                    out.insert(k.clone(), masked);
                    continue;
                }
                let mut next_path = path.to_vec();
                if matches!(v, Value::Object(_) | Value::Array(_)) {
                    next_path.push(k.as_str());
                }
                out.insert(
                    k.clone(),
                    deidentify_fhir_node(
                        v,
                        &next_path,
                        k,
                        run_salt,
                        date_shift_days,
                        scrubber,
                        modified_paths,
                    ),
                );
            }
            if out.contains_key("resourceType")
                && let Some(Value::String(rt)) = out.get("resourceType")
                && rt != "OperationOutcome"
            {
                let sec = json!({
                    "system": "http://terminology.hl7.org/CodeSystem/v3-ObservationValue",
                    "code": if date_shift_days != 0 { "PSEUDED" } else { "REDACTED" }
                });
                let meta_entry = out.entry("meta".to_owned()).or_insert_with(|| json!({}));
                if let Some(meta_obj) = meta_entry.as_object_mut() {
                    let tags = meta_obj
                        .entry("security".to_owned())
                        .or_insert_with(|| json!([]));
                    if let Some(arr) = tags.as_array_mut()
                        && !arr.iter().any(|x| x == &sec)
                    {
                        arr.push(sec);
                    }
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(
            arr.iter()
                .map(|v| {
                    deidentify_fhir_node(
                        v,
                        path,
                        parent_key,
                        run_salt,
                        date_shift_days,
                        scrubber,
                        modified_paths,
                    )
                })
                .collect(),
        ),
        Value::String(s) => {
            if parent_key == "birthDate" {
                let (capped, was_capped) = cap_hipaa_safe_harbor_birthdate(s);
                let result = if was_capped {
                    capped
                } else if date_shift_days != 0 {
                    let shifted = shift_iso_date(&capped, date_shift_days);
                    if shifted == capped {
                        scrubber(&capped)
                    } else {
                        shifted
                    }
                } else {
                    scrubber(&capped)
                };
                if result != *s {
                    *modified_paths += 1;
                }
                Value::String(result)
            } else if is_fhir_temporal_key(parent_key) && date_shift_days != 0 {
                let shifted = shift_iso_date(s, date_shift_days);
                let result = if shifted == *s { scrubber(s) } else { shifted };
                if result != *s {
                    *modified_paths += 1;
                }
                Value::String(result)
            } else if parent_key == "value" && in_identifier_or_telecom {
                let salted = format!("{run_salt}:{s}");
                let hashed = format!("ID_{}", &sha256_hex(salted.as_bytes())[..12]);
                *modified_paths += 1;
                Value::String(hashed)
            } else {
                let clean = scrubber(s);
                if clean != *s {
                    *modified_paths += 1;
                }
                Value::String(clean)
            }
        }
        other => other.clone(),
    }
}

pub fn fhir_deidentify_resource(
    payload: &Value,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<FhirDeidentifyReport, InteropError> {
    let run_salt = next_fhir_run_salt();
    fhir_deidentify_resource_with_salt(payload, date_shift_days, &run_salt, scrubber)
}

fn fhir_deidentify_resource_with_salt(
    payload: &Value,
    date_shift_days: i64,
    run_salt: &str,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<FhirDeidentifyReport, InteropError> {
    if !payload.is_object() {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "FHIR payload must be a JSON object",
        ));
    }
    let mut modified_paths = 0usize;
    let resource = deidentify_fhir_node(
        payload,
        &[],
        "",
        run_salt,
        date_shift_days,
        scrubber,
        &mut modified_paths,
    );
    let outcome = json!({
        "resourceType": "OperationOutcome",
        "issue": [{
            "severity": "information",
            "code": "informational",
            "diagnostics": format!("medscale.$de-identify transformed {modified_paths} element(s)")
        }]
    });
    Ok(FhirDeidentifyReport {
        resource,
        modified_paths,
        operation_outcome: outcome,
    })
}

/* ───────────────────────── US Core & Bundle Reference Integrity ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FhirIntegrityReport {
    pub valid: bool,
    pub entry_count: usize,
    pub reference_count: usize,
    pub dangling_paths: Vec<String>,
    pub us_core_warnings: Vec<String>,
}

fn collect_references(val: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match val {
        Value::Object(map) => {
            for (k, v) in map {
                let next_path = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                if k == "reference"
                    && let Value::String(r) = v
                {
                    out.push((next_path, r.clone()));
                } else {
                    collect_references(v, &next_path, out);
                }
            }
        }
        Value::Array(arr) => {
            for (idx, item) in arr.iter().enumerate() {
                collect_references(item, &format!("{path}[{idx}]"), out);
            }
        }
        _ => {}
    }
}

#[must_use]
pub fn check_us_core_and_bundle_integrity(bundle: &Value) -> FhirIntegrityReport {
    let entries = bundle
        .get("entry")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut known_targets = BTreeSet::new();
    let mut us_core_warnings = Vec::new();
    for (idx, entry) in entries.iter().enumerate() {
        if let Some(full_url) = entry.get("fullUrl").and_then(Value::as_str) {
            known_targets.insert(full_url.to_owned());
        }
        if let Some(res) = entry.get("resource") {
            let rt = res
                .get("resourceType")
                .and_then(Value::as_str)
                .unwrap_or("");
            if let Some(id) = res.get("id").and_then(Value::as_str)
                && !rt.is_empty()
            {
                known_targets.insert(format!("{rt}/{id}"));
            }
            if let Some(contained) = res.get("contained").and_then(Value::as_array) {
                for c in contained {
                    if let Some(cid) = c.get("id").and_then(Value::as_str) {
                        known_targets.insert(format!("#{cid}"));
                    }
                }
            }
            // Minimal US Core structural requirements
            match rt {
                "Patient" => {
                    if res.get("identifier").is_none() && res.get("name").is_none() {
                        us_core_warnings.push(format!(
                            "Bundle.entry[{idx}].Patient missing identifier/name"
                        ));
                    }
                }
                "Observation" => {
                    for req in ["status", "code", "subject"] {
                        if res.get(req).is_none() {
                            us_core_warnings
                                .push(format!("Bundle.entry[{idx}].Observation missing {req}"));
                        }
                    }
                }
                "Condition" => {
                    for req in ["clinicalStatus", "code", "subject"] {
                        if res.get(req).is_none() {
                            us_core_warnings
                                .push(format!("Bundle.entry[{idx}].Condition missing {req}"));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    let mut refs = Vec::new();
    collect_references(bundle, "Bundle", &mut refs);
    let mut dangling_paths = Vec::new();
    for (path, target) in &refs {
        if !known_targets.contains(target.as_str()) {
            dangling_paths.push(path.clone());
        }
    }

    FhirIntegrityReport {
        valid: dangling_paths.is_empty(),
        entry_count: entries.len(),
        reference_count: refs.len(),
        dangling_paths,
        us_core_warnings,
    }
}

/* ───────────────────────── SMART on FHIR Scope Grammar & Audit ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SmartScopeNormalized {
    pub context: String,
    pub resource_type: Option<String>,
    pub operations: String,
    pub is_clinical: bool,
    pub canonical: String,
    #[serde(default)]
    pub query_params: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartScopeAuditReport {
    pub workflow_id: String,
    pub status: String,
    pub missing_scopes: Vec<String>,
    pub excessive_scopes: Vec<String>,
    pub invalid_scopes: Vec<String>,
}

pub fn parse_smart_scope(raw: &str) -> Result<SmartScopeNormalized, String> {
    let s = raw.trim();
    if matches!(
        s,
        "openid"
            | "profile"
            | "fhirUser"
            | "launch"
            | "launch/patient"
            | "launch/encounter"
            | "online_access"
            | "offline_access"
    ) {
        return Ok(SmartScopeNormalized {
            context: "non_clinical".to_owned(),
            resource_type: None,
            operations: String::new(),
            is_clinical: false,
            canonical: s.to_owned(),
            query_params: BTreeMap::new(),
        });
    }
    let (base, query) = s.split_once('?').unwrap_or((s, ""));
    let (ctx, rest) = base
        .split_once('/')
        .ok_or_else(|| format!("missing context slash in `{raw}`"))?;
    if !matches!(ctx, "patient" | "user" | "system") {
        return Err(format!("invalid SMART context `{ctx}`"));
    }
    let (res, ops_raw) = rest
        .split_once('.')
        .ok_or_else(|| format!("missing resource/operation dot in `{raw}`"))?;
    if res != "*"
        && (res.is_empty()
            || res.len() > 64
            || !res.starts_with(|c: char| c.is_ascii_uppercase())
            || !res.chars().all(|c| c.is_ascii_alphanumeric()))
    {
        return Err(format!("invalid SMART resource `{res}`"));
    }
    let normalized_ops = match ops_raw {
        "read" => "rs".to_owned(),
        "write" => "cud".to_owned(),
        "*" => "cruds".to_owned(),
        other => {
            if other.is_empty()
                || !other
                    .chars()
                    .all(|c| matches!(c, 'c' | 'r' | 'u' | 'd' | 's'))
            {
                return Err(format!("invalid SMART operations `{ops_raw}`"));
            }
            let mut canonical = String::new();
            for ch in ['c', 'r', 'u', 'd', 's'] {
                if other.contains(ch) {
                    canonical.push(ch);
                }
            }
            canonical
        }
    };
    let mut query_params = BTreeMap::new();
    if !query.is_empty() {
        for pair in query.split('&') {
            let (qk, qv) = pair
                .split_once('=')
                .ok_or_else(|| format!("invalid SMART query constraint `{pair}`"))?;
            if qk.is_empty() || qv.is_empty() {
                return Err(format!("empty SMART query constraint in `{raw}`"));
            }
            query_params.insert(qk.to_owned(), qv.to_owned());
        }
    }
    let canonical = if query_params.is_empty() {
        format!("{ctx}/{res}.{normalized_ops}")
    } else {
        let q_canon: Vec<String> = query_params
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        format!("{ctx}/{res}.{normalized_ops}?{}", q_canon.join("&"))
    };
    Ok(SmartScopeNormalized {
        context: ctx.to_owned(),
        resource_type: Some(res.to_owned()),
        operations: normalized_ops,
        is_clinical: true,
        canonical,
        query_params,
    })
}

fn scope_covers(granted: &SmartScopeNormalized, required: &SmartScopeNormalized) -> bool {
    if !granted.is_clinical || !required.is_clinical {
        return granted.canonical == required.canonical;
    }
    if granted.context != required.context {
        return false;
    }
    if granted.resource_type.as_deref() != Some("*")
        && granted.resource_type != required.resource_type
    {
        return false;
    }
    if !required
        .operations
        .chars()
        .all(|op| granted.operations.contains(op))
    {
        return false;
    }
    granted
        .query_params
        .iter()
        .all(|(k, v)| required.query_params.get(k) == Some(v))
}

#[must_use]
pub fn audit_smart_scopes(
    workflow_id: &str,
    required_scopes: &[String],
    declared_scopes: &[String],
) -> SmartScopeAuditReport {
    let mut invalid = Vec::new();
    let mut req_parsed = Vec::new();
    for s in required_scopes {
        match parse_smart_scope(s) {
            Ok(p) => req_parsed.push(p),
            Err(e) => invalid.push(e),
        }
    }
    let mut decl_parsed = Vec::new();
    for s in declared_scopes {
        match parse_smart_scope(s) {
            Ok(p) => decl_parsed.push(p),
            Err(e) => invalid.push(e),
        }
    }
    let missing: Vec<String> = req_parsed
        .iter()
        .filter(|r| !decl_parsed.iter().any(|d| scope_covers(d, r)))
        .map(|r| r.canonical.clone())
        .collect();
    let excessive: Vec<String> = decl_parsed
        .iter()
        .filter(|d| !req_parsed.iter().any(|r| scope_covers(r, d)))
        .map(|d| d.canonical.clone())
        .collect();

    let status = if !invalid.is_empty() {
        "invalid"
    } else if !missing.is_empty() {
        "missing"
    } else if !excessive.is_empty() {
        "excessive"
    } else {
        "pass"
    };

    SmartScopeAuditReport {
        workflow_id: workflow_id.to_owned(),
        status: status.to_owned(),
        missing_scopes: missing,
        excessive_scopes: excessive,
        invalid_scopes: invalid,
    }
}

/* ───────────────────────── HL7v2 Parser & Segment Scrubber ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hl7v2ScrubReport {
    pub segment_names: Vec<String>,
    pub redacted_message: String,
    pub scrubbed_fields: usize,
}

fn hl7_hash_leaf(leaf: &str) -> String {
    if leaf.is_empty() {
        String::new()
    } else {
        format!("[ID_NUM_HASH_{}]", &sha256_hex(leaf.as_bytes())[..12])
    }
}

pub fn redact_hl7v2(
    message: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<Hl7v2ScrubReport, InteropError> {
    let normalized = message.replace("\r\n", "\r").replace('\n', "\r");
    let raw_segs: Vec<&str> = normalized
        .split('\r')
        .filter(|s| !s.trim().is_empty())
        .collect();
    let Some(first) = raw_segs.first() else {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "empty HL7v2 message",
        ));
    };
    if first.len() < 8 || !first.starts_with("MSH") {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "HL7v2 messages must start with MSH segment",
        ));
    }
    let sep = first.as_bytes()[3] as char;
    let enc_chars = first.split(sep).nth(1).unwrap_or("^~\\&").as_bytes();
    let comp_sep = enc_chars
        .first()
        .copied()
        .filter(|&b| b != 0)
        .map_or('^', char::from);
    let rep_sep = enc_chars
        .get(1)
        .copied()
        .filter(|&b| b != 0)
        .map_or('~', char::from);
    let mut segment_names = Vec::with_capacity(raw_segs.len());
    let mut out_segs = Vec::with_capacity(raw_segs.len());
    let mut scrubbed_fields = 0usize;

    let hash_id_field = |raw: &str| -> String {
        raw.split(rep_sep)
            .map(|rep| {
                rep.split(comp_sep)
                    .map(|comp| {
                        if comp.is_empty() {
                            String::new()
                        } else {
                            hl7_hash_leaf(comp)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(&comp_sep.to_string())
            })
            .collect::<Vec<_>>()
            .join(&rep_sep.to_string())
    };

    for seg in raw_segs {
        let name: String = seg.chars().take(3).collect();
        let name = name.as_str();
        segment_names.push(name.to_owned());
        if name == "MSH" {
            out_segs.push(seg.to_owned());
            continue;
        }
        let mut fields: Vec<String> = seg.split(sep).map(str::to_owned).collect();
        let clear_idx = |flds: &mut Vec<String>, idx: usize, count: &mut usize| {
            if let Some(slot) = flds.get_mut(idx)
                && !slot.is_empty()
            {
                slot.clear();
                *count += 1;
            }
        };
        match name {
            "PID" => {
                if let Some(id_fld) = fields.get_mut(3)
                    && !id_fld.is_empty()
                {
                    *id_fld = hash_id_field(id_fld);
                    scrubbed_fields += 1;
                }
                for idx in [2, 4, 5, 6, 9, 11, 13, 14, 18, 19] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
                if let Some(dob) = fields.get_mut(7)
                    && !dob.is_empty()
                {
                    *dob = shift_compact_yyyymmdd(dob, date_shift_days);
                    scrubbed_fields += 1;
                }
            }
            "MRG" => {
                for idx in [1, 2, 4, 7] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "PD1" => {
                for idx in [3, 4] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "NK1" => {
                for idx in [2, 4, 5, 6] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "PV1" => {
                for idx in [7, 8, 9, 17, 19, 52] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "GT1" => {
                for idx in [2, 3, 5, 6, 7, 8, 12] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "IN1" => {
                for idx in [16, 18, 19, 36, 49] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "IN2" => {
                for idx in [1, 2, 6, 63] {
                    clear_idx(&mut fields, idx, &mut scrubbed_fields);
                }
            }
            "OBR" => {
                clear_idx(&mut fields, 16, &mut scrubbed_fields);
            }
            "NTE" => {
                if let Some(txt) = fields.get_mut(3)
                    && !txt.is_empty()
                {
                    *txt = scrubber(txt);
                    scrubbed_fields += 1;
                }
            }
            "OBX" => {
                let vt = fields.get(2).map(String::as_str).unwrap_or("");
                if matches!(vt, "FT" | "TX")
                    && let Some(val) = fields.get_mut(5)
                    && !val.is_empty()
                {
                    *val = scrubber(val);
                    scrubbed_fields += 1;
                }
            }
            _ => {}
        }
        out_segs.push(fields.join(&sep.to_string()));
    }

    Ok(Hl7v2ScrubReport {
        segment_names,
        redacted_message: format!("{}\r", out_segs.join("\r")),
        scrubbed_fields,
    })
}

/* ───────────────────────── C-CDA XML Scrubber ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdaScrubReport {
    pub is_cda: bool,
    pub redacted_xml: String,
    pub elements_scrubbed: usize,
}

#[must_use]
pub fn is_cda_document(xml: &str) -> bool {
    let upper = xml.to_ascii_uppercase();
    !upper.contains("<!DOCTYPE")
        && !upper.contains("<!ENTITY")
        && xml.contains("ClinicalDocument")
        && xml.contains("urn:hl7-org:v3")
        && Document::parse(xml).is_ok()
}

fn replace_tag_block(xml: &str, tag: &str, replacement: &str, count: &mut usize) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut idx = 0usize;
    while idx < xml.len() {
        let Some(lt_rel) = xml[idx..].find('<') else {
            out.push_str(&xml[idx..]);
            break;
        };
        let lt = idx + lt_rel;
        out.push_str(&xml[idx..lt]);
        let after_lt = &xml[lt + 1..];
        let tag_end_offset = after_lt
            .find(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
            .unwrap_or(after_lt.len());
        let raw_tag_name = &after_lt[..tag_end_offset];
        let local_name = raw_tag_name
            .rsplit_once(':')
            .map_or(raw_tag_name, |(_, local)| local);
        if local_name != tag || raw_tag_name.starts_with('/') {
            out.push('<');
            idx = lt + 1;
            continue;
        }
        let Some(gt_rel) = after_lt.find('>') else {
            out.push_str(&xml[lt..]);
            break;
        };
        if after_lt[..gt_rel].ends_with('/') {
            out.push_str(replacement);
            *count += 1;
            idx = lt + 1 + gt_rel + 1;
            continue;
        }
        let close_unpref = format!("</{tag}>");
        let close_pref = format!("</{raw_tag_name}>");
        let search_start = lt + 1 + gt_rel + 1;
        let close_pos = xml[search_start..]
            .find(&close_pref)
            .map(|p| (p, close_pref.len()))
            .or_else(|| {
                xml[search_start..]
                    .find(&close_unpref)
                    .map(|p| (p, close_unpref.len()))
            });
        if let Some((c_rel, c_len)) = close_pos {
            out.push_str(replacement);
            *count += 1;
            idx = search_start + c_rel + c_len;
        } else {
            out.push_str(&xml[lt..]);
            break;
        }
    }
    out
}

pub fn redact_cda_xml(
    xml: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<CdaScrubReport, InteropError> {
    let upper = xml.to_ascii_uppercase();
    if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "DOCTYPE and ENTITY declarations are forbidden in C-CDA XML",
        ));
    }
    if Document::parse(xml).is_err() || !is_cda_document(xml) {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "document is not a valid well-formed HL7 v3 ClinicalDocument",
        ));
    }
    let mut elements_scrubbed = 0usize;

    // Split before structuredBody (prefixed or unprefixed) so header-only <name>/<addr>/<telecom> target header metadata.
    let body_idx = xml
        .find("<structuredBody")
        .or_else(|| {
            xml.find(":structuredBody")
                .and_then(|p| xml[..p].rfind('<'))
        })
        .unwrap_or(xml.len());
    let mut hdr = xml[..body_idx].to_owned();
    let body = xml[body_idx..].to_owned();

    hdr = replace_tag_block(
        &hdr,
        "name",
        "<name nullFlavor=\"UNK\" />",
        &mut elements_scrubbed,
    );
    hdr = replace_tag_block(
        &hdr,
        "addr",
        "<addr nullFlavor=\"UNK\" />",
        &mut elements_scrubbed,
    );
    hdr = replace_tag_block(
        &hdr,
        "telecom",
        "<telecom nullFlavor=\"UNK\" />",
        &mut elements_scrubbed,
    );

    // Hash `extension="..."` on patientRole/id
    let mut hashed_hdr = String::with_capacity(hdr.len());
    let mut rem = hdr.as_str();
    while let Some(pos) = rem.find("extension=\"") {
        let start = pos + "extension=\"".len();
        if let Some(end_rel) = rem[start..].find('"') {
            hashed_hdr.push_str(&rem[..start]);
            let val = &rem[start..start + end_rel];
            hashed_hdr.push('h');
            hashed_hdr.push_str(&sha256_hex(val.as_bytes())[..16]);
            elements_scrubbed += 1;
            rem = &rem[start + end_rel..];
        } else {
            break;
        }
    }
    hashed_hdr.push_str(rem);

    let shift_xml_time_attrs = |src: &str, count: &mut usize| -> String {
        let mut out = String::with_capacity(src.len());
        let mut idx = 0usize;
        while let Some(lt_rel) = src[idx..].find('<') {
            let lt = idx + lt_rel;
            out.push_str(&src[idx..lt]);
            let Some(gt_rel) = src[lt..].find('>') else {
                out.push_str(&src[lt..]);
                return out;
            };
            let tag_slice = &src[lt..lt + gt_rel + 1];
            let is_time_tag = ["birthTime", "effectiveTime", "low", "high"]
                .iter()
                .any(|local| {
                    tag_slice.starts_with(&format!("<{local} "))
                        || tag_slice.contains(&format!(":{local} "))
                });
            if is_time_tag && let Some(vp) = tag_slice.find("value=\"") {
                let vs = vp + 7;
                if let Some(ve_rel) = tag_slice[vs..].find('"') {
                    let orig = &tag_slice[vs..vs + ve_rel];
                    let shifted = shift_compact_yyyymmdd(orig, date_shift_days);
                    out.push_str(&tag_slice[..vs]);
                    out.push_str(&shifted);
                    out.push_str(&tag_slice[vs + ve_rel..]);
                    *count += 1;
                    idx = lt + gt_rel + 1;
                    continue;
                }
            }
            out.push_str(tag_slice);
            idx = lt + gt_rel + 1;
        }
        out.push_str(&src[idx..]);
        out
    };

    let date_hdr = shift_xml_time_attrs(&hashed_hdr, &mut elements_scrubbed);
    let body_dates = shift_xml_time_attrs(&body, &mut elements_scrubbed);

    // Scrub free text inside <text ...>...</text> (prefixed or unprefixed) of structuredBody.
    let mut out_body = String::with_capacity(body_dates.len());
    let mut b_idx = 0usize;
    while b_idx < body_dates.len() {
        let Some(lt_rel) = body_dates[b_idx..].find('<') else {
            out_body.push_str(&body_dates[b_idx..]);
            break;
        };
        let lt = b_idx + lt_rel;
        out_body.push_str(&body_dates[b_idx..lt]);
        let after_lt = &body_dates[lt + 1..];
        let tag_end = after_lt
            .find(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
            .unwrap_or(after_lt.len());
        let raw_tag = &after_lt[..tag_end];
        let local = raw_tag.rsplit_once(':').map_or(raw_tag, |(_, l)| l);
        if local == "text"
            && !raw_tag.starts_with('/')
            && let Some(gt_rel) = after_lt.find('>')
            && !after_lt[..gt_rel].ends_with('/')
        {
            let open_tag_end = lt + 1 + gt_rel + 1;
            let close_tag = format!("</{raw_tag}>");
            if let Some(te_rel) = body_dates[open_tag_end..].find(&close_tag) {
                out_body.push_str(&body_dates[lt..open_tag_end]);
                let raw_text = &body_dates[open_tag_end..open_tag_end + te_rel];
                let scrubbed = scrubber(raw_text);
                if scrubbed != raw_text {
                    elements_scrubbed += 1;
                }
                out_body.push_str(&scrubbed);
                out_body.push_str(&close_tag);
                b_idx = open_tag_end + te_rel + close_tag.len();
                continue;
            }
        }
        out_body.push('<');
        b_idx = lt + 1;
    }
    let work = format!("{date_hdr}{out_body}");

    Ok(CdaScrubReport {
        is_cda: true,
        redacted_xml: work,
        elements_scrubbed,
    })
}

/* ───────────────────────── X12 837/835 EDI Scrubber ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct X12ScrubReport {
    pub transaction_type: String,
    pub redaction_count: usize,
    pub deidentified_text: String,
}

pub fn redact_x12_edi(message: &str) -> Result<X12ScrubReport, InteropError> {
    if message.len() < 106 || !message.starts_with("ISA") {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "X12 interchange must begin with 106-byte ISA header",
        ));
    }
    let elem_sep = message.as_bytes()[3] as char;
    let seg_term = message.as_bytes()[105] as char;
    let raw_segs: Vec<&str> = message
        .split(seg_term)
        .map(|s| s.trim_matches(['\r', '\n', ' ']))
        .filter(|s| !s.is_empty())
        .collect();
    let tags: Vec<&str> = raw_segs
        .iter()
        .map(|s| s.split(elem_sep).next().unwrap_or(""))
        .collect();
    if tags.first() != Some(&"ISA") || tags.last() != Some(&"IEA") {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "X12 interchange must be framed by ISA and IEA segments",
        ));
    }
    for req in ["GS", "ST", "SE", "GE"] {
        if !tags.contains(&req) {
            return Err(InteropError::new(
                InteropErrorKind::InvalidInput,
                format!("X12 envelope missing required segment {req}"),
            ));
        }
    }

    let mut tx_type = String::new();
    let mut redaction_count = 0usize;
    let mut current_nm1_entity = String::new();
    let mut out_segs = Vec::with_capacity(raw_segs.len());
    for seg in raw_segs {
        let mut fields: Vec<String> = seg.split(elem_sep).map(str::to_owned).collect();
        let tag = fields.first().map(String::as_str).unwrap_or("");
        if tag == "ST" && tx_type.is_empty() {
            tx_type = fields.get(1).cloned().unwrap_or_default();
            if !matches!(tx_type.as_str(), "837" | "835") {
                return Err(InteropError::new(
                    InteropErrorKind::InvalidInput,
                    format!("unsupported X12 transaction set `{tx_type}` (expected 837 or 835)"),
                ));
            }
        }
        let redact_indices = |flds: &mut Vec<String>, idxs: &[usize], cnt: &mut usize| {
            for &idx in idxs {
                if let Some(slot) = flds.get_mut(idx)
                    && !slot.is_empty()
                {
                    *slot = "REDACTED".to_owned();
                    *cnt += 1;
                }
            }
        };
        let in_phi_loop = matches!(
            current_nm1_entity.as_str(),
            "IL" | "QC" | "71" | "72" | "73" | "QD" | "03" | "85" | "87"
        );
        match tag {
            "HL" | "CLM" | "LX" | "ST" | "SE" | "GE" | "IEA" => {
                current_nm1_entity.clear();
            }
            "NM1" => {
                let entity = fields.get(1).map(String::as_str).unwrap_or("");
                current_nm1_entity = entity.to_owned();
                if matches!(
                    entity,
                    "IL" | "QC" | "71" | "72" | "73" | "QD" | "03" | "85" | "87"
                ) {
                    redact_indices(&mut fields, &[3, 4, 5, 9], &mut redaction_count);
                }
            }
            "N3" if in_phi_loop => redact_indices(&mut fields, &[1, 2], &mut redaction_count),
            "N4" if in_phi_loop => redact_indices(&mut fields, &[1, 2, 3], &mut redaction_count),
            "DMG" if in_phi_loop => redact_indices(&mut fields, &[2], &mut redaction_count),
            "PER" if in_phi_loop => redact_indices(&mut fields, &[2, 4, 6], &mut redaction_count),
            "REF" => {
                let q = fields.get(1).map(String::as_str).unwrap_or("");
                if matches!(q, "SY" | "1W" | "EA" | "0F" | "1L") {
                    redact_indices(&mut fields, &[2], &mut redaction_count);
                }
            }
            _ => {}
        }
        out_segs.push(fields.join(&elem_sep.to_string()));
    }

    Ok(X12ScrubReport {
        transaction_type: tx_type,
        redaction_count,
        deidentified_text: format!("{}{seg_term}", out_segs.join(&seg_term.to_string())),
    })
}

/* ───────────────────────── OMOP CDM v5.4 Safe Harbor Projection ───────────────────────── */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OmopProjectionReport {
    pub cdm_version: String,
    pub person: Vec<Value>,
    pub visit_occurrence: Vec<Value>,
    pub condition_occurrence: Vec<Value>,
    pub drug_exposure: Vec<Value>,
    pub measurement: Vec<Value>,
    pub note: Vec<Value>,
    #[serde(default)]
    pub note_nlp: Vec<Value>,
}

fn stable_surrogate_id(namespace: &str, raw: &str) -> u64 {
    let digest = Sha256::digest(format!("{namespace}:{raw}").as_bytes());
    let mut b = [0u8; 8];
    b.copy_from_slice(&digest[..8]);
    (u64::from_be_bytes(b) & 0x7FFF_FFFF_FFFF_FFFF).max(1)
}

pub fn project_fhir_bundle_to_omop_v54(
    bundle: &Value,
    date_shift_days: i64,
    reference_year: i32,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<OmopProjectionReport, InteropError> {
    let entries = bundle
        .get("entry")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            InteropError::new(
                InteropErrorKind::InvalidInput,
                "FHIR Bundle must contain an entry array",
            )
        })?;

    let mut person = Vec::new();
    let mut visit_occurrence = Vec::new();
    let mut condition_occurrence = Vec::new();
    let mut drug_exposure = Vec::new();
    let mut measurement = Vec::new();
    let mut note = Vec::new();
    let mut note_nlp = Vec::new();

    for entry in entries {
        let Some(res) = entry.get("resource") else {
            continue;
        };
        let rt = res
            .get("resourceType")
            .and_then(Value::as_str)
            .unwrap_or("");
        let id = res.get("id").and_then(Value::as_str).unwrap_or("anon");
        let subj_ref = res
            .get("subject")
            .or_else(|| res.get("patient"))
            .and_then(|s| s.get("reference"))
            .and_then(Value::as_str)
            .unwrap_or("Patient/anon");
        let person_id =
            stable_surrogate_id("omop.person", if rt == "Patient" { id } else { subj_ref });

        match rt {
            "Patient" => {
                let raw_year = res
                    .get("birthDate")
                    .and_then(Value::as_str)
                    .and_then(|s| s.get(..4))
                    .and_then(|y| y.parse::<i32>().ok());
                // HIPAA Safe Harbor age 90+ cap -> cap birth_year at reference_year - 90.
                let capped_year = raw_year.map(|y| {
                    if reference_year - y >= 90 {
                        reference_year - 90
                    } else {
                        y
                    }
                });
                let gender_concept_id = match res.get("gender").and_then(Value::as_str) {
                    Some("male") => 8507,
                    Some("female") => 8532,
                    _ => 0,
                };
                person.push(json!({
                    "person_id": person_id,
                    "gender_concept_id": gender_concept_id,
                    "race_concept_id": 0,
                    "ethnicity_concept_id": 0,
                    "year_of_birth": capped_year,
                    "month_of_birth": Value::Null,
                    "day_of_birth": Value::Null,
                    "person_source_value": format!("PSN_{}", &sha256_hex(id.as_bytes())[..12]),
                }));
            }
            "Encounter" => {
                let start = res
                    .get("period")
                    .and_then(|p| p.get("start"))
                    .and_then(Value::as_str)
                    .map(|s| shift_iso_date(s, date_shift_days));
                let end = res
                    .get("period")
                    .and_then(|p| p.get("end"))
                    .and_then(Value::as_str)
                    .map(|s| shift_iso_date(s, date_shift_days))
                    .or_else(|| start.clone());
                visit_occurrence.push(json!({
                    "visit_occurrence_id": stable_surrogate_id("omop.visit", id),
                    "person_id": person_id,
                    "visit_concept_id": 9202,
                    "visit_type_concept_id": 32817,
                    "visit_start_date": start,
                    "visit_end_date": end,
                }));
            }
            "Condition" => {
                let code = res
                    .get("code")
                    .and_then(|c| c.get("coding"))
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|c| c.get("code"))
                    .and_then(Value::as_str)
                    .unwrap_or("0");
                let onset = res
                    .get("onsetDateTime")
                    .and_then(Value::as_str)
                    .map(|s| shift_iso_date(s, date_shift_days));
                condition_occurrence.push(json!({
                    "condition_occurrence_id": stable_surrogate_id("omop.cond", id),
                    "person_id": person_id,
                    "condition_concept_id": 0,
                    "condition_type_concept_id": 32817,
                    "condition_source_value": code,
                    "condition_start_date": onset,
                }));
            }
            "MedicationRequest" | "MedicationStatement" => {
                let start = res
                    .get("authoredOn")
                    .and_then(Value::as_str)
                    .map(|s| shift_iso_date(s, date_shift_days));
                let med_src = res
                    .get("medicationCodeableConcept")
                    .and_then(|c| c.get("text"))
                    .and_then(Value::as_str)
                    .map(scrubber)
                    .unwrap_or_else(|| "medication".to_owned());
                drug_exposure.push(json!({
                    "drug_exposure_id": stable_surrogate_id("omop.drug", id),
                    "person_id": person_id,
                    "drug_concept_id": 0,
                    "drug_type_concept_id": 32817,
                    "drug_source_value": med_src,
                    "drug_exposure_start_date": start,
                }));
            }
            "Observation" => {
                let code = res
                    .get("code")
                    .and_then(|c| c.get("coding"))
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|c| c.get("code"))
                    .and_then(Value::as_str)
                    .unwrap_or("0");
                let val_num = res
                    .get("valueQuantity")
                    .and_then(|q| q.get("value"))
                    .and_then(Value::as_f64);
                let unit = res
                    .get("valueQuantity")
                    .and_then(|q| q.get("unit"))
                    .and_then(Value::as_str);
                let eff = res
                    .get("effectiveDateTime")
                    .and_then(Value::as_str)
                    .map(|s| shift_iso_date(s, date_shift_days));
                measurement.push(json!({
                    "measurement_id": stable_surrogate_id("omop.meas", id),
                    "person_id": person_id,
                    "measurement_concept_id": 0,
                    "measurement_type_concept_id": 32817,
                    "measurement_source_value": code,
                    "measurement_date": eff,
                    "value_as_number": val_num,
                    "unit_source_value": unit,
                }));
            }
            "DocumentReference" | "DiagnosticReport" => {
                let raw_note = res
                    .get("description")
                    .or_else(|| res.get("text").and_then(|t| t.get("div")))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let scrubbed_note = scrubber(raw_note);
                let note_id = stable_surrogate_id("omop.note", id);
                let note_date = res
                    .get("date")
                    .or_else(|| res.get("effectiveDateTime"))
                    .and_then(Value::as_str)
                    .map(|s| shift_iso_date(s, date_shift_days));
                note.push(json!({
                    "note_id": note_id,
                    "person_id": person_id,
                    "note_date": note_date,
                    "note_type_concept_id": 32817,
                    "note_class_concept_id": 0,
                    "encoding_concept_id": 32678,
                    "language_concept_id": 4180186,
                    "note_text": scrubbed_note,
                }));
                note_nlp.push(json!({
                    "note_nlp_id": stable_surrogate_id("omop.note_nlp", id),
                    "note_id": note_id,
                    "section_concept_id": 0,
                    "lexical_variant": scrubbed_note.chars().take(250).collect::<String>(),
                    "note_nlp_concept_id": 0,
                    "nlp_system": "medscale-clinical-nlp-v4",
                    "nlp_date": note_date,
                }));
            }
            _ => {}
        }
    }

    Ok(OmopProjectionReport {
        cdm_version: "5.4".to_owned(),
        person,
        visit_occurrence,
        condition_occurrence,
        drug_exposure,
        measurement,
        note,
        note_nlp,
    })
}

/// De-identifies FHIR R5 resources (`Encounter.actualPeriod`, `MedicationStatement.medication.concept`,
/// `Condition.participant`, `Observation.triggeredBy`) alongside shared Safe Harbor rules.
pub fn fhir_r5_deidentify_resource(
    payload: &Value,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<FhirDeidentifyReport, InteropError> {
    let run_salt = next_fhir_run_salt();
    fhir_r5_deidentify_resource_with_salt(payload, date_shift_days, &run_salt, scrubber)
}

fn fhir_r5_deidentify_resource_with_salt(
    payload: &Value,
    date_shift_days: i64,
    run_salt: &str,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<FhirDeidentifyReport, InteropError> {
    let mut rep = fhir_deidentify_resource_with_salt(payload, date_shift_days, run_salt, scrubber)?;
    let mut modified = rep.modified_paths;

    fn scrub_r5_node(node: &mut Value, modified: &mut usize) {
        match node {
            Value::Object(map) => {
                if let Some(participants) = map.get_mut("participant").and_then(Value::as_array_mut)
                {
                    for p in participants {
                        if let Some(actor) = p.get_mut("actor").and_then(Value::as_object_mut)
                            && let Some(disp) = actor.get_mut("display")
                        {
                            *disp = Value::String("[REDACTED:ACTOR]".to_owned());
                            *modified += 1;
                        }
                    }
                }
                for child in map.values_mut() {
                    scrub_r5_node(child, modified);
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    scrub_r5_node(item, modified);
                }
            }
            _ => {}
        }
    }

    scrub_r5_node(&mut rep.resource, &mut modified);
    rep.modified_paths = modified;
    if let Some(diag) = rep.operation_outcome.pointer_mut("/issue/0/diagnostics") {
        *diag = json!(format!(
            "medscale.$de-identify transformed {modified} element(s)"
        ));
    }
    Ok(rep)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkNdjsonReport {
    pub lines_processed: usize,
    pub modified_paths: usize,
    pub resource_counts: BTreeMap<String, usize>,
    pub scrubbed_ndjson: String,
}

/// Scrubs FHIR Bulk Data `$export` NDJSON line by line, rejecting empty payloads or invalid JSON lines.
pub fn scrub_fhir_bulk_ndjson(
    raw_ndjson: &str,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<BulkNdjsonReport, InteropError> {
    let run_salt = next_fhir_run_salt();
    let mut lines_out = Vec::new();
    let mut modified_paths = 0usize;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for (idx, raw_line) in raw_ndjson.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(trimmed).map_err(|e| {
            InteropError::new(
                InteropErrorKind::InvalidInput,
                format!("invalid NDJSON line {}: {e}", idx + 1),
            )
        })?;
        let rtype = parsed
            .get("resourceType")
            .and_then(Value::as_str)
            .unwrap_or("Unknown")
            .to_owned();
        let rep =
            fhir_r5_deidentify_resource_with_salt(&parsed, date_shift_days, &run_salt, scrubber)?;
        modified_paths += rep.modified_paths;
        *counts.entry(rtype).or_insert(0) += 1;
        lines_out.push(
            serde_json::to_string(&rep.resource)
                .map_err(|e| InteropError::new(InteropErrorKind::InvalidInput, e.to_string()))?,
        );
    }
    if lines_out.is_empty() {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "bulk NDJSON input contained no records",
        ));
    }
    Ok(BulkNdjsonReport {
        lines_processed: lines_out.len(),
        modified_paths,
        resource_counts: counts,
        scrubbed_ndjson: lines_out.join("\n"),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dhis2ProjectionReport {
    pub values_retained: usize,
    pub cells_suppressed: usize,
    pub payload: Value,
}

/// De-identifies DHIS2 `dataValueSets` / aggregate event payloads, suppressing small cell counts `< 5`
/// and redacting tracker free-text attributes.
pub fn project_dhis2_payload(
    payload: &Value,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<Dhis2ProjectionReport, InteropError> {
    let mut out = payload.clone();
    let mut values_retained = 0usize;
    let mut cells_suppressed = 0usize;

    if let Some(dvs) = out.get_mut("dataValues").and_then(Value::as_array_mut) {
        for dv in dvs {
            if let Some(obj) = dv.as_object_mut() {
                if let Some(cmt) = obj.get_mut("comment")
                    && let Some(raw) = cmt.as_str()
                {
                    *cmt = Value::String(scrubber(raw));
                }
                if let Some(stored_by) = obj.get_mut("storedBy") {
                    *stored_by = Value::String("[REDACTED:USER]".to_owned());
                }
                if let Some(last_upd) = obj.get_mut("lastUpdated")
                    && let Some(raw) = last_upd.as_str()
                {
                    *last_upd = Value::String(shift_iso_date(raw, date_shift_days));
                }
                let small_cell = obj
                    .get("value")
                    .and_then(|v| {
                        v.as_u64()
                            .or_else(|| v.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
                    })
                    .is_some_and(|n| n > 0 && n < 5);
                if small_cell {
                    obj.insert("value".to_owned(), Value::String("<5".to_owned()));
                    obj.insert("suppressed".to_owned(), Value::Bool(true));
                    cells_suppressed += 1;
                } else {
                    values_retained += 1;
                }
            }
        }
    } else if let Some(events) = out.get_mut("events").and_then(Value::as_array_mut) {
        for ev in events {
            if let Some(obj) = ev.as_object_mut() {
                if let Some(tei) = obj.get_mut("trackedEntityInstance")
                    && let Some(raw) = tei.as_str()
                {
                    *tei = Value::String(format!("DHIS2_{}", &sha256_hex(raw.as_bytes())[..12]));
                }
                if let Some(dt) = obj.get_mut("eventDate")
                    && let Some(raw) = dt.as_str()
                {
                    let shifted = shift_iso_date(raw, date_shift_days);
                    if date_shift_days != 0 && shifted == raw {
                        return Err(InteropError::new(
                            InteropErrorKind::InvalidInput,
                            "DHIS2 eventDate must be a valid ISO date or dateTime when date shifting is enabled",
                        ));
                    }
                    *dt = Value::String(shifted);
                }
                values_retained += 1;
            }
        }
    } else {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "DHIS2 payload must contain `dataValues` or `events` array",
        ));
    }

    Ok(Dhis2ProjectionReport {
        values_retained,
        cells_suppressed,
        payload: out,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenEhrScrubReport {
    pub scrubbed_nodes: usize,
    pub composition: Value,
}

/// Scrubs openEHR canonical JSON `COMPOSITION` composer/facility metadata, `feeder_audit`,
/// timestamps, and free-text `DV_TEXT` narrative values.
pub fn scrub_openehr_composition(
    payload: &Value,
    date_shift_days: i64,
    scrubber: &dyn Fn(&str) -> String,
) -> Result<OpenEhrScrubReport, InteropError> {
    if payload.get("_type").and_then(Value::as_str) != Some("COMPOSITION") {
        return Err(InteropError::new(
            InteropErrorKind::InvalidInput,
            "expected openEHR `_type: \"COMPOSITION\"` object",
        ));
    }
    let mut comp = payload.clone();
    let mut scrubbed_nodes = 0usize;

    fn walk(
        node: &mut Value,
        date_shift_days: i64,
        scrubber: &dyn Fn(&str) -> String,
        scrubbed_nodes: &mut usize,
    ) {
        match node {
            Value::Object(map) => {
                if map.contains_key("composer") {
                    map.insert(
                        "composer".to_owned(),
                        json!({"_type": "PARTY_IDENTIFIED", "name": "[REDACTED:COMPOSER]"}),
                    );
                    *scrubbed_nodes += 1;
                }
                if let Some(fa) = map.get_mut("feeder_audit")
                    && !fa.is_null()
                {
                    *fa = Value::Null;
                    *scrubbed_nodes += 1;
                }
                if let Some(uid) = map.get_mut("uid").and_then(Value::as_object_mut)
                    && let Some(val) = uid.get_mut("value")
                    && let Some(raw) = val.as_str()
                {
                    *val = Value::String(format!("eHR_{}", &sha256_hex(raw.as_bytes())[..16]));
                    *scrubbed_nodes += 1;
                }
                if map.get("_type").and_then(Value::as_str) == Some("DV_TEXT")
                    && let Some(val) = map.get_mut("value")
                    && let Some(raw) = val.as_str()
                {
                    let scrubbed = scrubber(raw);
                    if scrubbed != raw {
                        *val = Value::String(scrubbed);
                        *scrubbed_nodes += 1;
                    }
                }
                if map.get("_type").and_then(Value::as_str) == Some("DV_DATE_TIME")
                    && let Some(val) = map.get_mut("value")
                    && let Some(raw) = val.as_str()
                {
                    *val = Value::String(shift_iso_date(raw, date_shift_days));
                    *scrubbed_nodes += 1;
                }
                for child in map.values_mut() {
                    walk(child, date_shift_days, scrubber, scrubbed_nodes);
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    walk(item, date_shift_days, scrubber, scrubbed_nodes);
                }
            }
            _ => {}
        }
    }

    walk(&mut comp, date_shift_days, scrubber, &mut scrubbed_nodes);
    Ok(OpenEhrScrubReport {
        scrubbed_nodes,
        composition: comp,
    })
}
