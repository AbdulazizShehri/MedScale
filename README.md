# MedScale

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/medscale-horizontal-white.svg">
  <img src="assets/brand/medscale-horizontal-black.svg" alt="MedScale" width="304">
</picture>

**Free, local-first desktop and CLI Clinical Intelligence OS for trustworthy health workflows, privacy protection, clinical analysis, and local model execution.**

[![CI](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml)
[![Desktop E2E](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

MedScale is an open-source Rust-first platform built around one governing principle: **Evidence first. Action second.** The trusted Rust Core owns encrypted records, privacy gates, provenance, policy checks, and hash-chained audit logs. The Desktop app, CLI, local loopback HTTP service, and MCP stdio server all present that single Core's verified decisions without cloud lock-in or mandatory accounts.

> [!NOTE]
> **MedScale `0.1.0-beta.1` (Public Engineering Beta) is published.** Verified binaries for Windows, macOS, Linux, and the CLI are available on [`https://medscale.si/download/`](https://medscale.si/download/) and [GitHub Releases (`v0.1.0-beta.1`)](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (`immutable: true`, SLSA v1 provenance attested; Windows/Linux/CLI binaries are unsigned and macOS DMGs are ad-hoc signed/not notarized — see [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md) and [`docs/release/CODE_SIGNING_POLICY.md`](docs/release/CODE_SIGNING_POLICY.md)). Synthetic workspaces and opted-in, licensed nonpatient speech only; **patient records and live clinical deployment are not authorized** (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `RELEASE_READY=false`).

## Core capabilities

- **Free, local-first & private by default:** zero mandatory accounts or cloud calls; outbound actions are explicitly gated and default-denied.
- **SQLCipher-encrypted vaults:** 64 MiB Argon2id KDF, secret memory zeroization, crash-dump hardening, keyed HMAC sealed blobs, 15-minute idle auto-lock, verified backup/restore, encrypted AEAD surrogate vault (`v22`), and differential-privacy budget ledger (`v22`).
- **Privacy & de-identification:** `53` international and clinical identifier validators, `25` configurable policy presets (including Saudi PDPL and HIPAA Safe Harbor), cascade routing, UTF-8 streaming de-identification, Arabic-Indic numerals, Hijri Umm al-Qura & Bikram Sambat calendar shifting, RTL `FSI`/`PDI` isolation, and `k`/`l`/`t` re-identification risk scoring.
- **Deterministic clinical analysis & unit safety:** LOINC sectioning, negation/temporality/experiencer assertion detection, prescription Sig parsing, medication reconciliation, guarded dosing advisories, SDOH extraction, AJCC TNM staging, HGVS/PGx variant parsing, compositional UCUM parsing & analyte conversion, TIMEX3 normalization, CIRCE cohort compilation, offline term grounding (refusing unbundled restricted terminologies), and extractive claim verification.
- **Pure-Rust multimodal, ECG & DICOM PS3.15:** PDF/OOXML/EPUB/HTML/Markdown/RTF/EML/CSV/JSONL/vCard/iCal/image/WAV/MP3/EDF+/HL7 aECG XML/WFDB header scrubbing plus clean-room DICOM Part 10 PS3.15 de-identification (Explicit & Implicit VR LE, Safe Private creator block retention, pixel blackout, `(0028,0301)` `BurnedInAnnotation` update).
- **Healthcare interoperability:** FHIR R4 & R5 `$de-identify`, US Core integrity, Bulk FHIR NDJSON, SMART least-privilege scope audits, HL7v2, C-CDA XML, X12 837, OMOP CDM v5.4 projection, DHIS2 (`<5` suppression), and openEHR composition scrubbing.
- **Unified local model runtimes & real offline speech/NER:** Pure-Rust Candle (SafeTensors XLM-RoBERTa/BERT/Llama/Qwen/Gemma/GGUF & Whisper ASR English/Arabic), `tract-onnx`, GLiNER zero-shot spans, and T5 seq2seq, strictly separating catalogued, downloaded, admitted, and executed states.
- **Governed agents, MCP, local API & multi-language SDKs:** `ActionGraph` DAG & clinician `waiting-review` workflow snapshots, single-use `approval` tokens, `16`-tool MCP stdio server with HMAC consent receipts and SSRF DNS/IP guards, Bearer-authenticated local `medscale serve`, zero-dependency stdlib Python package (`integrations/clinical-evidence-python`), TypeScript `@medscale/sdk`, Go SDK, and web/cross-platform kits.

## Get started

**Requirements:** a Rust toolchain matching [`rust-toolchain.toml`](rust-toolchain.toml), plus Windows Strawberry Perl + NASM when compiling vendored OpenSSL/SQLCipher natively.

```sh
git clone https://github.com/AbdulazizShehri/MedScale.git
cd MedScale
cargo fmt --all -- --check
cargo run -p medscale-cli --locked -- --version
cargo run -p medscale-cli --locked -- doctor
```

For Desktop development and bundling instructions, see [`apps/desktop-tauri/README.md`](apps/desktop-tauri/README.md). For platform signing transparency (unsigned Windows/Linux binaries and ad-hoc macOS bundles), see [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md).

## Architecture

| Path | Purpose |
|---|---|
| [`crates/`](crates/) | Trusted Core, SQLCipher storage, contracts, clinical NLP/privacy/eval, FHIR/interop, local model runtimes/multimodal/DICOM packs, and CLI |
| [`apps/desktop-tauri/`](apps/desktop-tauri/) | Tauri 2 + React/TypeScript Windows/macOS/Linux Desktop application |
| [`integrations/`](integrations/) | Zero-dep stdlib Python clinical package, `@medscale/sdk`, Go SDK, web/cross-platform kits, skill packs, enterprise deployment templates |
| [`docs/`](docs/) | Architecture, product truth, legal notices, release distribution, qualification records, and engineering handoff |
| [`fixtures/`](fixtures/) · [`specs/`](specs/) · [`evidence/`](evidence/) | Synthetic fixtures, technical specs, and reproducible test/benchmark evidence |
| [`third_party/`](third_party/) · [`vendor/`](vendor/) | Pinned third-party resources and verbatim licenses/notices |

## Join the community

- [Start contributing](CONTRIBUTING.md) · [Community governance](GOVERNANCE.md) · [Getting help](SUPPORT.md)
- [Report a security vulnerability privately](SECURITY.md) — please never upload real patient records anywhere in issues, screenshots, or logs.

## Development support

Inference supported by [bf16.ai](https://bf16.ai) through an offered development-only API credit grant (activation pending). No real patient data or clinical workloads are sent to this service.

## Security, attribution and license

MedScale first-party code is licensed under the **[Apache License 2.0](LICENSE)**. Bundled third-party components, model catalog metadata, typography (`Inter` / `JetBrains Mono` OFL-1.1), and datasets preserve their own original licenses and notices (see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)).

## Maintainer and contributor guidance

The [contribution guide](CONTRIBUTING.md), [engineering guide](docs/engineering/CONTRIBUTING.md), [public qualification evidence](docs/qualification/), and GitHub Issues provide the shared context needed to contribute. Internal execution plans and editor-specific agent instructions are not part of the public project API.

## Working on MedScale

- Product identity architecture, capability matrix, provenance, and benchmarks: [`docs/identity/`](docs/identity/)
- Final engineering status & published `v0.1.0-beta.1` verification: [`docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md`](docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md)
- Distribution, zero-cost signing policy, SignPath packet & Microsoft Store MSIX guide: [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md) · [`docs/release/CODE_SIGNING_POLICY.md`](docs/release/CODE_SIGNING_POLICY.md) · [`docs/release/SIGNPATH_APPLICATION_PACKET.md`](docs/release/SIGNPATH_APPLICATION_PACKET.md) · [`docs/release/MICROSOFT_STORE_SUBMISSION.md`](docs/release/MICROSOFT_STORE_SUBMISSION.md)
