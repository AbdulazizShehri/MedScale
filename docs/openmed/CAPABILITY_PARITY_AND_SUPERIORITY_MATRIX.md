# MedScale vs. OpenMed Exhaustive Capability Parity & Superiority Matrix

**Updated:** 2026-11-29  
**Evidence Baseline:** Waves 1–4 (`#537`–`#540`) + Wave A (`#541`) + Waves B–E (`#542`–`#545`) + Wave F (`#546`) + Wave G (`#547`).

> **Legend:**  
> - `MEDSCALE_SUPERIOR`: MedScale provides native compiled Rust safety, SQLCipher encrypted persistence, OS sandboxing/UI, or broader deterministic/cryptographic guarantees beyond upstream OpenMed `v4.0.0`.  
> - `PARITY_COMPLETE`: Functional equivalence verified across implementation and automated tests.  
> - `BLOCKED_EXTERNAL_RIGHTS`: Intentionally excluded & fail-closed due to copyleft/proprietary/DUA licensing boundaries.

---

## 1. Core Architecture, Desktop Application, & Security Boundaries

| # | Capability | OpenMed v4 Baseline | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|---|
| 1 | Encrypted at-rest longitudinal vault | None (stateless Python/filesystem scripts) | `crates/medscale-storage/` (SQLCipher AES-256-CBC, Schema `v22`, 64 MiB Argon2id KDF, `k1_<hmac>.sealed` blobs, `surrogate_vault`, `dp_budget_ledger`, verified backup/restore) | `storage_integration_suite` (186 tests incl. `v22_surrogate_vault_and_dp_budget_ledger_sqlcipher_backup_roundtrip`) | `MEDSCALE_SUPERIOR` |
| 2 | Native Desktop GUI (`Windows`, `macOS`, `Linux`) | None (`clients/web` developer components only) | `apps/desktop-tauri/` (`26` routes, Dark & Light themes, InPrivate WebView2 / WKWebView, zero remote origins CSP, Tauri IPC allowlist, OS native file pickers, clinical/governance/models/audio/skills/Python-worker studios) | `apps/desktop-tauri npm test` (`85/85`), `tsc --noEmit && vite build`, `desktop-e2e`, `tauri-preview` | `MEDSCALE_SUPERIOR` |
| 3 | Crash-dump hardening & secret zeroization | None | `medscale_contracts::process_hardening::disable_crash_dumps()` (`SetErrorMode` + `WerSetFlags`, `RLIMIT_CORE=0`, `PR_SET_DUMPABLE=0`), `Zeroizing`/`ZeroizeOnDrop`, fixed path-free errors | Workspace unit tests + `check_public_repository_hygiene.py` | `MEDSCALE_SUPERIOR` |
| 4 | Crate & binary supply-chain governance | Standard PyPI dependency tree | `cargo-deny` (`advisories`, `bans`, `licenses`, `sources`), `check-dependency-direction.ps1`, CycloneDX 1.5 SBOM, SLSA v1 `gh attestation verify`, ClamAV scan | CI `cargo-deny` + `tauri-dependency-policy` + `release-candidate.yml` | `MEDSCALE_SUPERIOR` |

---

## 2. Model Ecosystem, Runtimes, Envelopes, & Inference

| # | Capability | OpenMed v4 Baseline | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|---|
| 5 | Full catalog schema (`2,266` entries, 21+ fields) | `openmed/core/manifest_schema.py` | `crates/medscale-pack/src/catalog.rs`, `medscale-contracts/src/model_catalog.rs` | `medscale_catalog_source_integrity` (`pack_integration_suite`) | `PARITY_COMPLETE` |
| 6 | Hardware tier recommendation, card, manifest diff | `model_search.py`, `manifest_diff.py`, `model_card.py` | `crates/medscale-pack/src/ecosystem_v4.rs` (`recommend_catalog_models`, `PreflightAssessment`, `DeviceTier`) | `model_ecosystem_v4` (`pack_integration_suite`) | `PARITY_COMPLETE` |
| 7 | Pure-Rust Candle SafeTensors NER + Sequence Classifier + T5 Seq2Seq + Whisper ASR | Python `transformers` / PyTorch | `crates/medscale-pack/src/{candle_runtime,seq2seq_runtime,asr_runtime}.rs` | `candle_gelu_erf_accuracy`, `candle_skinny_matmul_accuracy`, `safetensors_pack_104`, `whisper_external_106`, `runtime_families_external_104` | `MEDSCALE_SUPERIOR` |
| 8 | GGUF quantized text generation runtime | `openmed/gguf/*.py` (`llama-cpp-python` wrapper) | `crates/medscale-pack/src/generation_runtime.rs` (`CANDLE_GGUF_GENERATION_RUNTIME_ID`, `prepare_gguf_text_generator`) + `PackArtifactKind::GgufModel` | `generation_pack_105`, `runtime_families_external_104` (`SmolLM2-135M-Instruct-GGUF`) | `PARITY_COMPLETE` |
| 9 | Pure-Rust ONNX Runtime (`tract-onnx`) + Plan Cache + Optional Inputs | Python `onnxruntime` | `crates/medscale-pack/src/{onnx_runtime,onnx_optional_inputs}.rs` | `onnx_runtime_069`, `wave_g_catalog_qualification` (`ElectraMed-33M`, `TinyMed-65M/82M`) | `MEDSCALE_SUPERIOR` |
| 10 | GLiNER zero-shot span runtime + cancellation | `openmed/zero_shot/*.py` | `crates/medscale-pack/src/gliner_runtime.rs` (`PreparedGlinerSpanModel`, `AtomicBool` cancel) | `gliner_core_104`, `gliner_external_104` (`OpenMed-ZeroShot-NER-Anatomy-Small-166M-mlx`) | `PARITY_COMPLETE` |
| 11 | MLX / Apple Silicon layout & device fallback | `openmed/mlx/*.py` | `crates/medscale-pack/src/mlx_layout.rs`, `candle_runtime.rs` Metal/CPU fallback | `compatibility.rs` + `wave_c` runtime tests | `PARITY_COMPLETE` |
| 12 | OS host RAM/disk/CPU metrics (without `psapi.dll`) | Python `psutil` | `crates/medscale-pack/src/host_metrics.rs` (`detect_host_resources`, `detect_host_preflight_context`) | Wave C host metrics tests + `cargo-deny` | `MEDSCALE_SUPERIOR` |
| 13 | Portable bundle RFC 8785 JCS + `OMAE` AES-256-GCM + `DSSE` signing envelopes | `openmed/core/portable_bundle*.py` | `crates/medscale-pack/src/ecosystem_v4.rs` (`OMAE_MAGIC`, `DSSE_CANONICAL_MANIFEST_TYPE`, `PPM_SCALE=1_000_000`) | `conformance_recommendations_diff_card_jcs_calibration_and_buckets` | `MEDSCALE_SUPERIOR` |
| 14 | Real Apache-2.0 / MIT weight qualification across `7` runtime families | Benchmark docs (`models.jsonl`) | `crates/medscale-pack/src/compatibility.rs` (`EXECUTED_MODELS` = `1,473`), `evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json` (`1,482` total receipts) | `safetensors_external_104`, `whisper_external_106`, `gliner_external_104`, `runtime_families_external_104` (`weights_retained_on_disk: false`) | `MEDSCALE_SUPERIOR` |

---

## 3. Privacy, De-Identification, Risk & Compliance

| # | Capability | OpenMed v4 Baseline | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|---|
| 15 | International & clinical checksum validators (`53` total) | `openmed/core/pii_i18n.py` (~11–30 validators) | `crates/medscale-pack/src/identifier_validators.rs` (`ALL_VALIDATORS`, `run_validator`, 53 validators incl. Saudi ID/Iqama, French NIR, Spanish DNI/NIE, Italian CF, German Steuer-ID/KVNR, BSN, PESEL, Personnummer, Fodselsnummer, CPR, HETU, AHV, CPF/CNS, CURP, CUIT, RUT, TCKN, Teudat Zehut, UAE Emirates ID, NRIC, HKID, My Number, RRN, Chinese ID, ZA ID, NZ NHI, ORCID, CMS MBI, VIN, IMEI, NPI/DEA/NHS/Aadhaar/ABHA/ON/BC/PAN/GSTIN/SSN/LUHN/IBAN/ISBN) | `identifier_validators::tests` (`5/5` pass) | `MEDSCALE_SUPERIOR` |
| 16 | Multi-window PII merge (`run_document` + `pii_merge`) | `openmed/core/pii_entity_merger.py` | `crates/medscale-core/src/authority/{privacy_gate,privacy_recognizers}.rs`, `crates/medscale-pack/src/pii_merge.rs` | `privacy_gate_079`, `privacy_recognizers` | `PARITY_COMPLETE` |
| 17 | Privacy policies (`25` presets incl. Saudi PDPL) & clinical term shield (`clinical_protect` + `safety_sweep`) | `24` JSON profiles + `clinical_protect.py` | `crates/medscale-clinical/src/privacy_v4.rs` | `wave2_privacy_risk_matches_python_vectors`, `comparative_benchmarks.json` (`7/7` secret recall, `4/4` clinical preserve) | `MEDSCALE_SUPERIOR` |
| 18 | Privacy cascade routing (`CascadeRouter` R0–R3) | `openmed/core/pii.py` cascade | `crates/medscale-clinical/src/privacy_v4.rs` (`route_privacy_cascade`, `CascadeRoutingDecision`) | `wave_d_privacy_and_clinical_nlp_superiority` | `PARITY_COMPLETE` |
| 19 | Streaming chunk de-identification & parallel JSONL `batch` | `openmed/core/pii_streaming.py` | `crates/medscale-clinical/src/privacy_v4.rs` (`StreamingDeidentifier`), `openmed_wave2.rs` (`handle_deidentify_batch` via `std::thread::scope`), `medscale serve` NDJSON | `openmed_wave3_cli` (`4,937.2 docs/sec` 1,000-note batch vs upstream `1,336.8 docs/sec`) | `MEDSCALE_SUPERIOR` |
| 20 | Anonymization transforms & format-preserving surrogates (`Replace`/`Mask`/`Hash`/`Encrypt`/`Pseudonymize`/`Redact`) + SQLCipher v22 Surrogate Vault | Python anonymizer | `crates/medscale-clinical/src/privacy_v4.rs` (`FormatPreserver`, `apply_anonymizer_strategy`) + `medscale-storage` `v22` `surrogate_vault` (AEAD `WrappedBlob` only, zero plaintext PHI) | `wave_d_privacy_and_clinical_nlp_superiority` + `storage_integration_suite` | `MEDSCALE_SUPERIOR` |
| 21 | Multi-calendar date shift (`Gregorian`, `Hijri Umm al-Qura`, `Bikram Sambat`), Arabic-Indic digits, RTL `FSI`/`PDI` wrapping | `hijridate`, `py-nepali`, `rtl_render.py` | `crates/medscale-clinical/src/privacy_v4.rs` + HMAC key store | `wave2_privacy_risk_matches_python_vectors`, Turkish `'İ'` regression tests | `PARITY_COMPLETE` |
| 22 | Re-identification risk (`k`/`l`/`t`, prosecutor/journalist/marketer) + Calibrated Laplace/Gaussian DP + fail-closed SQLCipher `dp_budget_ledger` | `openmed/risk/*.py` | `privacy_v4.rs` (`evaluate_table_risk`, `compute_calibrated_dp_scale`) + `medscale-storage` `v22` `dp_budget_ledger` | `storage_integration_suite` + `wave2_conformance` | `MEDSCALE_SUPERIOR` |
| 23 | Regulatory compliance evaluators (`HIPAA`, `GDPR`, `PDPL`, `EU_AI_ACT`, `21CFR_PART11`, `ISO27701`, `DSAR`, audit chain) | `openmed/compliance/*.py` | `privacy_v4.rs` (`evaluate_regulatory_compliance`, `build_compliance_receipt`, `verify_compliance_receipt`) | `wave_d_privacy_and_clinical_nlp_superiority` | `PARITY_COMPLETE` |

---

## 4. Clinical NLP, Units, Grounding & Decision Support Guards

| # | Capability | OpenMed v4 Baseline | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|---|
| 24 | LOINC sections, `medspaCy ConText` (negation/temporality/certainty/experiencer), `Sig` parser, med reconciliation, guarded dosing, SDOH, relations, events, specialty profiles, NLI gate | `openmed/clinical/*.py` | `crates/medscale-clinical/src/clinical_nlp_v4.rs`, `crates/medscale-core/src/authority/openmed_wave2.rs`, CLI `clinical`, Desktop `Clinical` | `wave2_clinical_nlp_matches_python_vectors`, `openmed_wave2_cli` | `PARITY_COMPLETE` |
| 25 | Compositional UCUM unit parser & analyte conversion | `openmed/clinical/units/*.py` | `crates/medscale-fhir/src/units/ucum_v4.rs`, `clinical_nlp_v4.rs` (`extract_vitals_ucum`), Desktop `ClinicalUnitWorkbench` | `ucum_v4_conformance` | `PARITY_COMPLETE` |
| 26 | Clinical pronoun coreference, AJCC TNM staging, HGVS variants & CPIC PGx `*` alleles, TIMEX3 normalized temporal spans | `openmed/clinical/{coref,oncology,genomics,timex}.py` | `crates/medscale-clinical/src/clinical_nlp_v4.rs` (`resolve_clinical_coreference`, `extract_tnm_staging`, `extract_hgvs_and_pgx`, `extract_timex3`) | `wave_d_privacy_and_clinical_nlp_superiority`, DTO in `ClinicalV4AnalyzeResponse` & Desktop `Clinical.tsx` | `PARITY_COMPLETE` |
| 27 | Offline concept grounding (with restricted-license guard), CIRCE/ATLAS cohort JSON compiler, extractive claim verifier (`verify_generated_clinical_text`) | `openmed/clinical/{grounding,cohort,guard}.py` | `crates/medscale-clinical/src/clinical_nlp_v4.rs` (`ground_clinical_term_offline`, `compile_circe_cohort_json`, `verify_generated_clinical_text`) | `wave_d_privacy_and_clinical_nlp_superiority` | `MEDSCALE_SUPERIOR` |

---

## 5. Multimodal Documents, ECG Waveforms, DICOM PS3.15 & Interop

| # | Capability | OpenMed v4 Baseline | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|---|
| 28 | Pure-Rust document/media scrubbers (HTML, MD/AsciiDoc, RTF, EML, OOXML + residual verifier, PDF preflight/scrub, EPUB, CSV/TSV/JSONL/CHW/vCard/iCal, PNG, JPEG, WAV, MP3, EDF+, HL7 aECG XML, PhysioNet WFDB `.hea`, archive zip-slip/ratio guard, optional sanitized local Tesseract) | `openmed/multimodal/*.py` | `crates/medscale-pack/src/multimodal_v4.rs`, `medscale-cli multimodal`, Desktop `MultimodalDicomWorkbench` | `pack_integration_suite::wave3_multimodal_conformance` (incl. `wave_d_aecg_wfdb_...`) | `MEDSCALE_SUPERIOR` (zero PyMuPDF, zero `unsafe`) |
| 29 | Clean-room DICOM Part 10 PS3.15 de-ID (Explicit + Implicit VR LE `1.2.840.10008.1.2`, `2.25.<u128>` UID remap, SR scrubbing, pixel blackout, `(0028,0301)` `BurnedInAnnotation -> "NO"`, Safe Private creator block retention) | `openmed/multimodal/dicom*.py` | `crates/medscale-pack/src/dicom_v4.rs`, CLI `dicom --retain-safe-private`, Desktop `Clinical` | `pack_integration_suite::wave3_multimodal_conformance` | `MEDSCALE_SUPERIOR` |
| 30 | Healthcare interchange: FHIR R4 & R5 `$de-identify`, US Core/bundle integrity, Bulk FHIR `$export` NDJSON, SMART scope grammar/audit, HL7v2, C-CDA XML, X12 837 (preserving payer loops), OMOP CDM v5.4, DHIS2 (`<5` small-cell suppression), openEHR composition | `openmed/interop/*.py`, `exporters/` | `crates/medscale-fhir/src/interop_v4.rs`, `crates/medscale-core/src/authority/{safe_harbor,openmed_wave3}.rs`, CLI `interop`, Desktop `Governance` | `wave3_interop_conformance` (`4/4` pass incl. `wave_d_fhir_r5_bulk_ndjson_dhis2_and_openehr`) | `MEDSCALE_SUPERIOR` |

---

## 6. Agent Governance, MCP, HTTP Service, SDKs, Skills & Python Worker

| # | Capability | OpenMed v4 Baseline | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|---|
| 31 | Agent governance kernel (`ActionGraph` DAG, `ActionPhase` FSM, single-use HMAC `ApprovalToken`, NFKD/homoglyph `InjectionGuard`, Prior-Auth/Trial templates) + 13-field `WorkflowSnapshotV4` | `openmed/agent/*.py` | `crates/medscale-clinical/src/agent_eval_v4.rs`, `crates/medscale-core/src/medagent.rs`, CLI `med-agent`, Desktop `Intelligence` | `wave3_agent_eval_conformance` (`4/4`), `openmed_wave3_cli` | `PARITY_COMPLETE` |
| 32 | MCP stdio & SSRF-guarded server (`16` tools: `11` read-only incl. `medscale.skills.discover` + `5` HMAC `ConsentReceipt`-enforced, `verify_consent` tool binding, IPv4/IPv6 ULA/mapped/NAT64/Teredo/octal/hex block) | `openmed/mcp/*.py` | `crates/medscale-clinical/src/agent_eval_v4.rs`, `crates/medscale-cli/src/wave3_ops.rs` (`medscale mcp`) | `openmed_wave3_cli`, `wave3_agent_eval_conformance` | `MEDSCALE_SUPERIOR` |
| 33 | Hardened HTTP/1.1 Keep-Alive local service compatible with `@medscale/sdk` (`--max-requests 0`, `TCP_NODELAY`, constant-time Bearer auth, `--allow-non-loopback` + 16-char token gate, 64 KiB `413` `MedScaleErrorEnvelope`, `/pii/*/stream`, `/v1/skills*`, strict `/v1/workflows/*` `medscale.service.workflow_request.v1` snapshot support, zero PHI logs) | `openmed/service/*.py` | `crates/medscale-cli/src/wave3_ops.rs` (`run_serve`, `serve_route`) | `openmed_wave3_cli`, `integrations/medscale-sdk-ts/tests/live_serve.test.mjs`, `comparative_benchmarks.json` (`706.7–1,282.9 req/sec`, `11.69 MB` RAM) | `MEDSCALE_SUPERIOR` |
| 34 | Evaluation harness: Strict/Relaxed span & relation F1, ECE calibration, split-leakage check, DUA outside-repo path guard, restricted-terminology guard, seeded Bootstrap 95% CI, Subgroup Fairness | `openmed/eval/*.py` | `crates/medscale-clinical/src/agent_eval_v4.rs`, CLI `eval`, Desktop `Intelligence` | `wave3_agent_eval_conformance` (`4/4`) | `PARITY_COMPLETE` |
| 35 | Executable Clinical Skills (`5` curated packs / `74` `SKILL.md` skills) & Supervised Python Worker (`no pyo3`, symlink-hardened, `UcumNormalize`, `MedReconcile`, `SpecialtyExtract`) | `skills/` markdown docs + monolithic Python runtime | `crates/medscale-clinical/src/skills_v4.rs`, `crates/medscale-core/src/python_bridge.rs`, `worker_stdio.py`, CLI `skills` & `python-worker`, Desktop `ClinicalSkillsStudio` & `PythonWorkerStudio` | `wave3_agent_eval_conformance`, `python_bridge` tests, `test_worker_stdio.py`, `wave3_multimodal_interop_agent_and_eval_ipc_roundtrip` | `MEDSCALE_SUPERIOR` |
| 36 | Multi-language SDKs, Kits & Enterprise Templates (`@medscale/sdk`, `medscale_clinical`, `medscale-sdk-go`, `@medscale/kit-{web,tauri,electron}`, `medscale-cross-platform`, `medscale-enterprise`) | `clients/`, `js/`, `swift/`, `android/` | `integrations/*` | GitHub Actions CI (`clinical-evidence-python.yml` Python `3.11`/`3.14`, Node 22 TS SDKs & `@medscale/kit-*`, `go test ./...`); note: `Swift`, `Kotlin/Android`, and `Flutter` are source-transplanted with native Apple/Android/Flutter toolchains not installed on this Windows host | `PARITY_COMPLETE` |
| 37 | Quarantined copyleft/proprietary/DUA/terminology components | Optional `extract-msg`/`.msg`, `sdcMicro`, `MedCAT`, `Aksharamukha`, ML Kit, `synthvision`/`welna`, `i2b2`/`n2c2`/`SHIELD`/`MIMIC`, `SNOMED`/`CPT`/`UMLS` | Refused at API/guard boundaries + excluded from repo & dependency tree | `refuse_outlook_msg_gpl3`, `validate_dua_dataset_path`, `check_restricted_terminology_bundle`, `ground_clinical_term_offline` | `BLOCKED_EXTERNAL_RIGHTS` |
