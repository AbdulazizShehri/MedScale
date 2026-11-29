# OpenMed Ecosystem Inventory & Absorption Map

**Last Updated:** 2026-11-29  
**Upstream Pins Audited:**
- `https://github.com/maziyarpanahi/openmed` — tag `v4.0.0`, commit `5b79cae5df6bc22b0fcdc799be480ee4ffc23c57` (Apache-2.0)
- `https://github.com/openmed-labs/openmed-agent` — tag `v1.0.3`, commit `ded6e57b5b93cb6dc849c8639662b381179697c7` (Apache-2.0; open offline agent governance specs live under `openmed/agent/` in `5b79cae5`)
- Read-only model catalog pin: `models.jsonl` at `ea920f36fadd7b45935247d639f0ffa1ef493b23` (byte-identical to `v4.0.0`, `2,266` entries, `3,057,702` bytes, `sha256:805e79f7db5514cf308c6deffa67d72c4ce9a59bf4e54487d2783eecbb1e34ab`)

---

## 1. Complete Upstream Source Tree (`openmed@v4.0.0`) & MedScale Mapping

| Upstream Path (`openmed@v4.0.0`) | Upstream Inventory | MedScale Native / Absorbed Surface | Disposition |
|---|---|---|---|
| `openmed/agent/` | `72` `.py` files | `crates/medscale-clinical/src/agent_eval_v4.rs` + `crates/medscale-core/src/medagent.rs` + `integrations/clinical-evidence-python/src/medscale_clinical/agent/` | **Absorbed & Strengthened** (`ActionGraph` DAG, FSM, single-use HMAC `ApprovalToken`, `WorkflowSnapshotV4`, persistent SQLCipher `MedAgent`) |
| `openmed/cli/` | `43` `.py` files | `crates/medscale-cli/src/{main,wave3_ops,clinical_v4,privacy_gate,pack,vault_session}.rs` + `medscale_clinical/cli/` | **Absorbed & Strengthened** (Native compiled CLI, zero Python runtime required) |
| `openmed/clinical/` | `302` `.py` files | `crates/medscale-clinical/src/clinical_nlp_v4.rs` + `crates/medscale-fhir/src/units/ucum_v4.rs` + `medscale_clinical/clinical/` | **Absorbed & Strengthened** (Sections, ConText, Sig, MedRec, Dosing, SDOH, Coref, TNM, HGVS+PGx, Vitals/UCUM, TIMEX3, CIRCE, Verifier) |
| `openmed/compliance/` | `24` `.py` files | `crates/medscale-core/src/authority/safe_harbor.rs` + `crates/medscale-clinical/src/privacy_v4.rs` + `medscale_clinical/compliance/` | **Absorbed & Strengthened** (Structural HIPAA, Part 11, ISO 27701, DSAR, PDPL, GDPR, HIPAA, EU AI Act) |
| `openmed/core/` | `135` `.py` files | `crates/medscale-core/`, `crates/medscale-pack/src/{catalog,ecosystem_v4,identifier_validators}.rs`, `medscale_clinical/core/` | **Absorbed & Strengthened** (`53` validators, `25` privacy policies, calendars, HMAC date shift, JCS/OMAE/DSSE, stdlib Python without `faker`/`pydantic`) |
| `openmed/eval/` | `215` `.py` files | `crates/medscale-clinical/src/agent_eval_v4.rs` + `medscale_clinical/eval/` + CLI `eval` + Desktop `Intelligence` | **Absorbed & Strengthened** (Span/Relation F1, ECE, leakage guard, DUA guard, seeded Bootstrap 95% CI, Subgroup Fairness) |
| `openmed/guard/` & `traces/` | `8` + `14` `.py` files | `crates/medscale-clinical/src/{agent_eval_v4,clinical_nlp_v4}.rs` + `medscale_clinical/{guard,traces}/` | **Absorbed** (NFKD/homoglyph prompt-injection scan, extractive claim verification, hash-chained audit) |
| `openmed/interop/` | `131` `.py` files | `crates/medscale-fhir/src/interop_v4.rs` + `crates/medscale-fhir/src/{extractors,lexical}.rs` | **Absorbed & Strengthened** (FHIR R4/R5/Bulk NDJSON, SMART, HL7v2, C-CDA, X12 837, OMOP v5.4, DHIS2 `<5`, openEHR) |
| `openmed/mcp/` | `9` `.py` files | `crates/medscale-clinical/src/agent_eval_v4.rs` + `crates/medscale-cli/src/wave3_ops.rs` (`medscale mcp --stdio`) | **Absorbed & Strengthened** (`16` tools, `11` read-only incl. `medscale.skills.discover` + `5` HMAC `ConsentReceipt`-enforced, SSRF DNS/IP/ULA/NAT64 guard) |
| `openmed/multimodal/` | `153` `.py` files | `crates/medscale-pack/src/{multimodal_v4,dicom_v4}.rs` + `medscale-cli` (`multimodal`, `dicom`) | **Absorbed & Strengthened** (Pure-Rust PDF/OOXML/EPUB/HTML/MD/RTF/EML/CSV/JSONL/vCard/iCal/PNG/JPG/WAV/MP3/EDF/aECG/WFDB & Part 10 PS3.15 DICOM; zero PyMuPDF; `.msg` GPL-3.0 quarantined) |
| `openmed/{ner,models,onnx,torch,mlx,coreml,gguf,zero_shot}/` | `28+13+12+21+7+3+3+2` `.py` files | `crates/medscale-pack/src/{candle_runtime,onnx_runtime,gliner_runtime,asr_runtime,generation_runtime,seq2seq_runtime,mlx_layout,pack_runtime,host_metrics,compatibility}.rs` | **Absorbed in Pure Rust** (Candle SafeTensors + GGUF, `tract-onnx`, GLiNER, Whisper ASR, T5 Seq2Seq, DistilBERT SeqClass, Metal/CUDA/MLX layout + host metrics without `psapi.dll`) |
| `openmed/processing/` & `structured/` | `29` + `64` `.py` files | `crates/medscale-pack/src/token_windows.rs`, `crates/medscale-clinical/`, `medscale_clinical/{processing,structured}/` | **Absorbed** (ICU grapheme break rules, structured anonymizers) |
| `openmed/risk/` | `38` `.py` files | `crates/medscale-clinical/src/privacy_v4.rs` + `crates/medscale-storage/src/privacy_gate.rs` (Schema v22 `dp_budget_ledger`, `surrogate_vault`) | **Absorbed & Strengthened** (`k`/`l`/`t`, prosecutor/journalist/marketer, calibrated Laplace/Gaussian DP + SQLCipher v22 fail-closed ledger) |
| `openmed/service/` | `95` `.py` files | `crates/medscale-cli/src/wave3_ops.rs` (`medscale serve`) + `medscale-core` + `medscale_clinical/service/` | **Absorbed & Strengthened** (Persistent HTTP/1.1 Keep-Alive `--max-requests 0`, `TCP_NODELAY`, constant-time Bearer auth, `--allow-non-loopback` guard, 64 KiB cap, `@medscale/sdk` + NDJSON streams + strict `WorkflowSnapshot` + `/v1/skills*`) |
| `openmed/{integrations,plugins,deploy,training,skills,utils}/` | `22+5+3+71+2+6` `.py` files | `integrations/clinical-evidence-python/src/medscale_clinical/` (`worker_stdio.py`), `crates/medscale-core/src/python_bridge.rs` (no `pyo3`) | **Absorbed & Supervised** (Zero-dep stdlib Python worker & Desktop `PythonWorkerStudio`, symlink-hardened; unbundled training runtimes documented honestly) |
| `clients/typescript/` | TypeScript SDK | `integrations/medscale-sdk-ts/` (`@medscale/sdk`) | **Absorbed & CI-Tested** (`MedScaleClient`, `GovernedWorkflowClient`, live `medscale serve` tests & Node 22 CI) |
| `clients/go/` | Go client SDK | `integrations/medscale-sdk-go/` | **Absorbed & CI-Tested** (Apache-2.0 Go SDK running `go test ./...` in CI) |
| `js/` | `57` `.ts`/`.js` sources | `integrations/medscale-kit-web/` (`@medscale/kit-web`, `@medscale/kit-tauri`, `@medscale/kit-electron`) | **Absorbed & CI-Tested** (Preserving Apache-2.0 attribution; `@medscale/kit-*` package identity, tested in CI) |
| `swift/` & `android/` (excl. `openmedkit-mlkit`) | `214` Swift + `164` Kotlin/Java | `integrations/medscale-cross-platform/` (`440` files across Swift, Android source-only, Flutter, React Native) | **Absorbed & License-Audited** (Proprietary Google ML Kit excluded; RN packages TS-typechecked; Swift/Android/Flutter native toolchains not installed on Windows host) |
| `integrations/dbt/` & deploy kits | `dbt` + K8s templates | `integrations/medscale-enterprise/` (`51` files) | **Absorbed** |
| `skills/` | `75` skill directories (`74` `SKILL.md`) | `integrations/medscale-skills/` (`89` files) + `crates/medscale-clinical/src/skills_v4.rs` + CLI `skills` + Desktop `ClinicalSkillsStudio` | **Absorbed & Executable** (`5` curated packs / `74` governed `SKILL.md` skills with integrity digests, `/v1/skills*`, & MCP discovery) |
| `models.jsonl` | `2,266` model entries | `third_party/medscale-model-catalog-v3/models.jsonl` + `compatibility.rs` (`1,473` executed) + `evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json` (`1,482` receipts) | **Byte-Identical Catalog + 7-Family Real Weight Execution** |

---

## 2. Out-of-Scope / Quarantined External Ecosystems (`BLOCKED_EXTERNAL_RIGHTS`)

| Repository / Component | Reason | MedScale Enforcement |
|---|---|---|
| `openmed-labs/synthvision`, `openmed-labs/welna` | GitHub repository metadata shows `license: null` (no explicit OSI license grant) | Excluded from source transplant & documented in provenance |
| `extract-msg` (`.msg` parser) | `GPL-3.0` copyleft license incompatible with Apache-2.0 | Explicitly refused by `refuse_outlook_msg_gpl3` (`multimodal_v4.rs` & CLI/Desktop UI) |
| `sdcMicro` (`GPL-2.0-or-later`), `MedCAT` (`Elastic-2.0`), `Aksharamukha` (`AGPL-3.0`), `com.google.mlkit` (Proprietary) | Copyleft / non-OSI / proprietary license incompatibilities | Quarantined by `external_artifact_verify`, `interop_v4`, and `cross-platform` exclusions |
| `i2b2`, `n2c2`, `SHAC`, `MADE`, `THYME`, `MedNLI`, `MIMIC-III/IV`, `SHIELD`, `RadGraph`, `BioRED`, `CBLUE`, `MasakhaNER` | Third-party DUA / credentialed access | Excluded from repo; guarded by `validate_dua_dataset_path` (`agent_eval_v4.rs`) |
| `SNOMED CT`, `CPT`, full `UMLS`, full `LOINC` releases | Proprietary / restricted clinical terminology distribution licenses | Excluded from repo; refused by `ground_clinical_term_offline` & `check_restricted_terminology_bundle` |
