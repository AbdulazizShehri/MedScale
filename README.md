# MedScale

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/medscale-horizontal-white.svg">
  <img src="assets/brand/medscale-horizontal-black.svg" alt="MedScale" width="304">
</picture>

**Free, Apache-2.0, local-first healthcare AI platform and developer toolkit — run medical NLP, de-identification, clinical document workflows, speech transcription, and 2,266 open models directly on your own hardware.**

[![CI](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml)
[![Desktop E2E](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml)
[![Release v0.1.0](https://img.shields.io/badge/release-v0.1.0-blue.svg)](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

> [!IMPORTANT]
> **MedScale [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) is now published!** Download installers and standalone CLI archives for Windows, macOS (Apple Silicon & Intel), and Linux at **[`https://medscale.si/download/`](https://medscale.si/download/)** (with immutable [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) preserved as fallback).
>
> **Intended Use & Safety Notice:** MedScale is an open-source research platform and developer toolkit, **not** a certified or cleared medical device (`SFDA`/`FDA`/`CE` certification is out of scope for this toolkit release). Built for synthetic workspaces, developer integrations, and opted-in licensed non-patient audio (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`).

---

## Quick Start (30 Seconds)

### 1. Desktop App & Standalone CLI (`v0.1.0`)

Download the package for your OS from [`https://medscale.si/download/`](https://medscale.si/download/) or [GitHub Releases](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0), verify `SHA256SUMS` or GitHub SLSA provenance, and launch with zero accounts or cloud configuration:

```sh
# Verify checksum & GitHub SLSA provenance (Linux / macOS)
sha256sum -c SHA256SUMS
gh attestation verify <downloaded-file> --repo AbdulazizShehri/MedScale

# Inspect any of the 2,266 catalog models offline with the native Rust CLI
medscale status --json
medscale packs card --model medscale/ner-anatomy-pubmed-v2-109m --json
```

<details>
<summary>First-launch platform notes (Windows, macOS, Linux — no paid signing certificates)</summary>

- **Windows (`MedScale_0.1.0_x64-setup.exe`, portable ZIP, CLI):** Unsigned engineering release (`SIGNING=unsigned`). Check the SHA-256 hash on the download page, then select **More info → Run anyway** in SmartScreen (note Windows 11 Smart App Control blocks unsigned executables until SignPath OSS / Microsoft Store `#507` onboarding completes).
- **macOS (`MedScale_0.1.0_aarch64.dmg`, `MedScale_0.1.0_x64.dmg`):** Ad-hoc signed and not notarized (`SIGNING=ad-hoc`; standalone macOS CLI archives are `unsigned`). Drag `MedScale.app` to Applications, choose **Done**, and allow once in **System Settings → Privacy & Security → Open Anyway**. See [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md).
- **Linux (`.deb`, `.AppImage`, CLI x64 & ARM64):** Unsigned (`SIGNING=unsigned`). Install via `sudo apt install ./MedScale_0.1.0_amd64.deb` or `chmod +x MedScale_0.1.0_amd64.AppImage`.

</details>

### 2. Local REST API, Python & TypeScript Toolkits

Start the local loopback REST service (`127.0.0.1` only) or run zero-dependency developer SDKs:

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

**Requirements:** Rust toolchain matching [`rust-toolchain.toml`](rust-toolchain.toml) (plus Strawberry Perl & NASM on Windows for vendored OpenSSL/SQLCipher).

```sh
git clone https://github.com/AbdulazizShehri/MedScale.git
cd MedScale
cargo run -p medscale-cli --locked -- --version
cargo run -p medscale-cli --locked -- doctor
```

For Desktop development instructions, see [`apps/desktop-tauri/README.md`](apps/desktop-tauri/README.md).

---

## What You Can Build & Run Locally

- **Private by default:** Zero mandatory cloud APIs or hidden telemetry; outbound connections are default-denied (`network_default_deny: true`).
- **2,266-model medical catalog:** Unified `medscale/<slug>` catalog identities and human-readable names paired with immutable upstream `source_repo_id`, revision, license, and execution status (`Candle`, `tract-onnx`, GLiNER, T5, and pinned Whisper English/Arabic ASR).
- **De-identification & privacy controls:** `53` identifier validators, `25` configurable policy presets (including Saudi PDPL & HIPAA Safe Harbor), RTL bidirectional isolation, Arabic-Indic numerals, Hijri/Bikram calendar shifting, and `k`/`l`/`t` risk scoring.
- **Multimodal, ECG & DICOM PS3.15:** Clean-room DICOM PS3.15 metadata & pixel scrubbing, pure-Rust PDF/OOXML/CSV/HTML/RTF/EML extraction, in-memory `StreamingTesseractEngine` OCR (`eng` + `ara`, zero temp files when host `tesseract` is present), and local Whisper speech transcription.
- **Interoperability & agents:** FHIR R4 & R5 `$de-identify`, HL7v2, C-CDA XML, X12 837, OMOP CDM v5.4 projection, DHIS2, openEHR, UCUM compositional units, `74` `SKILL.md` Clinical Skills, `16`-tool MCP stdio server, and SQLCipher AES-256 + 64 MiB Argon2id encrypted vaults.

---

## Architecture

| Directory | Purpose |
|---|---|
| [`crates/`](crates/) | Trusted Rust Core, SQLCipher storage, contracts, clinical NLP/privacy/eval, FHIR/interop, local model runtimes, DICOM/multimodal packs, and CLI |
| [`apps/desktop-tauri/`](apps/desktop-tauri/) | Tauri 2 + React/TypeScript Windows, macOS, and Linux Desktop application |
| [`integrations/`](integrations/) | Python (`clinical-evidence-python`), `@medscale/sdk` (TypeScript), Go SDK, Web ONNX Kit, mobile kits, and enterprise templates |
| [`web/`](web/) | Static Next.js website source for [`https://medscale.si`](https://medscale.si) |
| [`docs/`](docs/) | Product guides, legal drafts, release distribution packets, and qualification records |
| [`fixtures/`](fixtures/) · [`specs/`](specs/) | Synthetic test fixtures and technical design specifications |
| [`third_party/`](third_party/) · [`vendor/`](vendor/) | Pinned third-party dependencies and verbatim license notices |

---

## Join the Community

Contributions, bug reports, Clinical Skills (`SKILL.md`), multilingual evaluations, and interoperability adapters are warmly welcomed from developers, researchers, linguists, and clinicians:

- [Browse & Start Contributing](CONTRIBUTING.md) · [Community Governance](GOVERNANCE.md) · [Discussions & Support](SUPPORT.md)
- [Explore Model Catalog (`medscale.si/models`)](https://medscale.si/models/) · [Report Security Issues Privately](SECURITY.md) *(never share real patient data in issues or logs)*

## License & Attribution

First-party MedScale code is licensed under **[Apache-2.0](LICENSE)**. Upstream models, fonts (`Inter` / `JetBrains Mono` OFL-1.1), and third-party crates retain their original licenses and provenance notices (see [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)).
