# OpenMed v4.0.0 Feature Parity & Ecosystem Superiority Summary

> **Baseline Anchor:** `D:\MedScale` at `main@d36ada66c6fc6a7c729dfb51d66100d6edb5f3e1` vs. OpenMed `v4.0.0` (`5b79cae5df6bc22b0fcdc799be480ee4ffc23c57`) and `openmed-agent@v1.0.3` (`ded6e57b5b93cb6dc849c8639662b381179697c7`).  
> **Exhaustive Per-Capability Matrix:** See [`CAPABILITY_PARITY_AND_SUPERIORITY_MATRIX.md`](CAPABILITY_PARITY_AND_SUPERIORITY_MATRIX.md) (36+ detailed rows) and [`OPENMED_ECOSYSTEM_INVENTORY.md`](OPENMED_ECOSYSTEM_INVENTORY.md).  
> **Benchmarks:** See [`BENCHMARKS.md`](BENCHMARKS.md).

---

## 1. Domain Summary Dashboard (Post-Absorption Waves A–F)

| Domain | Baseline (`main@d36ada66`) | Current Status | Primary MedScale Surface |
|---|---|---|---|
| Encrypted SQLCipher vault, Tauri Desktop (`26` routes), crash hardening | `MEDSCALE_STRONGER` | `MEDSCALE_SUPERIOR` | `crates/medscale-storage/`, `apps/desktop-tauri/`, `medscale-contracts::process_hardening` |
| Catalog schema (`2,266` entries), recommender, cards, manifest diff | `PARTIAL` | `PARITY_COMPLETE` | `crates/medscale-pack/src/{catalog,ecosystem_v4}.rs`, Desktop `Models` |
| Unified runtimes (Candle SafeTensors + GGUF, `tract-onnx`, GLiNER, Whisper, T5 Seq2Seq), `DSSE`/`OMAE`, OS host metrics, `1,473` executed models | `PARTIAL` | `MEDSCALE_SUPERIOR` | `crates/medscale-pack/src/*_runtime.rs`, `host_metrics.rs`, `wave_c_real_execution_7_models.json` |
| International & clinical validators (`53` total), PII merge, `25` privacy policies, cascade, streaming, v22 `surrogate_vault`, Risk & calibrated DP v22 ledger | `PARTIAL` | `MEDSCALE_SUPERIOR` | `identifier_validators.rs`, `privacy_v4.rs`, `medscale-storage` `v22` |
| Clinical NLP (Sections, ConText, Sig, MedRec, Dosing, Coref, TNM, HGVS+PGx, UCUM/Vitals, TIMEX3, CIRCE, Offline Grounding, Output Verifier) | `MISSING`/`STUB_ONLY` | `MEDSCALE_SUPERIOR` | `clinical_nlp_v4.rs`, `ucum_v4.rs`, CLI `clinical`, Desktop `Clinical` |
| Pure-Rust multimodal (`HTML`/`MD`/`RTF`/`EML`/`OOXML`/`PDF`/`EPUB`/`CSV`/`JSONL`/`vCard`/`iCal`/Media/`EDF`/`aECG`/`WFDB`), DICOM PS3.15 (Implicit/Explicit VR, Safe Private, Blackout) | `PARTIAL` | `MEDSCALE_SUPERIOR` | `multimodal_v4.rs`, `dicom_v4.rs`, Desktop `Clinical` |
| Healthcare interop (FHIR R4/R5/Bulk NDJSON, US Core, SMART, HL7v2, C-CDA, X12 837, OMOP v5.4, DHIS2 `<5`, openEHR) | `PARTIAL` | `MEDSCALE_SUPERIOR` | `interop_v4.rs`, `safe_harbor.rs`, CLI `interop`, Desktop `Governance` |
| `MedAgent` ActionGraph/FSM/`ApprovalToken`/`WorkflowSnapshotV4`, `15`-tool `ConsentReceipt` MCP, persistent Bearer `@medscale/sdk`-compatible `medscale serve` | `PARTIAL` | `MEDSCALE_SUPERIOR` | `agent_eval_v4.rs`, `wave3_ops.rs`, Desktop `Governance`/`Intelligence` |
| Eval harness (Span/Relation F1, ECE, leakage guard, DUA guard, Bootstrap 95% CI, Subgroup Fairness) | `MISSING` | `PARITY_COMPLETE` | `agent_eval_v4.rs`, CLI `eval`, Desktop `Intelligence` |
| Absorbed Ecosystem Kits, SDKs & Skills (`1,547` `.py` modules, `@medscale/sdk`, Go, Web/Cross-Platform kits, Enterprise dbt/K8s, `75` skill packs) + `python_bridge` | `MISSING` | `PARITY_COMPLETE` | `integrations/*`, `crates/medscale-core/src/python_bridge.rs` |
| Copyleft/Proprietary/DUA/Restricted Terminologies (`extract-msg`, `sdcMicro`, `MedCAT`, ML Kit, `synthvision`/`welna`, `i2b2`/`n2c2`/`MIMIC`, `SNOMED`/`CPT`/`UMLS`) | `BLOCKED_EXTERNAL_RIGHTS` | `BLOCKED_EXTERNAL_RIGHTS` | Quarantined & negative-control tested |
