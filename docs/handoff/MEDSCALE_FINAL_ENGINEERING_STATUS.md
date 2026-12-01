# MedScale Final Engineering Status & Handoff

**Date:** 2026-12-01  
**Repository:** `https://github.com/AbdulazizShehri/MedScale`  
**Website:** `https://medscale.si`  
**License:** Apache-2.0 for MedScale first-party code (third-party licenses, notices, and MPL source archives preserved verbatim)  
**Prepared by:** Autonomous engineering continuation (resumed from verified checkpoint at `main@5e94563f`, 2026-11-15; completed Desktop UX elevation, OpenMed `v4.0.0` + OpenMed Agent `v1.0.3` Waves 1–4 and deep absorption Waves A–G through `main@3d120c01`, 2026-11-30; completed performance/receipts/serve hardening, cross-platform SDK unification, complete MedScale product identity consolidation, website refresh, non-publishing Windows MSIX/SignPath packaging prep, and refreshed unsigned `0.1.0-beta.1` RC qualification on `main@3341ddb9`, 2026-12-01)

---

## 1. Explicit Governance & Release State Flags

| Flag | Current Value | Authority / Meaning |
| --- | --- | --- |
| `ENGINEERING_COMPLETE` | `true` *(within authorized engineering scope)* | Priority 1–4 hardening, Desktop UX overhaul, full OpenMed `v4.0.0` + OpenMed Agent `v1.0.3` ecosystem absorption (Waves 1–4 & A–G), ONNX/receipts/serve hardening (`#549`), cross-platform SDK unification (`#550`), strict MedScale product identity consolidation + `web/` refresh + non-publishing Windows MSIX/SignPath prep (`#551`), and refreshed `0.1.0-beta.1` RC qualification on `main@3341ddb9` are complete. |
| `RELEASE_CANDIDATE_QUALIFIED` | `true` *(unsigned `0.1.0-beta.1` from `main@3341ddb9`)* | Non-public candidate (`medscale-release-candidate-0.1.0-beta.1`, run [46553394643](https://github.com/AbdulazizShehri/MedScale/actions/runs/46553394643), Artifact ID `15451789240`, `499,173,515` bytes) passed `15/15` workflow jobs, `34/34` `SHA256SUMS` (CI + local), `6` CycloneDX 1.5 SBOMs (`844` components each), `5` Spec 101 `package-manifest.json` files, ClamAV `1.5.4` (`34` scanned / `2.00 GiB`, `0` infected), and SLSA v1 GitHub build provenance attestation (`gh attestation verify` PASS). Note: any subsequent documentation-only commit on `main` leaves `3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d` as the qualified build source commit for `v0.1.0-beta.1`. |
| `FOUNDER_RELEASE_APPROVAL` | `PENDING` | Founder-only action: no AI agent may create an immutable GitHub Release, post `APPROVE` / `SIGNING` comments, or activate public download links. |
| `PUBLIC_BETA_PUBLISHED` | `false` | No `v0.1.0-beta.1` GitHub Release has been published (only the historical `2026-10-23` pre-release `engineering-preview-19d419dd7b15` exists, alongside the untouched Draft release); `web/src/lib/release-manifest.json` remains `{"schema": 1, "release": null}` and `QUALIFIED_RELEASE_TAGS` remains `[]`, verified by `web` tests (`26/26` PASS). |
| `RELEASE_READY` | `false` | Public gate flag stays `false` until the founder publishes and activates the release. |
| `REAL_PHI_AUTHORIZATION` | `NOT_AUTHORIZED` | Real patient data remains strictly unauthorized pending independent human security review, legal/regulatory review (B6), and written founder authorization. |
| `CLINICAL_USE_AUTHORIZATION` | `NOT_AUTHORIZED` | MedScale is not clinically validated or cleared as a medical device. |
| `TAURI_WEBVIEW_PRIVACY_QUALIFICATION` | `OPEN` | Re-verified `0` disk residue (`149` scanned, `0` hits, `0` unreadable) in run `46553394643` Windows installed journey (`windows.json`, `#531` hard CI assertions active), and remains `OPEN` pending independent human security review. |

---

## 2. Integrated Engineering Work (Merged into `main`)

Every PR below was merged into `main` by squash merge after required CI passed. All `8` workflows on the qualified build source commit `main@3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d` completed with `success` (`ci` `46553368849`, `desktop-e2e` `46553368811`, `tauri-preview` `46553369056`, `cli-release` `46553368831`, `clinical-evidence-python` `46553368872`, `MedScale Website (Next.js)` `46553368793`, `MedScale Beta first-run browser smoke` `46553368873`, and `release-candidate` `46553394643`).

### Security Hardening & Beta Foundation (`#526`–`#533`)

| PR | Merged `main` Commit | Exact-Head CI | Summary |
| --- | --- | --- | --- |
| [#526](https://github.com/AbdulazizShehri/MedScale/pull/526) | `95c2f370` | **24/24 PASS** | 64 MiB Argon2id default (`t=3, p=1`), KDF parameter bounds, transparent 19 MiB -> 64 MiB header rewrap; secret zeroization; crash-dump hardening; `url 2.5.9` / `cookie 0.18.3`. |
| [#528](https://github.com/AbdulazizShehri/MedScale/pull/528) | `b4076aed` | **24/24 PASS** | Closes `#459`: in-app model removal recovery (`audio_model_remove`); 15-minute idle vault auto-lock; `#457` `beforeunload` warning & recovery-code Settings guidance; OS clipboard disclosure. |
| [#530](https://github.com/AbdulazizShehri/MedScale/pull/530) | `2ab3ceeb` | **9/9 PASS** | `scripts/e2e/resolve-edge-webdriver.ps1` matching `msedgedriver` against installed WebView2 major version. |
| [#529](https://github.com/AbdulazizShehri/MedScale/pull/529) | `17cb099d` | **24/24 PASS** | Safe model acquisition staging guards; defensive read-only external SQLite; reserved vault path guards; `catch_unwind` isolation in `medscale-pack`. |
| [#527](https://github.com/AbdulazizShehri/MedScale/pull/527) | `10818e03` | **23/23 PASS** | Keyed HMAC-SHA256 sealed-blob filenames (`k1_<hmac>.sealed`); Browse URL path PII scanning; path-free storage errors + `sanitize_error_message`. |
| [#531](https://github.com/AbdulazizShehri/MedScale/pull/531) | `81cf3b22` | **23/23 PASS** | Sealed `vault_helper_records` table in `meta.sealed`; hard WebView2 disk-residue assertions in `scripts/e2e/installed-journey.mjs`. |
| [#532](https://github.com/AbdulazizShehri/MedScale/pull/532) · [#533](https://github.com/AbdulazizShehri/MedScale/pull/533) | `80c67d2d` · `17e780de` | **6/6 PASS** | Updated qualification/handoff docs and recorded earlier Option B RC (`45916049004`, `15164819520`). |

### Desktop UX, OpenMed `v4.0.0` + Agent `v1.0.3` Absorption, Unification & RC Qualification (`#535`–`#551`)

| PR | Merged `main` Commit | Exact-Head CI | Summary |
| --- | --- | --- | --- |
| [#535](https://github.com/AbdulazizShehri/MedScale/pull/535) · [#536](https://github.com/AbdulazizShehri/MedScale/pull/536) | `e6590b47` · `d36ada66` | **PASS** | Premium Desktop design system, `SegmentedBar` / `Spark` / `Matrix` / `LifecycleStepper` data visualizations, accessibility & Dark/Light AA contrast refinements, and Documents FHIR import default-subject fix. |
| [#537](https://github.com/AbdulazizShehri/MedScale/pull/537) · [#538](https://github.com/AbdulazizShehri/MedScale/pull/538) | `ef3e4fce` · `d1cd3bd0` | **PASS** | OpenMed Waves 1–2: provenance-preserved `2,266`-model catalog, `35` languages (`ZeroShot` / `GLiNER` / `Whisper` / `MedVL` metadata), `@medscale/sdk`, `53` PII identifiers, `25` policy presets, Hijri/Solar Hijri/Bikram Sambat calendar shifting, RTL `FSI`/`PDI` isolation, `k`/`l`/`t` risk, LOINC/ConText/Sig/SDOH/TNM/PGx/UCUM. |
| [#539](https://github.com/AbdulazizShehri/MedScale/pull/539) · [#540](https://github.com/AbdulazizShehri/MedScale/pull/540) | `9df24f32` · `55dd2d49` | **PASS** | OpenMed Waves 3–4: Pure-Rust multimodal (`PDF`/`OOXML`/`EPUB`/`EDF+`/`aECG`/`WFDB`/audio) + DICOM PS3.15 scrubber, FHIR R4/R5/HL7v2/C-CDA/X12/OMOP/DHIS2/openEHR interop, `ActionGraph`, MCP stdio + SSRF guards, eval harness, notices, and Wave 4 parity report. |
| [#541](https://github.com/AbdulazizShehri/MedScale/pull/541) · [#542](https://github.com/AbdulazizShehri/MedScale/pull/542) | `3b6029c8` · `c7accddf` | **PASS** | Waves A–B: Parser/privacy/auth security hardening, CLI contract parity, CI speedups, full Apache-2.0 source absorption of `integrations/clinical-evidence-python`, Go SDK, Web/Electron/Tauri/React Native kits, `medscale-skills` (`74` skills / `5` packs), and supervised stdio clinical worker bridge. |
| [#543](https://github.com/AbdulazizShehri/MedScale/pull/543) · [#544](https://github.com/AbdulazizShehri/MedScale/pull/544) | `9db2d1a1` · `63e226ad` | **PASS** | Waves C–D: Unified pure-Rust local runtimes (`Candle` SafeTensors/GGUF/Whisper/T5, `tract-onnx`, GLiNER, zero `pyo3`/`hf-hub`), DSSE/OMAE envelopes, `BigMed-278M` CPU model executions, AES-GCM AEAD encrypted surrogate vault & differential-privacy ledger (`v22`), clinical timelines (`TIMEX3`), CIRCE cohorts, extractive claim verification, DICOM Safe Private + pixel blackout, Bulk FHIR / SMART audits. |
| [#545](https://github.com/AbdulazizShehri/MedScale/pull/545) · [#546](https://github.com/AbdulazizShehri/MedScale/pull/546) | `fe419f18` · `689fac73` | **PASS** | Waves E–F: `15`-tool consent-enforced MCP (`ConsentReceipt` HMAC), Bearer-authenticated local HTTP `medscale serve`, stratified bootstrap/subgroup fairness/cross-lingual calibration eval, unified ecosystem/capability superiority matrix ([`CAPABILITY_SUPERIORITY_MATRIX.md`](../identity/CAPABILITY_SUPERIORITY_MATRIX.md)), architecture ([`PRODUCT_IDENTITY_ARCHITECTURE.md`](../identity/PRODUCT_IDENTITY_ARCHITECTURE.md)), and comparative benchmarks ([`BENCHMARKS.md`](../identity/BENCHMARKS.md)). |
| [#547](https://github.com/AbdulazizShehri/MedScale/pull/547) · [#548](https://github.com/AbdulazizShehri/MedScale/pull/548) | `3d120c01` · `eb788278` | **27/28 (+1 skipped)** / **6/6 PASS** | Wave G: Compile-time embedded `74`-skill fallback (`SkillsSource::Bundled`), `16`th MCP tool (`medscale.skills.discover`), HTTP `/v1/skills` & `/v1/skills/execute` with Keep-Alive + strict `expected_state_digest`/`approval_receipt.v2` OCC, parallel `medscale batch`, hardened opt-in `-I -B` stdio clinical worker bridge, `ClinicalSkillsStudio` + Supervised clinical evidence worker Desktop UI, and earlier RC `46340120610`. |
| [#549](https://github.com/AbdulazizShehri/MedScale/pull/549) | `fee6cb9b` | **27/28 (`Publish to medscale.si` SKIPPED)** | ONNX runtime acceleration & token-window aggregation, verifiable execution receipts (`scripts/verify_execution_receipts.py`), comparative benchmark runner (`scripts/run_comparative_benchmarks.py`), HTTP serve hardening, and multimodal/DICOM/clinical scrubbing fixes. |
| [#550](https://github.com/AbdulazizShehri/MedScale/pull/550) | `8b0c1953` | **14/14 PASS** | Cross-platform SDK unification under MedScale (`integrations/clinical-evidence-python`, TypeScript, Go, Flutter FFI/bridge, Swift, Kotlin, .NET, Java/Gradle) with native CI qualification jobs. |
| [#551](https://github.com/AbdulazizShehri/MedScale/pull/551) | `3341ddb9` | **31/32 (`Publish to medscale.si` SKIPPED)** | Complete repository-wide MedScale identity consolidation (`scripts/audit_medscale_identity.py --strict`, `unnecessary_inherited_branding: 0`, preserved wire compatibility & Apache-2.0 provenance/HF catalog IDs), refreshed `web/` product/docs copy (keeping `"release": null` & `QUALIFIED_RELEASE_TAGS = []`), and non-publishing Windows MSIX (`packaging/windows-msix/`, `scripts/prepare_msix_layout.py`) & SignPath policy/docs (`packaging/signpath/`). |

---

## 3. Refreshed `0.1.0-beta.1` Release Candidate (`main@3341ddb9`)

**Non-public workflow run:** [`46553394643`](https://github.com/AbdulazizShehri/MedScale/actions/runs/46553394643) (`release-candidate.yml`, dispatched on `main` at `3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`; **15/15 jobs completed / success** on attempt `2`)
- **Staged artifact:** `medscale-release-candidate-0.1.0-beta.1` (Artifact ID `15451789240`, `499,173,515` bytes, created `2026-12-01T04:36:36Z`, 90-day retention)
- **Checksum verification:** `sha256sum -c SHA256SUMS` **34/34 OK** in CI and independently re-hashed locally across all 34 files in `files/` (**34/34 verified byte-for-byte against `SHA256SUMS` and `artifact-inventory.json`, 0 mismatches**)
- **Package manifests & SBOMs:** All `6` CycloneDX `1.5` SBOMs parsed cleanly (**844 components** each), and all `5` Spec 101 per-installer `package-manifest.json` files verified with exact `source_sha=3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d` and matching installer SHA-256s; all `.zip` archives (`-notices.zip`, `-portable.zip`, Windows CLI `.zip`) passed `zipfile.ZipFile.testzip()`
- **Malware scan (`clamav.txt`):** ClamAV `1.5.4` (`3,628,221` known viruses), `Scanned files: 34` (`2.00 GiB` data scanned / `474.81 MiB` read), **`Infected files: 0`**
- **Build provenance:** `actions/attest-build-provenance` signed SLSA v1 provenance attestations for the candidate subjects; independently verified locally with `gh attestation verify ... --repo AbdulazizShehri/MedScale` on `MedScale_0.1.0_x64-setup.exe` and `medscale-0.1.0-x86_64-pc-windows-msvc.zip` (`workflow=https://github.com/AbdulazizShehri/MedScale/.github/workflows/release-candidate.yml@refs/heads/main`, **PASS**)
- **Identity audit against live RC bundle & CLI:** `python scripts/audit_medscale_identity.py --strict --cli-bin ... --rc-dir ...` (`unnecessary_inherited_branding: 0`, `allowed_provenance_and_legal: 4428`, `allowed_immutable_history: 2377`, `allowed_external_identifiers: 2917`, **PASS**)

### Platform Qualification Evidence (Run `46553394643`)

| Platform / Surface | Engineering Status | Signing State | Exact Qualification Evidence (`run 46553394643`) |
| --- | --- | --- | --- |
| **Windows x64 installer** (`MedScale_0.1.0_x64-setup.exe`, `15,491,263` B, `9df17290...`) | **Qualified (unsigned Beta)** | `unsigned` (`NOT_GRANTED`) | **25/25** installed-journey steps PASS (`windows.json`): Mark of the Web install, no-account launch, sample FHIR refusal (`#524`), `5/5` launches `inprivate: true`, `pref_on_disk` `0` hits (`131`/`149` scanned), `0` unnamed focusable controls, `0` clipped layouts, `0` idle remote connections, failed-download & kill-during-download recovery (`0` leftover partial weights), consented Whisper download (`151,060,136` B) & real speech transcription (`0.818` recall across 11 words), encrypted vault & FHIR import, Research Canvas note, positive-control WebView scan PASS, `webview_residue` `0` hits (`149` scanned, `0` unreadable) enforced by `#531` hard assertion, uninstall keeping data (`user_data_kept_after_uninstall: true`), reinstall opening same vault, final uninstall. Locally installed via `/S`, interactively captured across `16` Dark/Light `1440×900` screens (`0` errors, `0` clipped elements, `0` unnamed controls, `74` bundled skills offline + supervised `-I -B` clinical worker), and cleanly uninstalled with `HKCU` registry and `%LOCALAPPDATA%\org.medscale.desktop.preview` purged. |
| **Windows x64 portable zip** (`MedScale_0.1.0_x64-portable.zip`, `26,681,272` B, `a38ea84d...`) | **Qualified (unsigned Beta)** | `unsigned` | Extracted and opened on a clean runner (`PORTABLE_LAUNCH: PASS`); zip integrity verified locally. |
| **macOS Apple Silicon DMG** (`MedScale_0.1.0_aarch64.dmg`, `22,976,496` B, `1c798e66...`) | **Qualified (ad-hoc Beta)** | `ad-hoc (not Developer ID, not notarized)` | Real-DMG check (`macos-latest`, `macos.txt`): `DMG_VERIFY=PASS`, `COPY_TO_APPLICATIONS=PASS`, `CODESIGN_VERIFY=PASS` (`0x10002(adhoc,runtime)`), `SPCTL: rejected`, `LAUNCH_FROM_APPLICATIONS=PASS`, `ALIVE_AFTER_LAUNCH=PASS`, `QUIT=PASS`, `REOPEN=PASS`, quarantined Gatekeeper block recorded (`CASE_DOWNLOADED_0081=GATEKEEPER_BLOCKED`), Open Anyway verified (`CASE_SIMULATED_01C1=WINDOW_VERIFIED`), `REMOVE_APP=PASS`, `USER_DATA_AFTER_REMOVAL=kept`, `RESULT=PASS`. |
| **macOS Intel DMG** (`MedScale_0.1.0_x64.dmg`, `25,200,534` B, `65fa760a...`) | **Qualified (ad-hoc Beta)** | `ad-hoc (not Developer ID, not notarized)` | Built on `macos-15-intel`; identical real-DMG check (`macos-15-intel`, `macos.txt`): `DMG_VERIFY`, `COPY_TO_APPLICATIONS`, `CODESIGN_VERIFY`, `LAUNCH_FROM_APPLICATIONS`, `QUIT`, `REOPEN`, Gatekeeper + Open Anyway verification, `REMOVE_APP`, `USER_DATA_AFTER_REMOVAL=kept`, `RESULT=PASS`. |
| **Linux x64 `.deb` & AppImage** (`26,149,578` B / `101,796,344` B) | **Qualified (unsigned Beta)** | `unsigned` | `.deb` `INSTALL`/`LAUNCH`/`UNINSTALL: PASS` (with reinstall keeping data); AppImage `APPIMAGE_LAUNCH: PASS` on `ubuntu-22.04`. |
| **Linux arm64 `.deb` & AppImage** (`26,683,296` B / `100,243,976` B) | **Qualified (unsigned Beta)** | `unsigned` | `.deb` `INSTALL`/`LAUNCH`/`UNINSTALL: PASS` (with reinstall keeping data); AppImage `APPIMAGE_LAUNCH: PASS` on `ubuntu-22.04-arm`. Requires ARMv8.2-A CPU with FP16. |
| **CLI (5 targets)** (`24,410,469`–`27,350,363` B) | **Qualified (unsigned Beta)** | `unsigned` | `BINARY_TESTS_AND_CLEAN_PATH_RUN: PASS` across all 5 targets in `artifact-inventory.json`; extracted Windows RC CLI (`medscale-0.1.0-x86_64-pc-windows-msvc.zip`) smoke-tested locally outside repo with clean `System32`-only `PATH` (`medscale 0.1.0`, `--help`, `model-fleet --help`, `privacy-proof --help`, `capabilities`, `status`, `privacy presets` — all exit `0`). |
| **Website (`medscale.si`, `web/`)** | **Verified & gated (inactive)** | n/a | `release-manifest.json` (`"release": null`), `QUALIFIED_RELEASE_TAGS = []`, `release.test.ts` + `release-manifest-gen.test.ts` **26/26 PASS**, `node scripts/check-proof.mjs` PASS (`2266 models, 35 languages, 5 families, 103 specs, 1462 Rust tests`), `MedScale Website (Next.js)` workflow `46553368793` **PASS**. |

### Founder Publication Package (13 `APPROVE` + 13 `SIGNING` Lines)

Full 34-file table (including all 15 per-installer `package-manifest.json`, `SBOM.cdx.json`, and `NOTICE.md` companions and exact `APPROVE`/`SIGNING` lines) is recorded in [RELEASE_CANDIDATE_0.1.0-beta.1.md](../release/RELEASE_CANDIDATE_0.1.0-beta.1.md). To publish `v0.1.0-beta.1`:

1. Create immutable GitHub Release `v0.1.0-beta.1` at **qualified build source commit `3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`** (not a later documentation-only commit) uploading **all 34 files + `SHA256SUMS`** from artifact `15451789240` (`run 46553394643`).
2. Post one founder GitHub comment containing the exact `13` `APPROVE <sha256>` lines and `13` `SIGNING <key> <state>` lines listed in [RELEASE_CANDIDATE_0.1.0-beta.1.md](../release/RELEASE_CANDIDATE_0.1.0-beta.1.md).
3. Run `web/scripts/manifest-from-candidate.mjs` against `artifact-inventory.json`, update `QUALIFIED_RELEASE_TAGS`, verify `npm run verify-release` passes against the published bytes, and deploy `medscale.si`.

---

## 4. Privacy & Security Readiness Ledger (`REAL_DATA_READINESS.md`)

All engineering blockers (**B1–B5**) and technical hardening items through PR `#551` are implemented, tested on `main@3341ddb9`, and packaged into the `main@3341ddb9` release candidate:

| Item | Status | Evidence |
| --- | --- | --- |
| **B1** Encrypted-only FHIR import & sealed patient list | **Done** (`#492`, `#524`) | Sample workspace refuses all user imports (verified live in run `46553394643` step `sample-import-needs-encrypted-vault`); encrypted vault keeps resources and `roster_from_core` sealed. |
| **B2** Real FHIR decimals, Bundle splitting, streaming, exact citations | **Done for import** (`#516`–`#522`) | Tested against 5 public HL7 US Core & IPS fixtures (`fixtures/public/hl7`); vendor-specific portal exports not yet tested. |
| **B3** Idle auto-lock, passphrase change, recovery-code replacement | **Done** (`#512`, `#528`) | Enforced in both UI and Rust host (`State::enforce_idle_lock`); CLI + Settings replacement; `#457` close-guard. |
| **B4** Rollback generation counter & hash-chained audit | **Done (with documented local-disk limits)** | Sealed generation counter + device-local check; transactional hash-chained `audit_chain` + `medscale vault verify-audit`. |
| **B5** Verified backup & restore | **Done** (`#485`) | Desktop + CLI verified backup/restore keeping replaced vault; tested across storage, Core, IPC, CLI. |
| **B6** Legal notices, terms, intended use | **Drafts ready for counsel** (`#523`) | `docs/legal/drafts/` — not in effect; requires legal counsel and founder approval. |
| 64 MiB Argon2id + transparent rewrap | **Done** (`#526`) | `medscale-keys` + `medscale-storage` tests + full workspace CI + live installed-journey vault creation. |
| Secret zeroization in memory & crash-dump hardening | **Done** (`#526`) | `Zeroizing`/`ZeroizeOnDrop` across KDF/recovery/IPC/React + `disable_crash_dumps()` at Desktop & CLI startup. |
| Keyed sealed-blob filenames, Browse URL PII guard & AEAD surrogate/DP ledger | **Done** (`#527`, `#544`) | `k1_<hmac>.sealed` blobs, Browse URL PII scanning, SQLCipher `v22` AEAD surrogate vault & DP budget ledger. |
| Sealed desktop helper files | **Done** (`#531`) | `vault_helper_records` in `meta.sealed`; verified `webview_residue: 0` in live Windows installed journey (run `46553394643`). |
| Embedded skills bundle, Keep-Alive Auth/OCC & supervised `-I -B` clinical worker | **Done** (`#547`, `#549`, `#551`) | Compile-time symlink-checked `74`-skill fallback (`SkillsSource::Bundled`), non-ASCII Bearer auth + chunked rejection, `expected_state_digest` + single-use `approval_receipt.v2` replay protection, opt-in `env_clear()` `-I -B` clinical worker bridge, and strict identity consolidation (`0` unnecessary branding findings). |
| BitLocker / FileVault policy | **Founder decision** | Policy choice whether to detect or require OS full-disk encryption. |

---

## 5. Verification Summary (`main@3341ddb9`)

- **Post-merge workflows on `main@3341ddb9` (`8/8` `completed/success`):** `ci` (`46553368849`, `6/6` jobs), `desktop-e2e` (`46553368811`), `tauri-preview` (`46553369056`), `cli-release` (`46553368831`), `clinical-evidence-python` (`46553368872`), `MedScale Beta first-run browser smoke` (`46553368873`), `MedScale Website (Next.js)` (`46553368793`), and `release-candidate` (`46553394643`, `15/15` jobs).
- **Windows MSIX / SignPath packaging prep & Python/Identity test suites:** `pytest scripts/tests -q` (**17 passed**) + `test_audit_medscale_identity.py` (**6/6 OK**) + `audit_medscale_identity.py --strict --cli-bin ... --rc-dir ...` (`unnecessary_inherited_branding: 0`) + `integrations/clinical-evidence-python` (`pytest` **459 passed, 182 subtests passed**).
- **Catalog & Proof integrity:** `third_party/medscale-model-catalog-v3` remains intact (`2,266` models / `1,473` executed / `262` over bound / `103` specs); `web/scripts/check-proof.mjs` passes (`2266 models, 35 languages, 5 families, 103 specs, 1462 Rust tests`).

---

## 6. Remaining Founder-Only & External Decisions

Engineering has no remaining implementation or qualification blockers for the `0.1.0-beta.1` public engineering Beta. Only founder-only and external-authority gates remain open:

1. **Public Beta publication decision (the one remaining step for `0.1.0-beta.1`):** Review artifact `15451789240` (run [`46553394643`](https://github.com/AbdulazizShehri/MedScale/actions/runs/46553394643)), create immutable GitHub Release `v0.1.0-beta.1` at **`3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`** with all `34` files + `SHA256SUMS`, post the founder `APPROVE` + `SIGNING` comment, and authorize activating `medscale.si` downloads.
2. **Code signing & distribution route (`packaging/windows-msix/`, `packaging/signpath/`, `#507` / Draft PR `#508`):** Decide timing of Microsoft Store MSIX submission (Partner Center) and SignPath Foundation application (once first public release exists) or paid Windows/Apple Developer ID certificates.
3. **Independent human security review (`OPEN`):** Commission an external security assessment (required to close `TAURI_WEBVIEW_PRIVACY_QUALIFICATION` and `PRIVATE_DATA_READY`).
4. **Legal & regulatory review (`B6`, `OPEN`):** Have qualified counsel review `docs/legal/drafts/` (FTC Health Breach Notification Rule, GDPR Art. 9, Saudi PDPL/SFDA, Washington MHMDA, EU MDR Rule 11 / FDA CDS, and SNOMED/LOINC/ICD terminology licensing).
5. **Disk encryption policy & real-PHI authorization (`OPEN`):** Decide BitLocker/FileVault check policy and whether to ever authorize real patient data or clinical use in writing (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED` and `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED` remain strictly in force).
