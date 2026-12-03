# MedScale Capability & Superiority Matrix

**Updated:** 2026-11-30  
**Qualification Baseline:** Post-Wave G + ONNX/Runtime Hardening (`#549`) + Cross-Platform SDK Unification (`#550`) + Identity Consolidation (`#551`).

> **Status Legend:**  
> - `MEDSCALE_SUPERIOR`: Native compiled Rust safety, SQLCipher encrypted persistence, OS sandboxing/UI, or stronger deterministic/cryptographic guarantees beyond reference Python tooling.  
> - `VERIFIED_PARITY`: Functional equivalence verified across implementation, vector conformance, and automated CI tests.  
> - `BLOCKED_EXTERNAL_RIGHTS`: Intentionally excluded and fail-closed at runtime/CI boundaries due to copyleft, proprietary, or DUA licensing terms.

---

## 1. Core Architecture, Desktop OS & Supply-Chain Governance

| # | Capability | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|
| 1 | Encrypted at-rest longitudinal vault | `crates/medscale-storage/` (SQLCipher AES-256-CBC, Schema `v22`, 64 MiB Argon2id KDF, `k1_<hmac>.sealed` blobs, `surrogate_vault`, `dp_budget_ledger`, verified backup/restore) | `storage_integration_suite` (186 tests incl. `v22_surrogate_vault_and_dp_budget_ledger_sqlcipher_backup_roundtrip`) | `MEDSCALE_SUPERIOR` |
| 2 | Native Desktop GUI (`Windows`, `macOS`, `Linux`) | `apps/desktop-tauri/` (`26` routes, Dark & Light themes, InPrivate WebView2 / WKWebView, zero remote origins CSP, Tauri IPC allowlist, OS native file pickers, `ClinicalWorkerStudio`, `ClinicalSkillsStudio`) | `apps/desktop-tauri` `npm test` (`85/85`), `tsc --noEmit && vite build`, `desktop-e2e`, `tauri-preview` | `MEDSCALE_SUPERIOR` |
| 3 | Crash-dump hardening & secret zeroization | `medscale_contracts::process_hardening::disable_crash_dumps()` (`SetErrorMode` + `WerSetFlags`, `RLIMIT_CORE=0`, `PR_SET_DUMPABLE=0`), `Zeroizing`/`ZeroizeOnDrop`, fixed path-free errors | Workspace unit tests + `check_public_repository_hygiene.py` | `MEDSCALE_SUPERIOR` |
| 4 | Crate, identity & binary supply-chain governance | `cargo-deny`, `check-dependency-direction.ps1`, `audit_medscale_identity.py --strict`, CycloneDX 1.5 SBOM, SLSA v1 `gh attestation verify`, ClamAV scan | CI `cargo-deny`, `supply-chain policy present`, `release-candidate.yml` | `MEDSCALE_SUPERIOR` |

---

## 2. Model Ecosystem, Runtimes, Envelopes & Local Inference

| # | Capability | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|
| 5 | Full catalog schema (`2,266` entries, 21+ fields) | `crates/medscale-pack/src/catalog.rs`, `medscale-contracts/src/model_catalog.rs` | `medscale_catalog_source_integrity` (`pack_integration_suite`) | `VERIFIED_PARITY` |
| 6 | Hardware tier recommendation, card, manifest diff | `crates/medscale-pack/src/ecosystem_v4.rs` (`recommend_catalog_models`, `PreflightAssessment`, `DeviceTier`) | `model_ecosystem_v4` (`pack_integration_suite`) | `VERIFIED_PARITY` |
| 7 | Pure-Rust Candle SafeTensors NER + Sequence Classifier + T5 Seq2Seq + Whisper ASR | `crates/medscale-pack/src/{candle_runtime,seq2seq_runtime,asr_runtime}.rs` | `candle_gelu_erf_accuracy`, `candle_skinny_matmul_accuracy`, `safetensors_pack_104`, `whisper_external_106`, `runtime_families_external_104` | `MEDSCALE_SUPERIOR` |
| 8 | GGUF quantized text generation runtime | `crates/medscale-pack/src/generation_runtime.rs` (`CANDLE_GGUF_GENERATION_RUNTIME_ID`, `prepare_gguf_text_generator`) + `PackArtifactKind::GgufModel` | `generation_pack_105`, `runtime_families_external_104` (`SmolLM2-135M-Instruct-GGUF`) | `VERIFIED_PARITY` |
| 9 | Pure-Rust ONNX Runtime (`tract-onnx`) + Plan Cache + Optional Inputs | `crates/medscale-pack/src/{onnx_runtime,onnx_optional_inputs}.rs` | `onnx_runtime_069`, `wave_g_catalog_qualification` (`ElectraMed-33M`, `TinyMed-65M/82M`) | `MEDSCALE_SUPERIOR` |
| 10 | GLiNER zero-shot span runtime + cancellation | `crates/medscale-pack/src/gliner_runtime.rs` (`PreparedGlinerSpanModel`, `AtomicBool` cancel) | `gliner_core_104`, `gliner_external_104` (`OpenMed-ZeroShot-NER-Anatomy-Small-166M-mlx`) | `VERIFIED_PARITY` |
| 11 | MLX / Apple Silicon layout & device fallback | `crates/medscale-pack/src/mlx_layout.rs`, `candle_runtime.rs` Metal/CPU fallback | `compatibility.rs` + runtime tests | `VERIFIED_PARITY` |
| 12 | OS host RAM/disk/CPU metrics (zero `psapi.dll`) | `crates/medscale-pack/src/host_metrics.rs` (`detect_host_resources`, `detect_host_preflight_context`) | Host metrics tests + `cargo-deny` | `MEDSCALE_SUPERIOR` |
| 13 | Portable bundle RFC 8785 JCS + `OMAE` AES-256-GCM + `DSSE` signing envelopes | `crates/medscale-pack/src/ecosystem_v4.rs` (`OMAE_MAGIC`, `DSSE_CANONICAL_MANIFEST_TYPE`, `PPM_SCALE=1_000_000`) | `conformance_recommendations_diff_card_jcs_calibration_and_buckets` | `MEDSCALE_SUPERIOR` |
| 14 | Real Apache-2.0 / MIT weight qualification across `7` runtime families | `crates/medscale-pack/src/compatibility.rs` (`EXECUTED_MODELS` = `1,473`), `evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json` (`1,482` receipts) | `safetensors_external_104`, `whisper_external_106`, `gliner_external_104`, `runtime_families_external_104` (`weights_retained_on_disk: false`) | `MEDSCALE_SUPERIOR` |

---

## 3. Privacy, De-Identification, Risk & Compliance

| # | Capability | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|
| 15 | International & clinical checksum validators (`53` total) | `crates/medscale-pack/src/identifier_validators.rs` (`ALL_VALIDATORS`, `run_validator` incl. Saudi ID/Iqama, French NIR, Spanish DNI/NIE, Italian CF, German Steuer-ID/KVNR, BSN, PESEL, Personnummer, Fodselsnummer, CPR, HETU, AHV, CPF/CNS, CURP, CUIT, RUT, TCKN, Teudat Zehut, UAE Emirates ID, NRIC, HKID, My Number, RRN, Chinese ID, ZA ID, NZ NHI, ORCID, CMS MBI, VIN, IMEI, NPI/DEA/NHS/Aadhaar/ABHA/ON/BC/PAN/GSTIN/SSN/LUHN/IBAN/ISBN) | `identifier_validators::tests` (`5/5` pass) | `MEDSCALE_SUPERIOR` |
| 16 | Multi-window PII merge (`run_document` + `pii_merge`) | `crates/medscale-core/src/authority/{privacy_gate,privacy_recognizers}.rs`, `crates/medscale-pack/src/pii_merge.rs` | `privacy_gate_079`, `privacy_recognizers` | `VERIFIED_PARITY` |
| 17 | Privacy policies (`25` presets incl. Saudi PDPL) & clinical term shield (`clinical_protect` + `safety_sweep`) | `crates/medscale-clinical/src/privacy_v4.rs` | `wave2_privacy_risk_matches_python_vectors`, `comparative_benchmarks.json` (`7/7` secret recall, `4/4` clinical preserve) | `MEDSCALE_SUPERIOR` |
| 18 | Privacy cascade routing (`CascadeRouter` R0–R3) | `crates/medscale-clinical/src/privacy_v4.rs` (`route_privacy_cascade`, `CascadeRoutingDecision`) | `wave_d_privacy_and_clinical_nlp_superiority` | `VERIFIED_PARITY` |
| 19 | Streaming chunk de-identification & parallel JSONL `batch` | `crates/medscale-clinical/src/privacy_v4.rs` (`StreamingDeidentifier`), `clinical_privacy_v4.rs` (`handle_deidentify_batch` via `std::thread::scope`), `medscale serve` NDJSON | `medscale_wave3_cli` (`4,937.2 docs/sec` 1,000-note batch vs reference `1,336.8 docs/sec`) | `MEDSCALE_SUPERIOR` |
| 20 | Anonymization transforms & format-preserving surrogates + SQLCipher `v22` Surrogate Vault | `crates/medscale-clinical/src/privacy_v4.rs` (`FormatPreserver`, `apply_anonymizer_strategy`) + `medscale-storage` `v22` `surrogate_vault` (AEAD `WrappedBlob` only) | `wave_d_privacy_and_clinical_nlp_superiority` + `storage_integration_suite` | `MEDSCALE_SUPERIOR` |
| 21 | Multi-calendar date shift (`Gregorian`, `Hijri Umm al-Qura`, `SolarHijri`, `Bikram Sambat`, `Ethiopian`, `ThaiBuddhist`), Arabic-Indic digits, RTL `FSI`/`PDI` wrapping | `crates/medscale-clinical/src/privacy_v4.rs` + HMAC key store | `wave2_privacy_risk_matches_python_vectors`, Turkish `'İ'` regression tests | `VERIFIED_PARITY` |
| 22 | Re-identification risk (`k`/`l`/`t`, prosecutor/journalist/marketer) + Calibrated Laplace/Gaussian DP + fail-closed SQLCipher `dp_budget_ledger` | `privacy_v4.rs` (`evaluate_table_risk`, `compute_calibrated_dp_scale`) + `medscale-storage` `v22` `dp_budget_ledger` | `storage_integration_suite` + `wave2_conformance` | `MEDSCALE_SUPERIOR` |
| 23 | Regulatory compliance evaluators (`HIPAA`, `GDPR`, `PDPL`, `EU_AI_ACT`, `21CFR_PART11`, `ISO27701`, `DSAR`, audit chain) | `privacy_v4.rs` (`evaluate_regulatory_compliance`, `build_compliance_receipt`, `verify_compliance_receipt`) | `wave_d_privacy_and_clinical_nlp_superiority` | `VERIFIED_PARITY` |

---

## 4. Clinical NLP, Units, Grounding & Decision Support Guards

| # | Capability | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|
| 24 | LOINC sections, `medspaCy ConText`, `Sig` parser, med reconciliation, guarded dosing, SDOH, relations, events, specialty profiles, NLI gate | `crates/medscale-clinical/src/clinical_nlp_v4.rs`, `crates/medscale-core/src/authority/clinical_privacy_v4.rs`, CLI `clinical`, Desktop `Clinical` | `wave2_clinical_nlp_matches_python_vectors`, `medscale_wave2_cli` | `VERIFIED_PARITY` |
| 25 | Compositional UCUM unit parser & analyte conversion | `crates/medscale-fhir/src/units/ucum_v4.rs`, `clinical_nlp_v4.rs` (`extract_vitals_ucum`), Desktop `ClinicalUnitWorkbench` | `ucum_v4_conformance` | `VERIFIED_PARITY` |
| 26 | Clinical pronoun coreference, AJCC TNM staging, HGVS variants & CPIC PGx `*` alleles, TIMEX3 temporal spans | `crates/medscale-clinical/src/clinical_nlp_v4.rs` (`resolve_clinical_coreference`, `extract_tnm_staging`, `extract_hgvs_and_pgx`, `extract_timex3`) | `wave_d_privacy_and_clinical_nlp_superiority` & Desktop `Clinical.tsx` | `VERIFIED_PARITY` |
| 27 | Offline concept grounding (restricted-license guard), CIRCE/ATLAS cohort JSON compiler, extractive claim verifier | `crates/medscale-clinical/src/clinical_nlp_v4.rs` (`ground_clinical_term_offline`, `compile_circe_cohort_json`, `verify_generated_clinical_text`) | `wave_d_privacy_and_clinical_nlp_superiority` | `MEDSCALE_SUPERIOR` |

---

## 5. Multimodal Documents, ECG Waveforms, DICOM PS3.15 & Interop

| # | Capability | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|
| 28 | Pure-Rust document/media scrubbers (HTML, MD/AsciiDoc, RTF, EML, OOXML + residual verifier, PDF preflight/scrub, EPUB, CSV/TSV/JSONL/CHW/vCard/iCal, PNG, JPEG, WAV, MP3, EDF+, HL7 aECG XML, PhysioNet WFDB `.hea`, archive zip-slip/ratio guard, optional sanitized local Tesseract) | `crates/medscale-pack/src/multimodal_v4.rs`, `medscale multimodal`, Desktop `MultimodalDicomWorkbench` | `pack_integration_suite::wave3_multimodal_conformance` | `MEDSCALE_SUPERIOR` |
| 29 | Clean-room DICOM Part 10 PS3.15 de-ID (Explicit + Implicit VR LE `1.2.840.10008.1.2`, `2.25.<u128>` UID remap, SR scrubbing, pixel blackout, `(0028,0301)` `BurnedInAnnotation -> "NO"`, Safe Private creator block retention) | `crates/medscale-pack/src/dicom_v4.rs`, CLI `dicom --retain-safe-private`, Desktop `Clinical` | `pack_integration_suite::wave3_multimodal_conformance` | `MEDSCALE_SUPERIOR` |
| 30 | Healthcare interchange: FHIR R4 & R5 `$de-identify`, US Core/bundle integrity, Bulk FHIR `$export` NDJSON, SMART scope grammar/audit, HL7v2, C-CDA XML, X12 837, OMOP CDM v5.4, DHIS2 (`<5` suppression), openEHR composition | `crates/medscale-fhir/src/interop_v4.rs`, `crates/medscale-core/src/authority/{safe_harbor,intelligence_interop_v4}.rs`, CLI `interop`, Desktop `Governance` | `wave3_interop_conformance` (`4/4` pass) | `MEDSCALE_SUPERIOR` |

---

## 6. Agent Governance, MCP, HTTP Service, SDKs, Skills & Clinical Worker

| # | Capability | MedScale Implementation Reference | Verification Evidence | Status |
|---|---|---|---|---|
| 31 | Agent governance kernel (`ActionGraph` DAG, `ActionPhase` FSM, single-use HMAC `ApprovalToken`, NFKD/homoglyph `InjectionGuard` incl. Arabic & XML/JSON breakouts, citation & unit grounding verifier, Prior-Auth/Trial templates) + 13-field `WorkflowSnapshotV4` | `crates/medscale-clinical/src/{agent_eval_v4.rs, clinical_nlp_v4.rs}`, `crates/medscale-core/src/authority/{medagent.rs, browse.rs}`, CLI `med-agent`, Desktop `Intelligence` | `wave3_agent_eval_conformance`, `paper_clinical_safety_provenance`, `medscale_wave3_cli` | `VERIFIED_PARITY` |
| 32 | MCP stdio & SSRF-guarded server (`16` tools: `11` read-only incl. `medscale.skills.discover` + `5` HMAC `ConsentReceipt`-enforced, DNS/IP/ULA/NAT64 block) | `crates/medscale-clinical/src/agent_eval_v4.rs`, `crates/medscale-cli/src/wave3_ops.rs` (`medscale mcp`) | `medscale_wave3_cli`, `wave3_agent_eval_conformance` | `MEDSCALE_SUPERIOR` |
| 33 | Hardened HTTP/1.1 Keep-Alive local service (`--max-requests 0`, `TCP_NODELAY`, constant-time Bearer auth, `--allow-non-loopback` + 16-char token gate, 64 KiB `413` `MedScaleErrorEnvelope`, `/pii/*/stream`, `/v1/skills*`, strict `/v1/workflows/*`) | `crates/medscale-cli/src/wave3_ops.rs` (`run_serve`, `serve_route`) | `medscale_wave3_cli`, `integrations/medscale-sdk-ts/tests/live_serve.test.mjs`, `comparative_benchmarks.json` (`706.7–1,282.9 req/sec`, `11.69 MB` RAM) | `MEDSCALE_SUPERIOR` |
| 34 | Evaluation harness: Strict/Relaxed span & relation F1, ECE calibration, split-leakage check, DUA outside-repo path guard, restricted-terminology guard, seeded Bootstrap 95% CI, Subgroup Fairness | `crates/medscale-clinical/src/agent_eval_v4.rs`, CLI `eval`, Desktop `Intelligence` | `wave3_agent_eval_conformance` (`4/4`) | `VERIFIED_PARITY` |
| 35 | Executable Clinical Skills (`5` curated packs / `74` `SKILL.md` skills) & Supervised Clinical Worker (`no pyo3`, symlink-hardened, `UcumNormalize`, `MedReconcile`, `SpecialtyExtract`) | `crates/medscale-clinical/src/skills_v4.rs`, `crates/medscale-core/src/python_bridge.rs`, `worker_stdio.py`, CLI `skills` & `worker` (`python-worker` alias), Desktop `ClinicalSkillsStudio` & `ClinicalWorkerStudio` | `wave3_agent_eval_conformance`, `python_bridge` tests, `test_worker_stdio.py`, `medscale_wave3_cli` | `MEDSCALE_SUPERIOR` |
| 36 | Multi-platform SDKs, Kits & Enterprise Templates (`clinical-evidence-python`, `@medscale/sdk`, `@medscale/kit-{web,tauri,electron}`, `medscale-sdk-go`, `Swift MedScaleKit`, `Android si.medscale:medscalekit`, `Flutter`, `React Native`, `medscale-skills`, `medscale-enterprise`) | `integrations/*` | All 8 ecosystem CI jobs in `.github/workflows/clinical-evidence-python.yml` (Python 3.11/3.12/3.14, Node 22 TS/Web/Tauri/Electron/RN, Go, macOS Swift `573` tests, Android Gradle + `:apiCheck` + `328` JVM tests, Flutter + CMake ASan) | `MEDSCALE_SUPERIOR` |
| 37 | Quarantined copyleft/proprietary/DUA/terminology components | Refused at API/guard boundaries + excluded from repo & dependency tree (`extract-msg`, `sdcMicro`, `MedCAT`, `Aksharamukha`, ML Kit, `synthvision`/`welna`, DUA datasets, restricted terminologies) | `refuse_outlook_msg_gpl3`, `validate_dua_dataset_path`, `check_restricted_terminology_bundle`, `ground_clinical_term_offline` | `BLOCKED_EXTERNAL_RIGHTS` |
