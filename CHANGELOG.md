# Changelog

All notable changes to MedScale are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

MedScale Beta is not a clinical product. It is not authorized for real patient data. `RELEASE_READY=false`, `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`.

Each entry links the pull request that made the change.

## [Unreleased]

- Post-release `medscale.si` download activation (`v0.1.0-beta.1`), Windows Store MSIX ephemeral package-identity CI, SignPath Foundation packet preparation, and `v0.1.0` release candidate preparation.
- Simplified Chinese repository README (`README_ZH.md`) with an English / 简体中文 language switcher on `README.md`.

## [0.1.0] - 2026-12-17

Published as an **immutable GitHub Release** ([`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0), Release ID `471725312`, tag commit `b40bb743b6aa1016a1df1bdc4b2556ddfe389285`, RC run [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467), SLSA v1 attestation [`81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707), ClamAV `1.5.5` `0/34` infected) with unedited founder approval at [Issue `#566` comment `7810126928`](https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-7810126928), while preserving immutable fallback [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (`464747000`). Windows/Linux/CLI binaries (including standalone macOS CLI archives) remain **unsigned** and macOS DMGs remain **ad-hoc signed / not notarized**. `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`, and `RELEASE_READY=false`. See [MEDSCALE_V0.1.0_COMPLETION_MATRIX.md](docs/release/MEDSCALE_V0.1.0_COMPLETION_MATRIX.md) and [RELEASE_CANDIDATE_0.1.0.md](docs/release/RELEASE_CANDIDATE_0.1.0.md).

### Added & Hardened

- **Ecosystem, Clinical Safety, Interop & Research Reproducibility ([#560](https://github.com/AbdulazizShehri/MedScale/pull/560)):** Hardened runtime compatibility explanations (`RuntimeExpectation::explanation()`), UCUM unit/domain clinical NLP coverage, provenance envelope contracts, Windows read-only cleanups in `paper/artifact/scripts/storage_probe.py`, and cross-platform `paper-evaluation.yml` conformance checks across Ubuntu, macOS, and Windows.
- **Desktop Bilingual EN/AR RTL, Pack Storage & Reliability ([#561](https://github.com/AbdulazizShehri/MedScale/pull/561)):** Full English/Arabic (`dir="rtl"`, bundled Noto Sans Arabic OFL font) workspace navigation, live Edge WebView2 `ICoreWebView2_13::Profile().IsInPrivateModeEnabled` runtime tracker and persistence ([#460](https://github.com/AbdulazizShehri/MedScale/issues/460)), local pack storage/sweep/removal controls, Core 6-tier catalog qualification summary, and Windows synthetic seed completion hardening ([#386](https://github.com/AbdulazizShehri/MedScale/issues/386)).
- **Unified SDKs, Cross-Platform Kits & Clinical Skills ([#562](https://github.com/AbdulazizShehri/MedScale/pull/562)):** Aligned Python (`clinical-evidence-python`), TypeScript (`medscale-sdk-ts`), Go (`medscale-sdk-go`), Web/Electron (`medscale-kit-web`, `kit-electron`), Android/Swift/Flutter/React Native kits, Enterprise Helm/dbt/Operator manifests, and governed `medscale-skills` around deterministic `medscale/<slug>` identity and `v0.1.0` metadata.
- **MSIX Monotonic Quad Versioning & Runner Process Safety ([#563](https://github.com/AbdulazizShehri/MedScale/pull/563)):** Added dynamic `msix-layout-receipt.json` / numeric `qualification-receipt-*.json` resolution, local portable zip qualification, strict stage path/reparse containment, `CreationDate` PID-reuse filtering, and `$PID`-ancestor termination guards.
- **Bilingual Web Parity on `medscale.si` ([#564](https://github.com/AbdulazizShehri/MedScale/pull/564)):** Added all 18 `/ar/` route counterparts (`46` EN+AR routes in `sitemap.ts`), full Arabic navigation/footer/demo localization, `compatibility.rs` runtime-eligibility alignment (`2,266` catalog models), and `v0.1.0` release-gate tag pattern support while keeping `v0.1.0-beta.1` live.

## [0.1.0-beta.1] - 2026-12-01

Published as an **immutable GitHub pre-release** ([`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1), Release ID `464747000`, tag commit `3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`, CI run [`46553394643`](https://github.com/AbdulazizShehri/MedScale/actions/runs/46553394643), SLSA v1 attestation [`74436760`](https://github.com/AbdulazizShehri/MedScale/attestations/74436760)) with founder approval at [Issue `#554` comment `7322745260`](https://github.com/AbdulazizShehri/MedScale/issues/554#issuecomment-7322745260). Windows/Linux/CLI binaries remain **unsigned** and macOS DMGs remain **ad-hoc signed / not notarized**. See [RELEASE_CANDIDATE_0.1.0-beta.1.md](docs/release/RELEASE_CANDIDATE_0.1.0-beta.1.md), [MEDSCALE_FINAL_ENGINEERING_STATUS.md](docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md), and [KNOWN_ISSUES.md](docs/beta/KNOWN_ISSUES.md).

In addition to PRs `#380`–`#463` below, `v0.1.0-beta.1` (`3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`) incorporates PRs `#464`–`#555`, including:
- 64 MiB Argon2id KDF + transparent header rewrap, secret memory zeroization, crash-dump hardening, keyed HMAC-SHA256 sealed blobs (`k1_` prefix), Browse URL PII guards, sealed WebView helper records with CI `0`-residue assertions, and idle vault auto-lock (`#526`–`#531`).
- Premium Desktop UI overhaul with accessible data visualizations and Dark/Light AA contrast (`#535`–`#536`).
- Expanded MedScale clinical intelligence, privacy, multimodal, interop, runtime, skill, MCP, HTTP API, and SDK capabilities (`2,266`-model catalog across `35` languages, `53` PII validators, `25` policy presets, Hijri/Solar Hijri/Bikram Sambat shifting, RTL isolation, `k`/`l`/`t` risk, LOINC/ConText/Sig/SDOH/TNM/PGx/UCUM, pure-Rust multimodal & DICOM PS3.15, FHIR/HL7v2/C-CDA/OMOP/DHIS2/openEHR interop, Candle/tract-onnx/GLiNER/Whisper/T5 runtimes, `74` bundled governed skills, `16`-tool MCP server, Bearer HTTP `medscale serve` with OCC receipts, and unified Python/TypeScript/Go/mobile SDKs; upstream third-party notices in `NOTICE-THIRD-PARTY.md`) (`#537`–`#550`).
- Complete MedScale product identity consolidation (`audit_medscale_identity.py --strict`), Next.js `16.4.6` security upgrade & fail-closed release activator (`#551`–`#555`).

### Added

- Copy-only defect reporting inside the desktop app ([#403](https://github.com/AbdulazizShehri/MedScale/pull/403)).
- Native FHIR file chooser and a button to copy a transcript ([#399](https://github.com/AbdulazizShehri/MedScale/pull/399)).
- Reopen a recording's latest transcript ([#423](https://github.com/AbdulazizShehri/MedScale/pull/423)).
- Unlock an encrypted vault with a recovery code. A wrong passphrase or code now says so ([#424](https://github.com/AbdulazizShehri/MedScale/pull/424)).
- Recover a crashed encrypted session, then see and manage what crash recovery kept ([#427](https://github.com/AbdulazizShehri/MedScale/pull/427), [#430](https://github.com/AbdulazizShehri/MedScale/pull/430), [#433](https://github.com/AbdulazizShehri/MedScale/pull/433)).
- Recovery for a sample workspace whose first setup was interrupted, with a notice in the app. It recovers only after proving the workspace holds fixture data only ([#408](https://github.com/AbdulazizShehri/MedScale/pull/408), [#410](https://github.com/AbdulazizShehri/MedScale/pull/410), [#414](https://github.com/AbdulazizShehri/MedScale/pull/414), [#415](https://github.com/AbdulazizShehri/MedScale/pull/415), [#417](https://github.com/AbdulazizShehri/MedScale/pull/417), [#418](https://github.com/AbdulazizShehri/MedScale/pull/418)).
- Only one MedScale process can use a data folder at a time ([#406](https://github.com/AbdulazizShehri/MedScale/pull/406)).
- Website: direct installer downloads, shown only once a release passes the release gate ([#437](https://github.com/AbdulazizShehri/MedScale/pull/437)).
- Website and repository: a link to voluntary GitHub Sponsors support ([#428](https://github.com/AbdulazizShehri/MedScale/pull/428), [#431](https://github.com/AbdulazizShehri/MedScale/pull/431)).

### Changed

- Desktop redesign and a new first launch that picks the first screen from the workspace's real state ([#452](https://github.com/AbdulazizShehri/MedScale/pull/452)). This brought these reviewed changes to `main`: shell, Home, Patients and Evidence ([#446](https://github.com/AbdulazizShehri/MedScale/pull/446)); Audio, Documents and Insights ([#447](https://github.com/AbdulazizShehri/MedScale/pull/447)); Models, MedAgent, Knowledge, Privacy and Audit Trail ([#448](https://github.com/AbdulazizShehri/MedScale/pull/448)); control sizes, task navigation, recovery panels and Settings ([#449](https://github.com/AbdulazizShehri/MedScale/pull/449)); first launch ([#443](https://github.com/AbdulazizShehri/MedScale/pull/443)); and the website's workflow story ([#445](https://github.com/AbdulazizShehri/MedScale/pull/445)).
- Website: real screenshots of the redesigned app ([#453](https://github.com/AbdulazizShehri/MedScale/pull/453)), and a final visual and keyboard pass ([#455](https://github.com/AbdulazizShehri/MedScale/pull/455)).

### Fixed

- Creating a vault that stopped before its first seal is no longer a dead end ([#463](https://github.com/AbdulazizShehri/MedScale/pull/463)).
- Focusable rows now have names that screen readers read out ([#461](https://github.com/AbdulazizShehri/MedScale/pull/461)).
- WebView2 background networking stays off ([#461](https://github.com/AbdulazizShehri/MedScale/pull/461)).
- Cleanup after an interrupted model download ([#451](https://github.com/AbdulazizShehri/MedScale/pull/451)).
- Settings said the theme was saved, but it reset ([#444](https://github.com/AbdulazizShehri/MedScale/pull/444)).
- macOS: the app in the DMG now has a complete ad-hoc signature. This is not Developer ID signing or notarization ([#441](https://github.com/AbdulazizShehri/MedScale/pull/441)).
- Real Doctor values, a native recovery-code journey, and other audit defects ([#425](https://github.com/AbdulazizShehri/MedScale/pull/425)).
- The sealed vault copy is never destroyed, and a failed lock leaves the vault open ([#420](https://github.com/AbdulazizShehri/MedScale/pull/420)).
- A failed lock stays visible; keyboard, heading and wording fixes ([#419](https://github.com/AbdulazizShehri/MedScale/pull/419)).
- A busy vault is reported as busy during recovery ([#416](https://github.com/AbdulazizShehri/MedScale/pull/416)).
- Stable sample-setup failure reasons. A read failure is no longer reported as corruption ([#404](https://github.com/AbdulazizShehri/MedScale/pull/404)).
- Sample-setup manifest and sidecar files are written atomically ([#402](https://github.com/AbdulazizShehri/MedScale/pull/402)).
- UI defects found in a native WebView2 render audit ([#400](https://github.com/AbdulazizShehri/MedScale/pull/400)).
- All FHIR imports are recorded, and keyboard focus is kept on the native sample screen ([#398](https://github.com/AbdulazizShehri/MedScale/pull/398)).
- Safer sample-setup checks, and a duplicate-import regression fix ([#394](https://github.com/AbdulazizShehri/MedScale/pull/394)).

### Security

- Packaged builds run only Packs that match pinned digests ([#454](https://github.com/AbdulazizShehri/MedScale/pull/454)).
- Encrypted vaults are bounded, and Packs are limited to verified downloads ([#438](https://github.com/AbdulazizShehri/MedScale/pull/438)).
- Whisper digests are pinned in source, network paths are refused, and set-aside is narrowed ([#422](https://github.com/AbdulazizShehri/MedScale/pull/422)).
- Subject IDs are cleared from the desktop launch URL ([#381](https://github.com/AbdulazizShehri/MedScale/pull/381)).
- Dependency updates for a yanked crate and RUSTSEC-2026-0433 ([#413](https://github.com/AbdulazizShehri/MedScale/pull/413), [#411](https://github.com/AbdulazizShehri/MedScale/pull/411)).

### Testing and release work (no direct user change)

- The exact installers are qualified with the real user journey ([#442](https://github.com/AbdulazizShehri/MedScale/pull/442)), plus Windows clean install, upgrade and uninstall journeys ([#450](https://github.com/AbdulazizShehri/MedScale/pull/450)).
- A macOS Developer ID signing and notarization workflow was added. It has never run ([#462](https://github.com/AbdulazizShehri/MedScale/pull/462)).
- Stricter WebView privacy audits that fail closed ([#380](https://github.com/AbdulazizShehri/MedScale/pull/380), [#382](https://github.com/AbdulazizShehri/MedScale/pull/382), [#383](https://github.com/AbdulazizShehri/MedScale/pull/383), [#385](https://github.com/AbdulazizShehri/MedScale/pull/385), [#387](https://github.com/AbdulazizShehri/MedScale/pull/387), [#388](https://github.com/AbdulazizShehri/MedScale/pull/388), [#421](https://github.com/AbdulazizShehri/MedScale/pull/421)).
- Remaining recovery test gaps closed ([#426](https://github.com/AbdulazizShehri/MedScale/pull/426)).
- Beta readiness report, QA matrix and security scope ([#435](https://github.com/AbdulazizShehri/MedScale/pull/435)).

[Unreleased]: https://github.com/AbdulazizShehri/MedScale/compare/v0.1.0-beta.1...main
[0.1.0-beta.1]: https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1
