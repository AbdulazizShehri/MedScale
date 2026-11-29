# MedScale Product Truth

## Product
MedScale is a local-first **Clinical Intelligence OS** for clinicians, care teams, operators, and technical builders. Desktop and CLI are the primary launch surfaces, backed by one trusted Rust Core, an optional local HTTP service (`medscale serve`), stdio MCP (`medscale mcp`), and multi-language client SDKs/kits (`integrations/`). Mobile applications come only after Desktop + CLI launch quality is established.

## Core promise
**Evidence first. Action second.** MedScale turns trusted longitudinal health data into understandable, source-aware workflows without weakening authority, privacy, or evidence boundaries.

## Launch surfaces
- **Desktop**: the primary visual product (`apps/desktop-tauri/`) for daily clinical, privacy, multimodal/DICOM, governance, model, and operational work.
- **CLI**: a first-class, scriptable native binary (`crates/medscale-cli/`) sharing the exact authority and capability model as Desktop, including streaming de-identification, clinical NLP, DICOM/multimodal scrubbing, healthcare interchange, agent governance, MCP, and evaluation harnesses.
- **Local Service & Ecosystem SDKs**: loopback-default `medscale serve` (persistent `--max-requests 0` option, constant-time Bearer authentication, bounded request envelopes), stdio MCP with HMAC `ConsentReceipt` enforcement, zero-dependency Python clinical engine (`medscale_clinical`), TypeScript `@medscale/sdk`, Go SDK, and web/cross-platform kits.
- **Mobile**: deferred until Desktop + CLI launch; cross-platform source kits exist for future integration.

## Product principles
1. Local-first and private by default (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED` until explicit review and authorization).
2. One Rust authority path for Desktop, CLI, local HTTP service, and MCP.
3. Evidence, provenance, and residual checks remain visible first-class concepts.
4. AI and automated workflows may analyze, extract, and propose (`waiting-review`); authority-changing mutations remain human-reviewed.
5. Fast native execution (`--release` Rust Core) paired with SQLCipher AES-256 encryption, Argon2id KDF, secret zeroization, and crash-dump hardening.
6. Synthetic and permitted fixtures only unless explicit authorization grants otherwise.

## Experience target
The product feels precise, quiet, fast, inspectable, and unmistakably MedScale: founder-supplied symbol (2026-11-05), founder-approved wordmark (2026-10-22), Inter & JetBrains Mono NL typography, layered monochrome surfaces with restrained sky-blue interactive focus and orange review/attention accents (status never relies on color alone).

Models remain first-class inspected objects separating **catalogued**, **downloaded**, **admitted**, **executed-tested**, and **clinically validated** states. External model acquisition always requires explicit user consent, disk preflight, and digest verification.

## User jobs covered across Desktop & CLI
- Vault lifecycle: create, unlock, 15-minute idle auto-lock, recovery codes, backup, verified restore.
- Privacy & risk: `53` deterministic international/clinical identifier validators, `25` policy profiles (including Saudi PDPL), cascade & streaming de-identification, multi-calendar date shift (Gregorian, Hijri Umm al-Qura, Bikram Sambat) with RTL isolation, AEAD surrogate vault (`v22`), `k`/`l`/`t` & prosecutor/journalist/marketer risk, calibrated DP ledger (`v22`), and regulatory compliance receipts.
- Clinical & multimodal intelligence: LOINC sections, ConText negation/temporality/experiencer, `Sig` parser, med reconciliation, guarded dosing, SDOH, AJCC TNM staging, HGVS/PGx alleles, compositional UCUM vitals, TIMEX3, CIRCE cohort compilation, offline term grounding (refusing unbundled restricted terminologies), output claim verification, pure-Rust document/aECG/WFDB scrubbers, and clean-room DICOM Part 10 PS3.15 de-identification.
- Healthcare interchange & governance: FHIR R4/R5/Bulk NDJSON `$de-identify`, US Core integrity, SMART scope audit, HL7v2, C-CDA, X12 837, OMOP CDM v5.4, DHIS2 (`<5` suppression), openEHR composition, `ActionGraph`/`ApprovalToken`/`WorkflowSnapshot` review gates, `15`-tool `ConsentReceipt` MCP, evaluation F1/ECE/bootstrap CI/subgroup fairness, and DUA external-path guards.

## Non-goals for this phase
- `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED` (no real patient data in sample or beta workflows).
- `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED` (not a cleared medical device).
- `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`.
- No mandatory cloud account or runtime cloud dependency.
- No fake organizational sign-in.
- No claim of paid code signing or macOS notarization without real credentials (`unsigned` on Windows/Linux, `ad-hoc` on macOS).
