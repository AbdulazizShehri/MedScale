//! Wave 3 conformance & adversarial safety tests for `medscale_fhir::interop_v4`.

use medscale_fhir::interop_v4::{
    InteropErrorKind, audit_smart_scopes, check_external_bridge_license,
    check_us_core_and_bundle_integrity, fhir_deidentify_resource, fhir_r5_deidentify_resource,
    is_cda_document, parse_smart_scope, project_dhis2_payload, project_fhir_bundle_to_omop_v54,
    redact_cda_xml, redact_hl7v2, redact_x12_edi, scrub_fhir_bulk_ndjson,
    scrub_openehr_composition,
};
use serde_json::{Value, json};

fn synth_scrub(text: &str) -> String {
    text.replace("Jane Example", "[REDACTED] [REDACTED]")
        .replace("Jane", "[REDACTED]")
        .replace("Example", "[REDACTED]")
        .replace("jane@example.org", "[EMAIL]")
}

fn vec_json() -> Value {
    let raw = include_str!("vectors/wave3_interop_v4.json");
    serde_json::from_str(raw).expect("wave3 interop JSON vector parses")
}

#[test]
fn conformance_fhir_deid_integrity_smart_hl7_cda_x12_and_omop() {
    let v = vec_json();

    let bundle = json!({
        "resourceType": "Bundle",
        "type": "collection",
        "entry": [
            {
                "fullUrl": "urn:uuid:11111111-1111-4111-8111-111111111111",
                "resource": {
                    "resourceType": "Patient",
                    "id": "pat-1",
                    "gender": "female",
                    "birthDate": "1930-01-02",
                    "name": [{"family": "Example", "given": ["Jane"]}],
                    "identifier": [{"system": "urn:example:mrn", "value": "MRN-998877"}]
                }
            },
            {
                "fullUrl": "urn:uuid:22222222-2222-4222-8222-222222222222",
                "resource": {
                    "resourceType": "Observation",
                    "id": "obs-1",
                    "status": "final",
                    "code": {"coding": [{"system": "http://loinc.org", "code": "2345-7"}]},
                    "effectiveDateTime": "2026-11-28",
                    "valueQuantity": {"value": 95.0, "unit": "mg/dL"},
                    "subject": {"reference": "urn:uuid:11111111-1111-4111-8111-111111111111"},
                    "note": [{"text": "Contact Jane Example at jane@example.org"}]
                }
            },
            {
                "fullUrl": "urn:uuid:33333333-3333-4333-8333-333333333333",
                "resource": {
                    "resourceType": "DocumentReference",
                    "id": "doc-1",
                    "description": "Discharge summary for Jane Example"
                }
            }
        ]
    });

    let deid = fhir_deidentify_resource(&bundle, 14, &synth_scrub).expect("fhir de-identify");
    let dumped = serde_json::to_string(&deid.resource).unwrap();
    assert!(!dumped.contains("Jane"));
    assert!(!dumped.contains("MRN-998877"));
    assert!(dumped.contains("2345-7"));
    assert_eq!(deid.resource["resourceType"], "Bundle");

    let int_ok = check_us_core_and_bundle_integrity(&bundle);
    assert_eq!(
        int_ok.valid,
        v["fhir_reference_integrity"]["valid_is_valid"]
            .as_bool()
            .unwrap()
    );
    let broken = json!({
        "resourceType": "Bundle",
        "type": "collection",
        "entry": [{
            "resource": {
                "resourceType": "Observation",
                "id": "obs-bad",
                "status": "final",
                "code": {"coding": [{"system": "http://loinc.org", "code": "2345-7"}]},
                "subject": {"reference": "Patient/missing-pat"}
            }
        }]
    });
    let int_bad = check_us_core_and_bundle_integrity(&broken);
    assert_eq!(
        int_bad.valid,
        v["fhir_reference_integrity"]["broken_is_valid"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(
        int_bad.dangling_paths.len(),
        v["fhir_reference_integrity"]["broken_finding_count"]
            .as_u64()
            .unwrap() as usize
    );

    // SMART scope grammar + audit
    let parsed_v1 = parse_smart_scope("patient/Patient.read").expect("smart v1 read");
    assert_eq!(parsed_v1.operations, "rs");
    let ok_rep = audit_smart_scopes(
        "patient_summary",
        &[
            "patient/Patient.rs".to_owned(),
            "patient/Observation.rs".to_owned(),
        ],
        &[
            "patient/Patient.rs".to_owned(),
            "patient/Observation.rs".to_owned(),
        ],
    );
    assert_eq!(
        ok_rep.status,
        v["smart_scopes"]["ok_status"].as_str().unwrap()
    );

    let ex_rep = audit_smart_scopes(
        "patient_summary",
        &["patient/Patient.r".to_owned()],
        &["patient/Patient.r".to_owned(), "system/*.cruds".to_owned()],
    );
    assert_eq!(
        ex_rep.status,
        v["smart_scopes"]["excess_status"].as_str().unwrap()
    );
    assert_eq!(
        ex_rep.excessive_scopes.len(),
        v["smart_scopes"]["excess_count"].as_u64().unwrap() as usize
    );

    // HL7v2
    let hl7_msg = "MSH|^~\\&|SEND|FAC|RECV|FAC|202611281200||ORU^R01|MSG001|P|2.5\r\
        PID|1||MRN12345^^^FAC^MR||Example^Jane||19800102|F|||123 Main St^^Riyadh^^11564||555-0199\r\
        OBR|1||ORD1|2345-7^Glucose\r\
        OBX|1|NM|2345-7^Glucose||95|mg/dL\r\
        NTE|1||Call Jane Example at jane@example.org\r";
    let hl7_rep = redact_hl7v2(hl7_msg, 7, &synth_scrub).expect("hl7v2");
    assert!(!hl7_rep.redacted_message.contains("Example^Jane"));
    assert!(hl7_rep.redacted_message.contains("19800109"));
    assert!(hl7_rep.redacted_message.contains("[EMAIL]"));
    assert_eq!(
        hl7_rep.segment_names,
        vec!["MSH", "PID", "OBR", "OBX", "NTE"]
    );

    // C-CDA XML
    let cda_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
        <ClinicalDocument xmlns=\"urn:hl7-org:v3\">\
        <recordTarget><patientRole><id root=\"2.16.840.1.113883.4.1\" extension=\"1098765439\"/>\
        <patient><name><given>Jane</given><family>Example</family></name><birthTime value=\"19800102\"/></patient>\
        </patientRole></recordTarget><component><structuredBody><component><section>\
        <text>Synthetic note for Jane Example</text>\
        </section></component></structuredBody></component></ClinicalDocument>";
    assert!(is_cda_document(cda_xml));
    let cda_rep = redact_cda_xml(cda_xml, 7, &synth_scrub).expect("cda");
    assert!(!cda_rep.redacted_xml.contains("Jane"));
    assert!(cda_rep.redacted_xml.contains("19800109"));

    // X12 837
    let x12_msg = "ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *261128*1200*^*00501*000000001*0*P*:~\
        GS*HC*SENDER*RECEIVER*20261128*1200*1*X*005010X222A1~\
        ST*837*0001*005010X222A1~\
        NM1*IL*1*Example*Jane****MI*MEM998877~\
        N3*123 Main St~N4*Riyadh*RI*11564~DMG*D8*19800102*F~\
        SE*6*0001~GE*1*1~IEA*1*000000001~";
    let x12_rep = redact_x12_edi(x12_msg).expect("x12 837");
    assert!(!x12_rep.deidentified_text.contains("MEM998877"));
    assert!(x12_rep.redaction_count >= 8);

    // OMOP CDM v5.4 projection w/ Safe Harbor age 90+ cap
    let omop = project_fhir_bundle_to_omop_v54(&bundle, 14, 2026, &synth_scrub).expect("omop");
    assert_eq!(omop.cdm_version, "5.4");
    assert_eq!(omop.person[0]["year_of_birth"], 1936); // 2026 - 1930 = 96 >= 90 -> capped to 2026 - 90 = 1936
    assert!(omop.person[0]["month_of_birth"].is_null());
    assert!(!omop.note[0]["note_text"].as_str().unwrap().contains("Jane"));
}

#[test]
fn external_bridge_license_quarantines_gpl_and_elastic() {
    let e1 = check_external_bridge_license("sdcMicro").expect_err("gpl bridge must refuse");
    assert_eq!(e1.kind, InteropErrorKind::BlockedExternalRights);
    let e2 = check_external_bridge_license("MedCAT").expect_err("elastic bridge must refuse");
    assert_eq!(e2.kind, InteropErrorKind::BlockedExternalRights);
    check_external_bridge_license("medscale_native").expect("apache native permitted");
}

#[test]
fn wave3_interop_security_and_fidelity_hardening_regressions() {
    // 1. FHIR path-aware de-identify: Attachment/Address/Name scrubbed, Extension valueString not ID-hashed
    let pat = json!({
        "resourceType": "Patient",
        "id": "pat-sec",
        "name": [{"family": "Example", "given": ["Jane"], "text": "Jane Example"}],
        "address": [{"line": ["123 Main St"], "city": "Riyadh", "postalCode": "11564"}],
        "photo": [{"contentType": "image/png", "data": "iVBORw0KGgoAAAANS", "title": "Jane.png"}],
        "extension": [{"url": "https://medscale.local/ext", "value": "95.0"}]
    });
    let r1 = fhir_deidentify_resource(&pat, 0, &synth_scrub).expect("fhir deid");
    let s1 = serde_json::to_string(&r1.resource).unwrap();
    assert!(!s1.contains("Riyadh") && !s1.contains("iVBORw0KGgo"));
    assert_eq!(r1.resource["extension"][0]["value"], "95.0");

    // 2. SMART exact context & query parameter subset
    let ctx_diff = audit_smart_scopes(
        "wf",
        &["user/Patient.rs".to_owned()],
        &["system/Patient.rs".to_owned()],
    );
    assert_eq!(ctx_diff.status, "missing");
    let query_excess = audit_smart_scopes(
        "wf",
        &["patient/Observation.rs?category=vital-signs".to_owned()],
        &["patient/Observation.rs".to_owned()],
    );
    assert_eq!(query_excess.status, "excessive");
    let query_missing = audit_smart_scopes(
        "wf",
        &["patient/Observation.rs".to_owned()],
        &["patient/Observation.rs?category=vital-signs".to_owned()],
    );
    assert_eq!(query_missing.status, "missing");
    let query_exact = audit_smart_scopes(
        "wf",
        &["patient/Observation.rs?category=vital-signs".to_owned()],
        &["patient/Observation.rs?category=vital-signs".to_owned()],
    );
    assert_eq!(query_exact.status, "pass");

    // 3. C-CDA XXE refusal + prefixed/self-closing tags + effectiveTime
    let xxe = "<!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><ClinicalDocument xmlns=\"urn:hl7-org:v3\"/>";
    assert!(redact_cda_xml(xxe, 7, &synth_scrub).is_err());
    let pref = "<?xml version=\"1.0\"?><hl7:ClinicalDocument xmlns:hl7=\"urn:hl7-org:v3\"><hl7:recordTarget><hl7:patientRole><hl7:patient><hl7:name><hl7:given>Jane</hl7:given></hl7:name><hl7:birthTime value=\"19800102\"/></hl7:patient></hl7:patientRole></hl7:recordTarget><hl7:component><hl7:structuredBody><hl7:component><hl7:section><hl7:effectiveTime value=\"20260101\"/><hl7:text mediaType=\"text/plain\">Jane Example</hl7:text></hl7:section></hl7:component></hl7:structuredBody></hl7:component></hl7:ClinicalDocument>";
    let cda_p = redact_cda_xml(pref, 7, &synth_scrub).expect("prefixed cda");
    assert!(!cda_p.redacted_xml.contains("Jane"));
    assert!(cda_p.redacted_xml.contains("20260108"));

    // 4. HL7v2 repetition & extra segments + X12 loop-state scoping + OMOP note_nlp
    let hl7_ext = "MSH|^~\\&|A|B|C|D|2026||ADT^A01|1|P|2.5\rPID|1||MRN1^A~MRN2^B||Example^Jane\rGT1|1||Guardian^Bob\rIN1|1|P||Pay||||||||||||Subscriber^Sue\r";
    let hl7_out = redact_hl7v2(hl7_ext, 0, &synth_scrub).expect("hl7 extra");
    assert!(
        !hl7_out.redacted_message.contains("Guardian")
            && !hl7_out.redacted_message.contains("Subscriber")
    );

    let x12_payer = "ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *261128*1200*^*00501*000000001*0*P*:~\
        GS*HC*SENDER*RECEIVER*20261128*1200*1*X*005010X222A1~\
        ST*837*0001*005010X222A1~\
        NM1*PR*2*MEDSCALE PAYER*****PI*PAY123~N3*100 Payer Blvd~\
        NM1*IL*1*Example*Jane****MI*MEM123~N3*456 Patient Rd~\
        SE*6*0001~GE*1*1~IEA*1*000000001~";
    let x12_r = redact_x12_edi(x12_payer).expect("x12 payer loop");
    assert!(x12_r.deidentified_text.contains("100 Payer Blvd"));
    assert!(!x12_r.deidentified_text.contains("456 Patient Rd"));
}

#[test]
fn wave_d_fhir_r5_bulk_ndjson_dhis2_and_openehr() {
    let r5 = json!({
        "resourceType": "Encounter",
        "id": "enc-1",
        "actualPeriod": { "start": "2026-01-10", "end": "2026-01-12" },
        "participant": [{"actor": {"display": "Dr. Jane Example"}}],
        "text": {"status": "generated", "div": "<div>Seen by Jane Example</div>"}
    });
    let r5_rep = fhir_r5_deidentify_resource(&r5, 5, &synth_scrub).expect("r5");
    assert_eq!(r5_rep.resource["actualPeriod"]["start"], "2026-01-15");
    assert_eq!(
        r5_rep.resource["participant"][0]["actor"]["display"],
        "[REDACTED:ACTOR]"
    );

    let ndjson = "{\"resourceType\":\"Patient\",\"id\":\"p1\",\"name\":[{\"text\":\"Jane Example\"}]}\n\
                  {\"resourceType\":\"Observation\",\"id\":\"o1\",\"effectiveDateTime\":\"2026-02-01\"}\n";
    let bulk = scrub_fhir_bulk_ndjson(ndjson, 3, &synth_scrub).expect("bulk ndjson");
    assert_eq!(bulk.lines_processed, 2);
    assert_eq!(bulk.resource_counts.get("Patient"), Some(&1));
    assert_eq!(bulk.resource_counts.get("Observation"), Some(&1));
    assert!(!bulk.scrubbed_ndjson.contains("Jane Example"));

    let dhis2 = project_dhis2_payload(
        &json!({
            "dataValues": [
                {"dataElement": "de1", "value": "3", "storedBy": "nurse1", "comment": "Jane Example", "lastUpdated": "2026-03-01"},
                {"dataElement": "de2", "value": "42", "storedBy": "nurse1"}
            ]
        }),
        4,
        &synth_scrub,
    )
    .expect("dhis2");
    assert_eq!(dhis2.cells_suppressed, 1);
    assert_eq!(dhis2.values_retained, 1);
    assert_eq!(dhis2.payload["dataValues"][0]["value"], "<5");

    let ehr = scrub_openehr_composition(
        &json!({
            "_type": "COMPOSITION",
            "uid": {"_type": "OBJECT_VERSION_ID", "value": "comp-123"},
            "composer": {"_type": "PARTY_IDENTIFIED", "name": "Jane Example"},
            "feeder_audit": {"originating_system_item_ids": ["MRN9"]},
            "content": [{"_type": "DV_TEXT", "value": "Jane Example reported cough"}],
            "context": {"start_time": {"_type": "DV_DATE_TIME", "value": "2026-04-10"}}
        }),
        2,
        &synth_scrub,
    )
    .expect("openehr");
    assert!(ehr.scrubbed_nodes >= 4);
    assert!(!ehr.composition.to_string().contains("Jane Example"));
}

#[test]
fn fhir_deid_enforces_age90_cap_temporal_fields_and_bulk_salt_consistency() {
    let pat_old = json!({
        "resourceType": "Patient",
        "id": "p-90plus",
        "birthDate": "1925-05-19",
        "identifier": [{"system": "urn:example:mrn", "value": "MRN-555123"}]
    });
    let rep_old = fhir_deidentify_resource(&pat_old, 0, &synth_scrub).expect("90+ cap");
    let capped_bd = rep_old.resource["birthDate"].as_str().unwrap();
    assert!(
        capped_bd.ends_with("-01-01"),
        "expected Safe Harbor YYYY-01-01 cap for 90+ patient, got {capped_bd}"
    );
    let capped_yr: i32 = capped_bd[..4].parse().unwrap();
    assert!(
        capped_yr > 1925,
        "expected capped year > 1925, got {capped_yr}"
    );

    // Exact ref_year-90 boundary must remain pinned to YYYY-01-01 even with date_shift_days != 0.
    let pat_exact_90 = json!({
        "resourceType": "Patient",
        "id": "p-exact-90",
        "birthDate": capped_bd
    });
    let rep_exact_90 =
        fhir_deidentify_resource(&pat_exact_90, -14, &synth_scrub).expect("exact 90 shift safe");
    assert_eq!(rep_exact_90.resource["birthDate"], capped_bd);

    // Non-ASCII temporal value with multi-byte char crossing byte offset 10 must never panic.
    let non_ascii_temp = json!({
        "resourceType": "Observation",
        "id": "o-utf8",
        "effectiveDateTime": "2026-01-0\u{2014}extra"
    });
    let rep_utf8 = fhir_deidentify_resource(&non_ascii_temp, 5, &synth_scrub).expect("utf8 safe");
    assert_eq!(
        rep_utf8.resource["effectiveDateTime"],
        "2026-01-0\u{2014}extra"
    );

    let clinical = json!({
        "resourceType": "MedicationRequest",
        "id": "med-1",
        "authoredOn": "2026-03-10",
        "performedDateTime": "2026-03-11",
        "occurrenceDateTime": "2026-03-12",
        "abatementDateTime": "2026-03-13",
        "collectedDateTime": "2026-03-14"
    });
    let rep_clin = fhir_deidentify_resource(&clinical, 5, &synth_scrub).expect("temporal shift");
    assert_eq!(rep_clin.resource["authoredOn"], "2026-03-15");
    assert_eq!(rep_clin.resource["performedDateTime"], "2026-03-16");
    assert_eq!(rep_clin.resource["occurrenceDateTime"], "2026-03-17");
    assert_eq!(rep_clin.resource["abatementDateTime"], "2026-03-18");
    assert_eq!(rep_clin.resource["collectedDateTime"], "2026-03-19");

    // Identical identifier across two resources in the same Bulk NDJSON batch must
    // produce identical pseudonymized IDs, while separate batches must not collide.
    let ndjson = concat!(
        "{\"resourceType\":\"Patient\",\"id\":\"p1\",\"identifier\":[{\"system\":\"urn:mrn\",\"value\":\"MRN-777\"}]}\n",
        "{\"resourceType\":\"Observation\",\"id\":\"o1\",\"identifier\":[{\"system\":\"urn:mrn\",\"value\":\"MRN-777\"}]}\n"
    );
    let bulk_a = scrub_fhir_bulk_ndjson(ndjson, 0, &synth_scrub).expect("bulk a");
    let bulk_b = scrub_fhir_bulk_ndjson(ndjson, 0, &synth_scrub).expect("bulk b");
    let lines_a: Vec<Value> = bulk_a
        .scrubbed_ndjson
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let lines_b: Vec<Value> = bulk_b
        .scrubbed_ndjson
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let id_a0 = lines_a[0]["identifier"][0]["value"].as_str().unwrap();
    let id_a1 = lines_a[1]["identifier"][0]["value"].as_str().unwrap();
    let id_b0 = lines_b[0]["identifier"][0]["value"].as_str().unwrap();
    assert_eq!(
        id_a0, id_a1,
        "same MRN in same Bulk NDJSON batch must map identically"
    );
    assert!(id_a0.starts_with("ID_"));
    assert_ne!(
        id_a0, id_b0,
        "separate Bulk NDJSON batches must use independent run salts"
    );

    // Non-ISO strings in temporal fields must fall back to the text scrubber even when
    // date_shift_days != 0, and zero-shift uncapped birthDate values must pass through
    // date-masking scrubbers (while 90+ caps stay YYYY-01-01).
    let mixed_dates = json!({
        "resourceType": "Patient",
        "id": "p-date-fallback",
        "birthDate": "1980-05-19",
        "authoredOn": "jane@example.org"
    });
    let date_mask_scrub = |txt: &str| {
        if txt == "1980-05-19" {
            "***".to_owned()
        } else {
            synth_scrub(txt)
        }
    };
    let rep_zero_shift =
        fhir_deidentify_resource(&mixed_dates, 0, &date_mask_scrub).expect("zero shift");
    assert_eq!(rep_zero_shift.resource["birthDate"], "***");
    assert_eq!(rep_zero_shift.resource["authoredOn"], "[EMAIL]");

    let rep_nonzero_shift =
        fhir_deidentify_resource(&mixed_dates, 5, &date_mask_scrub).expect("nonzero shift");
    assert_eq!(rep_nonzero_shift.resource["birthDate"], "1980-05-24");
    assert_eq!(rep_nonzero_shift.resource["authoredOn"], "[EMAIL]");

    // coding[*].display, meta.source, and deceasedDateTime are scrubbed/shifted while preserving coding codes.
    let nested_meta = json!({
        "resourceType": "Patient",
        "id": "p-meta",
        "deceasedDateTime": "2024-03-10",
        "meta": {
            "versionId": "3",
            "source": "mailto:jane@example.org",
            "lastUpdated": "2024-03-10",
            "extension": [{"url": "https://example.invalid/ext", "valueString": "Jane Example"}]
        },
        "maritalStatus": {
            "coding": [{
                "system": "http://terminology.hl7.org/CodeSystem/v3-MaritalStatus",
                "code": "M",
                "display": "Married - Jane Example",
                "extension": [{"url": "https://example.invalid/c-ext", "valueString": "jane@example.org"}]
            }]
        }
    });
    let rep_meta = fhir_deidentify_resource(&nested_meta, 5, &synth_scrub).expect("meta");
    assert_eq!(rep_meta.resource["deceasedDateTime"], "2024-03-15");
    assert_eq!(rep_meta.resource["meta"]["versionId"], "3");
    assert_eq!(rep_meta.resource["meta"]["lastUpdated"], "2024-03-15");
    assert_eq!(rep_meta.resource["meta"]["source"], "urn:medscale:redacted");
    assert_eq!(
        rep_meta.resource["meta"]["extension"][0]["valueString"],
        "[REDACTED] [REDACTED]"
    );
    assert_eq!(rep_meta.resource["maritalStatus"]["coding"][0]["code"], "M");
    assert_eq!(
        rep_meta.resource["maritalStatus"]["coding"][0]["extension"][0]["valueString"],
        "[EMAIL]"
    );

    // Malformed temporal strings with trailing free-text/email fall through to the scrubber instead of
    // copying unvalidated suffixes, while valid ISO dateTime offsets remain preserved when date-shifted.
    let malformed_temporal = json!({
        "resourceType": "Patient",
        "id": "p-malformed-temporal",
        "deceasedDateTime": "2024-03-10 jane@example.org",
        "birthDate": "1990-05-01T14:30:00+03:00",
        "effectiveDateTime": "2024-03-10T14:30:00,123Z"
    });
    let rep_temporal =
        fhir_deidentify_resource(&malformed_temporal, 5, &synth_scrub).expect("malformed temporal");
    assert_eq!(
        rep_temporal.resource["deceasedDateTime"],
        "2024-03-10 [EMAIL]"
    );
    assert_eq!(
        rep_temporal.resource["birthDate"],
        "1990-05-06T14:30:00+03:00"
    );
    assert_eq!(
        rep_temporal.resource["effectiveDateTime"],
        "2024-03-15T14:30:00,123Z"
    );
    let display = rep_meta.resource["maritalStatus"]["coding"][0]["display"]
        .as_str()
        .unwrap();
    assert!(!display.contains("Jane Example"), "{display}");

    // DHIS2 space-separated timestamps (`YYYY-MM-DD HH:MM:SS`) shift cleanly while unvalidated
    // malformed eventDate strings fail closed when date shifting is enabled.
    let dhis_ok = project_dhis2_payload(
        &json!({
            "events": [{
                "trackedEntityInstance": "tei-1",
                "eventDate": "2024-03-10 14:30:00"
            }]
        }),
        5,
        &synth_scrub,
    )
    .expect("dhis2 space timestamp");
    assert_eq!(
        dhis_ok.payload["events"][0]["eventDate"],
        "2024-03-15 14:30:00"
    );
    let dhis_err = project_dhis2_payload(
        &json!({
            "events": [{
                "trackedEntityInstance": "tei-1",
                "eventDate": "2024-03-10 jane@example.org"
            }]
        }),
        5,
        &synth_scrub,
    )
    .expect_err("malformed eventDate must fail closed");
    assert_eq!(dhis_err.kind, InteropErrorKind::InvalidInput);
}
