# MedScale

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/medscale-horizontal-white.svg">
  <img src="assets/brand/medscale-horizontal-black.svg" alt="MedScale" width="304">
</picture>

**Free, Apache License 2.0, local-first healthcare AI platform and developer toolkit — run clinical NLP, de-identification, FHIR/DICOM workflows, local Whisper speech transcription, and cataloged model evaluation directly on your own hardware.**

[![CI](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml)
[![Desktop E2E](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml)
[![Release v0.1.0](https://img.shields.io/badge/release-v0.1.0-blue.svg)](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

> [!IMPORTANT]
> **MedScale [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) is now published (`immutable: true`)** at **[`https://medscale.si/download/`](https://medscale.si/download/)**, with **`MedScale 0.1.0-beta.1` (Public Engineering Beta)** at [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (`immutable: true`) preserved as fallback. Windows, Linux, and CLI archives are **unsigned**, and macOS DMGs are ad-hoc signed and **not notarized** (see [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md) and [`docs/release/CODE_SIGNING_POLICY.md`](docs/release/CODE_SIGNING_POLICY.md)).
>
> **Intended Use & Scope:** MedScale is an open-source research platform and developer toolkit, **not** a certified medical device (`SFDA`/`FDA`/`CE` certification is out of scope for this toolkit release). Synthetic workspaces and opted-in, licensed nonpatient speech only; **patient records and live clinical deployment are not authorized** (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `RELEASE_READY=false`).

---

## See what stays visible

[Browser demo · fixed synthetic FHIR example](https://huggingface.co/spaces/MedScale/MedScale) · [Rust and Python MCP](https://medscale.si/developers/api-mcp/)

One **synthetic** bilingual note, processed locally with the macOS arm64 v0.1.0 CLI. The middle column shows a deliberately simple Python `re.sub(r"\d+", "[NUM]", text)` baseline.

| Field | Input | Replace digit runs | MedScale v0.1.0 |
| --- | --- | --- | --- |
| Patient | Nora Salem Alqahtani | Nora Salem Alqahtani | `***` |
| Hijri date | 1447/06/12 AH | [NUM]/[NUM]/[NUM] AH | `***` AH |
| Test ID | ١٠٩٨٧٦٥٤٣٩ | [NUM] | `***` |
| Phone | +966 55 000 0000 | +[NUM] [NUM] [NUM] [NUM] | `***` |
| Pulse | ٨٨ | [NUM] | ٨٨ |
| Blood pressure | ١٣٠/٨٥ mmHg | [NUM]/[NUM] mmHg | ١٣٠/٨٥ mmHg |
| Dose | metformin 500 mg | metformin [NUM] mg | metformin 500 mg |

**Known limitation in v0.1.0:** A separate synthetic case left an Arabic-script patient name, an Arabic-Indic mobile number and a Hijri date in Arabic-Indic digits visible. Review every output. Use synthetic data only. MedScale is not a certified medical device.

<details>
<summary>Reproduce both cases locally</summary>

```sh
medscale privacy deidentify-text --policy saudi_pdpl --text 'Patient: Nora Salem Alqahtani، راجعت المريضة عيادة القلب بتاريخ 1447/06/12 AH. National ID ١٠٩٨٧٦٥٤٣٩، Phone +966 55 000 0000. النبض ٨٨ نبضة/دقيقة، الضغط ١٣٠/٨٥ mmHg، metformin 500 mg.' --json
medscale privacy deidentify-text --policy saudi_pdpl --text 'المريضة: نورة سالم القحطاني، الجوال: ٠٥٥٠٠٠٠٠٠٠، تاريخ: ١٤٤٧/٠٦/١٢هـ، النبض ٨٨، الضغط ١٣٠/٨٥، metformin 500 mg' --json
```

</details>

## Quick Start (30 Seconds)

### 1. Desktop App & Standalone CLI (`v0.1.0`)

Download verified binaries for Windows, macOS (Apple Silicon & Intel), and Linux from [`https://medscale.si/download/`](https://medscale.si/download/) or [GitHub Releases (`v0.1.0`)](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0), verify `SHA256SUMS` or GitHub SLSA provenance, and launch with zero accounts or cloud configuration:

```sh
# Verify checksum & GitHub SLSA provenance (Linux / macOS)
sha256sum -c SHA256SUMS
gh attestation verify <downloaded-file> --repo AbdulazizShehri/MedScale

# Inspect any catalog entry offline with the native Rust CLI
medscale status --json
medscale packs card --model medscale/ner-anatomy-pubmed-v2-109m --json
```

<details>
<summary>First-launch platform notes (Windows, macOS, Linux — no paid signing certificates)</summary>

- **Windows (`MedScale_0.1.0_x64-setup.exe`, portable ZIP, CLI):** Unsigned release (`SIGNING=unsigned`). Check the SHA-256 hash on the download page, then select **More info -> Run anyway** in SmartScreen (note Windows 11 Smart App Control blocks unsigned executables until SignPath OSS / Microsoft Store `#507` onboarding completes).
- **macOS (`MedScale_0.1.0_aarch64.dmg`, `MedScale_0.1.0_x64.dmg`):** Ad-hoc signed and **not notarized** (`SIGNING=ad-hoc`; standalone macOS CLI archives are **unsigned**). Drag `MedScale.app` to Applications, choose **Done**, and allow once in **System Settings -> Privacy & Security -> Open Anyway**.
- **Linux (`.deb`, `.AppImage`, CLI x64 & ARM64):** Unsigned (`SIGNING=unsigned`). Install via `sudo apt install ./MedScale_0.1.0_amd64.deb` or `chmod +x MedScale_0.1.0_amd64.AppImage`.

</details>

### 2. Local REST API, Python & TypeScript Toolkits

Start the local loopback REST service (`127.0.0.1` only) or run developer SDKs:

```sh
medscale serve --vault ./synthetic-workspace --port 8787
```

```python
# Zero-dependency Python clinical evidence toolkit (integrations/clinical-evidence-python)
from medscale_clinical.fhir import deidentify_bundle
cleaned = deidentify_bundle(synthetic_fhir_bundle)
```

```ts
// TypeScript SDK (integrations/sdk-typescript)
import { MedScaleClient } from "@medscale/sdk";
const client = new MedScaleClient({ baseUrl: "http://127.0.0.1:8787" });
const status = await client.status();
```

### 3. Build from Source

**Requirements:** a Rust toolchain matching [`rust-toolchain.toml`](rust-toolchain.toml), plus Windows Strawberry Perl + NASM when compiling vendored OpenSSL/SQLCipher natively.

```sh
git clone https://github.com/AbdulazizShehri/MedScale.git
cd MedScale
cargo fmt --all -- --check
cargo run -p medscale-cli --locked -- --version
cargo run -p medscale-cli --locked -- doctor
```

For Desktop development instructions, see [`apps/desktop-tauri/README.md`](apps/desktop-tauri/README.md).

---

## Core Capabilities

- **Free, local-first & private by default:** Zero mandatory accounts or cloud calls; outbound actions are explicitly gated and default-denied.
- **SQLCipher-encrypted vaults:** 64 MiB Argon2id KDF, secret memory zeroization, crash-dump hardening, keyed HMAC sealed blobs, 15-minute idle auto-lock, verified backup/restore, encrypted AEAD surrogate vault (`v22`), and differential-privacy budget ledger (`v22`).
- **Privacy & de-identification:** `53` international and clinical identifier validators, `25` configurable policy presets (including Saudi PDPL and HIPAA Safe Harbor), cascade routing, UTF-8 streaming de-identification, Arabic-Indic numerals, Hijri Umm al-Qura & Bikram Sambat calendar shifting, RTL `FSI`/`PDI` isolation, and `k`/`l`/`t` re-identification risk scoring.
- **Deterministic clinical analysis & unit safety:** LOINC sectioning, negation/temporality/experiencer assertion detection, prescription Sig parsing, medication reconciliation, guarded dosing advisories, SDOH extraction, AJCC TNM staging, HGVS/PGx variant parsing, compositional UCUM parsing & analyte conversion, TIMEX3 normalization, CIRCE cohort compilation, offline term grounding (refusing unbundled restricted terminologies), and extractive claim verification.
- **Multimodal, ECG & DICOM PS3.15:** PDF/OOXML/EPUB/HTML/Markdown/RTF/EML/CSV/JSONL/vCard/iCal/image/WAV/MP3/EDF+/HL7 aECG XML/WFDB header scrubbing plus clean-room DICOM Part 10 PS3.15 de-identification, in-memory `StreamingTesseractEngine` OCR (`eng` + `ara`, zero temp files when host `tesseract` is present), and local Whisper speech transcription.
- **Healthcare interoperability:** FHIR R4 & R5 `$de-identify`, US Core integrity, Bulk FHIR NDJSON, SMART least-privilege scope audits, HL7v2, C-CDA XML, X12 837, OMOP CDM v5.4 projection, DHIS2 (`<5` suppression), and openEHR composition scrubbing.
- **Unified local model runtimes & catalog (`2,266` entries):** Pure-Rust Candle (SafeTensors XLM-RoBERTa/BERT/Llama/Qwen/Gemma/GGUF & Whisper ASR English/Arabic), `tract-onnx`, GLiNER zero-shot spans, and T5 seq2seq, strictly separating catalogued, downloaded, admitted, and executed states (`medscale/<slug>`).
- **Governed agents, MCP, local API & multi-language SDKs:** `ActionGraph` DAG & clinician `waiting-review` workflow snapshots, single-use `approval` tokens, `16`-tool MCP stdio server with HMAC consent receipts and SSRF DNS/IP guards, Bearer-authenticated local `medscale serve`, zero-dependency stdlib Python package (`integrations/clinical-evidence-python`), TypeScript `@medscale/sdk`, Go SDK, and web/cross-platform kits.

---

## Architecture

| Path | Purpose |
|---|---|
| [`crates/`](crates/) | Trusted Core, SQLCipher storage, contracts, clinical NLP/privacy/eval, FHIR/interop, local model runtimes/multimodal/DICOM packs, and CLI |
| [`apps/desktop-tauri/`](apps/desktop-tauri/) | Tauri 2 + React/TypeScript Windows/macOS/Linux Desktop application |
| [`integrations/`](integrations/) | Zero-dep stdlib Python clinical package, `@medscale/sdk`, Go SDK, web/cross-platform kits, skill packs, enterprise deployment templates |
| [`web/`](web/) | Static Next.js website source for [`https://medscale.si`](https://medscale.si) |
| [`docs/`](docs/) | Architecture, product truth, legal notices, release distribution, qualification records, and engineering handoff |
| [`fixtures/`](fixtures/) · [`specs/`](specs/) · [`evidence/`](evidence/) | Synthetic fixtures, technical specs, and reproducible test/benchmark evidence |
| [`third_party/`](third_party/) · [`vendor/`](vendor/) | Pinned third-party resources and verbatim licenses/notices |

## Join the community

Start with the [synthetic FHIR walkthrough](examples/synthetic-fhir-workspace/). Which step was hardest to follow? [Tell us in the welcome thread](https://github.com/AbdulazizShehri/MedScale/discussions/582). English and Arabic are welcome.

- [Ask a question](https://github.com/AbdulazizShehri/MedScale/discussions/categories/q-a) · [Propose a change](https://github.com/AbdulazizShehri/MedScale/discussions/categories/ideas) · [Share a reproducible example](https://github.com/AbdulazizShehri/MedScale/discussions/categories/show-and-tell)
- [Find a first issue](https://github.com/AbdulazizShehri/MedScale/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) · [Review a pull request](https://github.com/AbdulazizShehri/MedScale/pulls)

- [Start contributing](CONTRIBUTING.md) · [Community governance](GOVERNANCE.md) · [Getting help](SUPPORT.md)
- [Explore Model Catalog (`medscale.si/models`)](https://medscale.si/models/) · [Report a security vulnerability privately](SECURITY.md) — please never upload real patient records anywhere in issues, screenshots, or logs.

## Security, attribution and license

MedScale first-party code is licensed under the **[Apache License 2.0](LICENSE)**. Bundled third-party components, model catalog metadata, typography (`Inter` / `JetBrains Mono` / `Noto Sans Arabic` OFL-1.1), and datasets preserve their own original licenses and notices (see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)).

## Maintainer and contributor guidance

The [contribution guide](CONTRIBUTING.md), [engineering guide](docs/engineering/CONTRIBUTING.md), [public qualification evidence](docs/qualification/), and GitHub Issues provide the shared context needed to contribute. Internal execution plans and editor-specific agent instructions are not part of the public project API.

## Working on MedScale

- Release `v0.1.0` qualification, signed policy & fallback notes: [`docs/release/RELEASE_CANDIDATE_0.1.0.md`](docs/release/RELEASE_CANDIDATE_0.1.0.md) · [`docs/release/FINAL_RELEASE_AND_DISTRIBUTION_HANDOFF.md`](docs/release/FINAL_RELEASE_AND_DISTRIBUTION_HANDOFF.md)
- Product identity architecture, capability matrix, provenance, and benchmarks: [`docs/identity/`](docs/identity/)
- Final engineering status & published `v0.1.0-beta.1` verification: [`docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md`](docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md)
- Distribution, zero-cost signing policy, SignPath packet & Microsoft Store MSIX guide: [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md) · [`docs/release/CODE_SIGNING_POLICY.md`](docs/release/CODE_SIGNING_POLICY.md) · [`docs/release/SIGNPATH_APPLICATION_PACKET.md`](docs/release/SIGNPATH_APPLICATION_PACKET.md) · [`docs/release/MICROSOFT_STORE_SUBMISSION.md`](docs/release/MICROSOFT_STORE_SUBMISSION.md)
