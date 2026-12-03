# MedScale Product Identity & Architecture

**Product:** MedScale Clinical Intelligence OS  
**Repository:** `https://github.com/AbdulazizShehri/MedScale`  
**Website:** `https://medscale.si` (serves the immutable `v0.1.0-beta.1` preview installers while full `v0.1.0` qualification proceeds)  
**First-Party License:** Apache License, Version 2.0 ([`LICENSE`](../../LICENSE))

---

## 1. Unified Product Architecture ("One Product. One Identity.")

MedScale is a self-contained, local-first Clinical Intelligence OS written in safe pure Rust (`crates/`) with a hardened Tauri desktop application (`apps/desktop-tauri/`), a Next.js web portal (`web/`), and a unified multi-language ecosystem (`integrations/`):

| Layer | Canonical Path | Purpose & Boundary |
|---|---|---|
| **Contracts & Policy Envelopes** | `crates/medscale-contracts/` | Request/response schemas (`clinical_privacy_v4`, `intelligence_interop_v4`, `packs`, `medagent`), capability gates, crash-dump hardening (`disable_crash_dumps`) |
| **Pure-Rust Inference & Multimodal** | `crates/medscale-pack/` | Candle SafeTensors / Whisper ASR / T5 Seq2Seq / Sequence Classifier / GGUF, `tract-onnx` with plan cache, GLiNER zero-shot spans, `EntityAggregation::TokenBaseline`, PS3.15 DICOM Part 10 de-identification (`dicom_v4`), multimodal extractors (`multimodal_v4`), 53 identifier validators (`identifier_validators`), 2,266-model catalog (`catalog`, `ecosystem_v4`) |
| **Deterministic Clinical & Risk Engine** | `crates/medscale-clinical/` | Privacy policy presets (`25` incl. `saudi_pdpl`), multi-calendar date shift (`Gregorian`, `Hijri`, `SolarHijri`, `BikramSambat`, `Ethiopian`, `ThaiBuddhist`), RTL Bidi isolation, `k`/`l`/`t` + prosecutor/journalist/marketer risk, clinical NLP (`sections`, `ConText`, `Sig`, med-rec, dosing, SDOH, coref, TNM, HGVS/PGx, TIMEX3, CIRCE, extractive verifier), `AgentGovernance` + MCP security/SSRF + DUA-guarded eval, governed Clinical Skills (`5` packs / `74` `SKILL.md`) |
| **Healthcare Interoperability** | `crates/medscale-fhir/` | FHIR R4/R5 `$de-identify`, US Core & bundle integrity, Bulk FHIR NDJSON, SMART scope audit, HL7v2, C-CDA XML, X12 837/835, OMOP CDM v5.4, DHIS2 small-cell suppression, openEHR, compositional UCUM v4 |
| **Encrypted Persistence** | `crates/medscale-storage/` | SQLCipher AES-256-CBC longitudinal vault (Schema `v22`), 64 MiB Argon2id KDF, fail-closed `surrogate_vault` (`k1_<hmac>.sealed` blobs) and `dp_budget_ledger` |
| **Authority Core** | `crates/medscale-core/` | Single authority boundary (`CoreFacade`, `CliSession`), `authority/medagent`, supervised out-of-process `python_bridge` (no `pyo3`), offline `network` broker |
| **Native CLI** | `crates/medscale-cli/` | Single compiled binary (`medscale`): `privacy`, `clinical`, `units`, `multimodal`, `dicom`, `interop`, `eval`, `batch`, `mcp`, `serve` (HTTP/1.1 Keep-Alive), `skills`, `worker` (with legacy `python-worker` alias), `med-agent`, `packs` |
| **Desktop OS** | `apps/desktop-tauri/` | Native desktop shell with InPrivate WebView2 / WKWebView, zero remote origins CSP, Dark/Light design system, `ClinicalWorkerStudio`, `ClinicalSkillsStudio`, `MultimodalDicomWorkbench`, `ClinicalUnitWorkbench`, `CatalogInspector` model card inspector, and accessibility audit coverage |
| **Ecosystem & SDKs** | `integrations/` | `clinical-evidence-python` (`medscale_clinical`), `medscale-sdk-ts` (`@medscale/sdk`), `medscale-kit-web` (`@medscale/kit-{web,tauri,electron}`), `medscale-sdk-go`, `medscale-cross-platform` (`Swift MedScaleKit`, `Android si.medscale:medscalekit` without proprietary ML Kit, `Flutter`, `React Native`), `medscale-skills`, `medscale-enterprise` |

---

## 2. Boundary & Governance Invariants

1. **Source & Runtime Separation:** Rust Core, CLI, and Desktop never embed a Python interpreter (`no pyo3`). Optional Python evidence workers run strictly out-of-process over env-cleared stdio (`medscale worker` / `ClinicalWorkerStudio`).
2. **Unified MedScale Catalog Identity & Alias Resolution:** All `2,266` catalog entries in `third_party/medscale-model-catalog-v3/models.jsonl` (`sha256:805e79f7db5514cf308c6deffa67d72c4ce9a59bf4e54487d2783eecbb1e34ab`) resolve deterministically into collision-free MedScale catalog identities (`medscale_catalog_id`, `display_name`) paired with preserved upstream provenance (`source_repo_id`, `source_publisher`, `source_revision`, `license`, `architecture`, `family` / `model_family`, `task`, `param_count` / `parameter_count`, `formats` / `format`, `runtime_expectation` / `runtime_compatibility`, `status` / `execution_status`, `provenance` — where `family`, `param_count`, `formats`, `runtime_expectation`, and `status` are the Rust `CatalogRow` / `CatalogRowView` contract fields). Product UIs and human-readable views display `display_name` + `medscale_catalog_id` primarily while keeping `source_repo_id`, publisher, pinned revision, license, and explicit third-party authorship notices accessible in dedicated Source, License & Provenance panels. Core, CLI, Desktop, Python, TypeScript/Web, Go, and Android surfaces resolve `medscale/...` aliases cleanly alongside immutable `source_repo_id` strings.
3. **Unchanged Release & Clinical Gates:**
   - `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
   - `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
   - `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`
   - `RELEASE_READY=false` (`v0.1.0-beta.1` immutable preview assets are live on `medscale.si`, while full `v0.1.0` qualification remains open)
