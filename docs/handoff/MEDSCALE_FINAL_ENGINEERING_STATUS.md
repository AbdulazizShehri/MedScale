# MedScale Final Engineering Status & Handoff

**Date:** 2026-11-30  
**Repository:** `https://github.com/AbdulazizShehri/MedScale`  
**Website:** `https://medscale.si`  
**License:** Apache-2.0 for MedScale first-party code (third-party licenses and notices preserved verbatim)  
**Prepared by:** Autonomous engineering continuation (resumed from verified checkpoint at `main@5e94563f`, 2026-11-15; completed Desktop UX elevation, OpenMed `v4.0.0` + OpenMed Agent `v1.0.3` Waves 1–4 and deep absorption Waves A–G through `main@3d120c01`, 2026-11-30; refreshed unsigned `0.1.0-beta.1` RC build and qualification on `main@3d120c01`, 2026-11-30)

---

## 1. Explicit Governance & Release State Flags

| Flag | Current Value | Authority / Meaning |
| --- | --- | --- |
| `ENGINEERING_COMPLETE` | `true` *(within authorized engineering scope)* | All Priority 1–4 hardening, Desktop UX overhaul, full OpenMed `v4.0.0` + OpenMed Agent `v1.0.3` ecosystem absorption (Waves 1–4 & A–G), security audit fixes, comparative benchmarks, and refreshed `0.1.0-beta.1` RC qualification are complete on `main@3d120c01`. |
| `RELEASE_CANDIDATE_QUALIFIED` | `true` *(unsigned `0.1.0-beta.1` from `main@3d120c01`)* | Fresh non-public candidate (`medscale-release-candidate-0.1.0-beta.1`, run [46340120610](https://github.com/AbdulazizShehri/MedScale/actions/runs/46340120610), Artifact ID `15350345176`, `494,184,439` bytes, `sha256:fdec139ca8d7b1d5f59511169b04a63528c10b93e856a6e9703bf8065ce1a6af`, expires `2027-02-28T05:17:34Z`) passed 15/15 workflow jobs, 34/34 `SHA256SUMS` (CI + local), 6 CycloneDX 1.5 SBOMs (`844` components each), 5 Spec 101 `package-manifest.json` files, ClamAV 1.5.4 (34 scanned / 1.96 GiB, 0 infected), and SLSA v1 provenance attestation ([73896609](https://github.com/AbdulazizShehri/MedScale/attestations/73896609), 34 subjects). |
| `FOUNDER_RELEASE_APPROVAL` | `PENDING` | Founder-only action: no AI agent may create an immutable GitHub Release, post `APPROVE` / `SIGNING` comments, or activate public download links. |
| `PUBLIC_BETA_PUBLISHED` | `false` | No `v0.1.0-beta.1` GitHub Release has been published (only the historical `2026-10-23` pre-release `engineering-preview-19d419dd7b15` exists); `web/src/lib/release-manifest.json` remains `{"schema": 1, "release": null}` and `QUALIFIED_RELEASE_TAGS` remains `[]`, verified by `release.test.ts` and `release-manifest-gen.test.ts`. |
| `RELEASE_READY` | `false` | Public gate flag stays `false` until founder publishes and activates the release. |
| `REAL_PHI_AUTHORIZATION` | `NOT_AUTHORIZED` | Real patient data remains strictly unauthorized pending independent human security review, legal/regulatory review (B6), and written founder authorization. |
| `CLINICAL_USE_AUTHORIZATION` | `NOT_AUTHORIZED` | MedScale is not clinically validated or cleared as a medical device. |
| `TAURI_WEBVIEW_PRIVACY_QUALIFICATION` | `OPEN` | Re-verified 0 disk residue (`149` scanned, `0` hits, `0` unreadable) in `run 46340120610` Windows installed journey (`windows.json`, `#531` hard CI assertions active), and remains `OPEN` pending independent human security review. |

---

## 2. Integrated Engineering Work (Merged into `main`)

Every PR below was merged into `main` by pinned squash merge after exact-head CI passed. Post-merge CI on `main@3d120c0100d0c8ffc74c3bd681d6a00a8937f75a` completed 100% green (`ci` `46340014656`, `desktop-e2e` `46340014644`, `tauri-preview` `46340014628`, `cli-release` `46340014562`, `clinical-evidence-python` `46340014861`, `website` `46340014576`, `beta-first-run` `46340014739`) alongside release candidate run `46340120610`.

### Security Hardening & Beta Foundation (`#526`–`#533`)

| PR | Merged `main` Commit | Exact-Head CI | Summary |
| --- | --- | --- | --- |
| [#526](https://github.com/AbdulazizShehri/MedScale/pull/526) | `95c2f370` | **24/24 PASS** | 64 MiB Argon2id default (`t=3, p=1`), KDF parameter bounds, transparent 19 MiB → 64 MiB header rewrap; secret zeroization; crash-dump hardening; `url 2.5.9` / `cookie 0.18.3`. |
| [#528](https://github.com/AbdulazizShehri/MedScale/pull/528) | `b4076aed` | **24/24 PASS** | Closes `#459`: in-app model removal recovery (`audio_model_remove`); 15-minute idle vault auto-lock; `#457` `beforeunload` warning & recovery-code Settings guidance; OS clipboard disclosure. |
| [#530](https://github.com/AbdulazizShehri/MedScale/pull/530) | `2ab3ceeb` | **9/9 PASS** | `scripts/e2e/resolve-edge-webdriver.ps1` matching `msedgedriver` against installed WebView2 major version. |
| [#529](https://github.com/AbdulazizShehri/MedScale/pull/529) | `17cb099d` | **24/24 PASS** | Safe model acquisition staging guards; defensive read-only external SQLite; reserved vault path guards; `catch_unwind` isolation in `medscale-pack`. |
| [#527](https://github.com/AbdulazizShehri/MedScale/pull/527) | `10818e03` | **23/23 PASS** | Keyed HMAC-SHA256 sealed-blob filenames (`k1_<hmac>.sealed`); Browse URL path PII scanning; path-free storage errors + `sanitize_error_message`. |
| [#531](https://github.com/AbdulazizShehri/MedScale/pull/531) | `81cf3b22` | **23/23 PASS** | Sealed `vault_helper_records` table in `meta.sealed`; hard WebView2 disk-residue assertions in `scripts/e2e/installed-journey.mjs`. |
| [#532](https://github.com/AbdulazizShehri/MedScale/pull/532) · [#533](https://github.com/AbdulazizShehri/MedScale/pull/533) | `80c67d2d` · `17e780de` | **6/6 PASS** | Updated qualification/handoff docs and recorded earlier Option B RC (`45916049004`, `15164819520`). |

### Desktop UX Overhaul & Full OpenMed `v4.0.0` + Agent `v1.0.3` Absorption (`#535`–`#547`)

| PR | Merged `main` Commit | Exact-Head CI | Summary |
| --- | --- | --- | --- |
| [#535](https://github.com/AbdulazizShehri/MedScale/pull/535) · [#536](https://github.com/AbdulazizShehri/MedScale/pull/536) | `e6590b47` · `d36ada66` | **PASS** | Premium Desktop design system, `SegmentedBar` / `Spark` / `Matrix` / `LifecycleStepper` data visualizations, accessibility & Dark/Light AA contrast refinements, and Documents FHIR import default-subject fix. |
| [#537](https://github.com/AbdulazizShehri/MedScale/pull/537) · [#538](https://github.com/AbdulazizShehri/MedScale/pull/538) | `ef3e4fce` · `d1cd3bd0` | **PASS** | OpenMed Waves 1–2: provenance-preserved `2,266`-model catalog, `35` languages (`ZeroShot` / `GLiNER` / `Whisper` / `MedVL` metadata), `@medscale/sdk`, `53` PII identifiers, `25` policy presets, Hijri/Solar Hijri/Bikram Sambat calendar shifting, RTL `FSI`/`PDI` isolation, `k`/`l`/`t` risk, LOINC/ConText/Sig/SDOH/TNM/PGx/UCUM. |
| [#539](https://github.com/AbdulazizShehri/MedScale/pull/539) · [#540](https://github.com/AbdulazizShehri/MedScale/pull/540) | `9df24f32` · `55dd2d49` | **PASS** | OpenMed Waves 3–4: Pure-Rust multimodal (`PDF`/`OOXML`/`EPUB`/`EDF+`/`aECG`/`WFDB`/audio) + DICOM PS3.15 scrubber, FHIR R4/R5/HL7v2/C-CDA/X12/OMOP/DHIS2/openEHR interop, `ActionGraph`, MCP stdio + SSRF guards, eval harness, notices, and Wave 4 parity report. |
| [#541](https://github.com/AbdulazizShehri/MedScale/pull/541) · [#542](https://github.com/AbdulazizShehri/MedScale/pull/542) | `3b6029c8` · `c7accddf` | **PASS** | Waves A–B: Parser/privacy/auth security hardening, CLI contract parity, CI speedups, full Apache-2.0 source absorption of `integrations/clinical-evidence-python` (`1,700+` Python modules, zero external runtime dependencies), Go SDK, Web/Electron/Tauri/React Native kits, `medscale-skills` (`74` skills / `5` packs), and supervised stdio Python worker bridge. |
| [#543](https://github.com/AbdulazizShehri/MedScale/pull/543) · [#544](https://github.com/AbdulazizShehri/MedScale/pull/544) | `9db2d1a1` · `63e226ad` | **PASS** | Waves C–D: Unified pure-Rust local runtimes (`Candle` SafeTensors/GGUF/Whisper/T5, `tract-onnx`, GLiNER, zero `pyo3`/`hf-hub`), DSSE/OMAE envelopes, 7 `BigMed-278M` CPU model executions, AES-GCM AEAD encrypted surrogate vault & differential-privacy ledger (`v22`), clinical timelines (`TIMEX3`), CIRCE cohorts, extractive claim verification, DICOM Safe Private + pixel blackout, Bulk FHIR / SMART audits. |
| [#545](https://github.com/AbdulazizShehri/MedScale/pull/545) · [#546](https://github.com/AbdulazizShehri/MedScale/pull/546) | `fe419f18` · `689fac73` | **PASS** | Waves E–F: `15`-tool consent-enforced MCP (`ConsentReceipt` HMAC), Bearer-authenticated local HTTP `medscale serve`, stratified bootstrap/subgroup fairness/cross-lingual calibration eval, ecosystem inventory ([`OPENMED_ECOSYSTEM_INVENTORY.md`](../openmed/OPENMED_ECOSYSTEM_INVENTORY.md)), capability superiority matrix ([`CAPABILITY_PARITY_AND_SUPERIORITY_MATRIX.md`](../openmed/CAPABILITY_PARITY_AND_SUPERIORITY_MATRIX.md)), and comparative benchmarks ([`BENCHMARKS.md`](../openmed/BENCHMARKS.md)). |
| [#547](https://github.com/AbdulazizShehri/MedScale/pull/547) | `3d120c01` | **28/28 (+1 skipped) PASS** | Wave G: Compile-time embedded `74`-skill fallback (`SkillsSource::Bundled`), `16`th MCP tool (`medscale.skills.discover`), HTTP `/v1/skills` & `/v1/skills/execute` with Keep-Alive + strict `expected_state_digest`/`approval_receipt.v2` OCC, parallel `medscale batch`, hardened opt-in `-I -B` Python stdio bridge (`python-worker`), `ClinicalSkillsStudio` + `PythonWorkerStudio` Desktop UI, `1,482` 7-family real CPU execution receipts, and comparative OpenMed `v4.0.0` benchmark suite. |

---

## 3. Refreshed `0.1.0-beta.1` Release Candidate (`main@3d120c01`)

**Non-public workflow run:** [`46340120610`](https://github.com/AbdulazizShehri/MedScale/actions/runs/46340120610) (`release-candidate.yml`, dispatched on `main` at `3d120c0100d0c8ffc74c3bd681d6a00a8937f75a`; **15/15 jobs completed / success**)
- **Staged artifact:** `medscale-release-candidate-0.1.0-beta.1` (Artifact ID `15350345176`, `494,184,439` bytes)
- **Archive digest:** `sha256:fdec139ca8d7b1d5f59511169b04a63528c10b93e856a6e9703bf8065ce1a6af`
- **Expiration:** `2027-02-28T05:17:34Z` (90-day retention)
- **Checksum verification:** `sha256sum -c SHA256SUMS` **34/34 OK** in CI and independently re-hashed locally across all 34 files (**34/34 verified, 0 mismatches**)
- **Package manifests & SBOMs:** All 6 CycloneDX 1.5 SBOMs parsed cleanly (**844 components** each), and all 5 Spec 101 per-installer `package-manifest.json` files cross-checked against exact `source_sha`, installer bytes/SHA-256, `sbom_sha256`, and `notice_sha256`
- **Malware scan (`clamav.txt`):** ClamAV `1.5.4` (`3,628,222` signatures), `Scanned files: 34` (`1.96 GiB` expanded archive data), **`Infected files: 0`**
- **Build provenance:** `actions/attest-build-provenance` signed SLSA v1 attestation for all **34 subjects** via Public Good Sigstore + Rekor ([attestation 73896609](https://github.com/AbdulazizShehri/MedScale/attestations/73896609)); independently verified locally with `gh attestation verify` on `MedScale_0.1.0_x64-setup.exe` and `medscale-0.1.0-x86_64-pc-windows-msvc.zip` (`-R AbdulazizShehri/MedScale`, **PASS**)
- **Website manifest dry-run:** In-memory `checkedManifest` validation (`web/src/lib/release-manifest-gen.ts`) accepted all 13 download platforms from `artifact-inventory.json` (`sourceSha: 3d120c0100d0c8ffc74c3bd681d6a00a8937f75a`) with zero errors while keeping `web/src/lib/release-manifest.json` untouched (`"release": null`) and `QUALIFIED_RELEASE_TAGS` empty (`[]`)

### Platform Qualification Evidence (Run `46340120610`)

| Platform / Surface | Engineering Status | Signing State | Exact Qualification Evidence (`run 46340120610`) |
| --- | --- | --- | --- |
| **Windows x64 installer** (`MedScale_0.1.0_x64-setup.exe`, `15,247,559` B, `980cdcc3...`) | **Qualified (unsigned Beta)** | `unsigned` (`NOT_GRANTED`) | **25/25** installed-journey steps PASS (`windows.json`): Mark of the Web install, no-account launch, sample FHIR refusal (`#524`), 5/5 launches `inprivate: true`, `pref_on_disk` `0` hits (`131`/`149` scanned), `0` unnamed focusable controls, `0` clipped layouts, `0` idle remote connections, failed-download & kill-during-download recovery (`0` partial leftovers), consented Whisper download (`151,060,136` B) & real speech transcription (`0.818` recall across 11 words), encrypted vault & FHIR import, Research Canvas note, positive-control WebView scan PASS, `webview_residue` `0` hits (`149` scanned, `0` unreadable) enforced by `#531` hard assertion, uninstall keeping data (`user_data_kept_after_uninstall: true`), reinstall opening same vault, final uninstall. Locally installed via `/S`, interactively verified across Dark/Light themes (`0` clipped, `0` unnamed controls, `74` bundled skills offline + supervised Python worker), and cleanly uninstalled. |
| **Windows x64 portable zip** (`MedScale_0.1.0_x64-portable.zip`, `26,272,004` B, `b1e096e4...`) | **Qualified (unsigned Beta)** | `unsigned` | Extracted and opened on a clean runner (`PORTABLE_LAUNCH: PASS`). |
| **macOS Apple Silicon DMG** (`MedScale_0.1.0_aarch64.dmg`, `22,679,427` B, `92e67c13...`) | **Qualified (ad-hoc Beta)** | `ad-hoc (not Developer ID, not notarized)` | Real-DMG check (`macos-latest`): `DMG_VERIFY=PASS`, `COPY_TO_APPLICATIONS=PASS`, `CODESIGN_VERIFY=PASS` (`0x10002(adhoc,runtime)`), `SPCTL: rejected`, `LAUNCH_FROM_APPLICATIONS=PASS`, `ALIVE_AFTER_LAUNCH=PASS`, `QUIT=PASS`, `REOPEN=PASS`, quarantined Gatekeeper block recorded (`CASE_DOWNLOADED_0081=GATEKEEPER_BLOCKED`), Open Anyway verified (`CASE_SIMULATED_01C1=WINDOW_VERIFIED`), `REMOVE_APP=PASS`, `USER_DATA_AFTER_REMOVAL=kept`. |
| **macOS Intel DMG** (`MedScale_0.1.0_x64.dmg`, `24,850,556` B, `2d6a8127...`) | **Qualified (ad-hoc Beta)** | `ad-hoc (not Developer ID, not notarized)` | Built on `macos-15-intel`; identical real-DMG check (`macos-15-intel`): `DMG_VERIFY`, `COPY_TO_APPLICATIONS`, `CODESIGN_VERIFY`, `LAUNCH_FROM_APPLICATIONS`, `QUIT`, `REOPEN`, Gatekeeper + Open Anyway verification, `REMOVE_APP`, `USER_DATA_AFTER_REMOVAL=kept` all PASS. |
| **Linux x64 `.deb` & AppImage** (`25,806,156` B / `101,489,144` B) | **Qualified (unsigned Beta)** | `unsigned` | `.deb` `INSTALL`/`LAUNCH`/`UNINSTALL: PASS` (with reinstall keeping data); AppImage `APPIMAGE_LAUNCH: PASS` on `ubuntu-22.04`. |
| **Linux arm64 `.deb` & AppImage** (`26,205,184` B / `99,826,184` B) | **Qualified (unsigned Beta)** | `unsigned` | `.deb` `INSTALL`/`LAUNCH`/`UNINSTALL: PASS` (with reinstall keeping data); AppImage `APPIMAGE_LAUNCH: PASS` on `ubuntu-22.04-arm`. Requires ARMv8.2-A CPU with FP16. |
| **CLI (5 targets)** (`24,014,005`–`26,857,445` B) | **Qualified (unsigned Beta)** | `unsigned` | `BINARY_TESTS_AND_CLEAN_PATH_RUN: PASS` for Windows x64, macOS arm64, Linux x64, Linux arm64; macOS x64 extracted & smoke-run under Rosetta 2; extracted Windows RC CLI (`medscale-0.1.0-x86_64-pc-windows-msvc.zip`) locally smoke-tested outside repo (`medscale 0.1.0`, `74` bundled skills offline, `16`-tool MCP, `serve` Keep-Alive, `python-worker ucum`, `batch`, `interop`, `eval` all PASS). |
| **Website (`medscale.si`, `web/`)** | **Verified & gated (inactive)** | n/a | `release-manifest.json` (`"release": null`), `QUALIFIED_RELEASE_TAGS = []`, `release.test.ts` + `release-manifest-gen.test.ts` **26/26 PASS**, `node scripts/check-proof.mjs` PASS (`2266 models, 35 languages, 5 families, 103 specs, 1453 Rust tests`). |

### Founder Publication Package (13 `APPROVE` + 13 `SIGNING` Lines)

Full 34-file table (including all 15 per-installer `package-manifest.json`, `SBOM.cdx.json`, and `NOTICE.md` companions and exact `APPROVE`/`SIGNING` lines) is recorded in [RELEASE_CANDIDATE_0.1.0-beta.1.md](../release/RELEASE_CANDIDATE_0.1.0-beta.1.md). To publish `v0.1.0-beta.1`:

1. Create immutable GitHub Release `v0.1.0-beta.1` at commit `3d120c0100d0c8ffc74c3bd681d6a00a8937f75a` uploading **all 34 files + `SHA256SUMS`** from artifact `15350345176`.
2. Post one founder GitHub comment containing the exact 13 `APPROVE <sha256>` lines and 13 `SIGNING <key> <state>` lines listed in [RELEASE_CANDIDATE_0.1.0-beta.1.md](../release/RELEASE_CANDIDATE_0.1.0-beta.1.md).
3. Run `web/scripts/manifest-from-candidate.mjs` against `artifact-inventory.json`, verify `npm run verify-release` passes against the published bytes, and deploy `medscale.si`.

---

## 4. Privacy & Security Readiness Ledger (`REAL_DATA_READINESS.md`)

All engineering blockers (**B1–B5**) and technical hardening items (through Wave G `#547`) are implemented, tested on `main@3d120c01`, and packaged into the `main@3d120c01` release candidate:

| Item | Status | Evidence |
| --- | --- | --- |
| **B1** Encrypted-only FHIR import & sealed patient list | **Done** (`#492`, `#524`) | Sample workspace refuses all user imports (verified live in `run 46340120610` step `sample-import-needs-encrypted-vault`); encrypted vault keeps resources and `roster_from_core` sealed. |
| **B2** Real FHIR decimals, Bundle splitting, streaming, exact citations | **Done for import** (`#516`–`#522`) | Tested against 5 public HL7 US Core & IPS fixtures (`fixtures/public/hl7`); vendor-specific portal exports not yet tested. |
| **B3** Idle auto-lock, passphrase change, recovery-code replacement | **Done** (`#512`, `#528`) | Enforced in both UI and Rust host (`State::enforce_idle_lock`); CLI + Settings replacement; `#457` close-guard. |
| **B4** Rollback generation counter & hash-chained audit | **Done (with documented local-disk limits)** | Sealed generation counter + device-local check; transactional hash-chained `audit_chain` + `medscale vault verify-audit`. |
| **B5** Verified backup & restore | **Done** (`#485`) | Desktop + CLI verified backup/restore keeping replaced vault; tested across storage, Core, IPC, CLI. |
| **B6** Legal notices, terms, intended use | **Drafts ready for counsel** (`#523`) | `docs/legal/drafts/` — not in effect; requires legal counsel and founder approval. |
| 64 MiB Argon2id + transparent rewrap | **Done** (`#526`) | `medscale-keys` + `medscale-storage` tests + full workspace CI + live installed-journey vault creation. |
| Secret zeroization in memory & crash-dump hardening | **Done** (`#526`) | `Zeroizing`/`ZeroizeOnDrop` across KDF/recovery/IPC/React + `disable_crash_dumps()` at Desktop & CLI startup. |
| Keyed sealed-blob filenames, Browse URL PII guard & AEAD surrogate/DP ledger | **Done** (`#527`, `#544`) | `k1_<hmac>.sealed` blobs, Browse URL PII scanning, SQLCipher `v22` AEAD surrogate vault & DP budget ledger. |
| Sealed desktop helper files | **Done** (`#531`) | `vault_helper_records` in `meta.sealed`; verified `webview_residue: 0` in live Windows installed journey (`run 46340120610`). |
| Embedded skills bundle, Keep-Alive Auth/OCC & supervised `-I -B` Python bridge | **Done** (`#547`) | Compile-time symlink-checked `74`-skill fallback (`SkillsSource::Bundled`), non-ASCII Bearer auth + chunked rejection, `expected_state_digest` + single-use `approval_receipt.v2` replay protection, opt-in `env_clear()` `-I -B` Python bridge. |
| BitLocker / FileVault policy | **Founder decision** | Policy choice whether to detect or require OS full-disk encryption. |

---

## 5. Reproducible Local Build, Benchmark & Verification Results

Verified locally on Windows 11 (Rust `1.97.1` / cargo workspace, Node `v24.19.0`, Python `3.14.7`, Strawberry Perl + NASM, VS 2022 Build Tools):

- **Workspace Rust & Tauri gates:** `cargo fmt --all -- --check`, `cargo fmt --manifest-path apps/desktop-tauri/src-tauri/Cargo.toml -- --check`, `cargo deny check advisories bans licenses sources` (workspace + `src-tauri`), `cargo clippy --workspace --all-targets --locked -- -D warnings`, Tauri `clippy`, `cargo test --workspace --locked` (`0` failed), Tauri `wave3_multimodal_interop_agent_and_eval_ipc_roundtrip`, and release `cargo build --release -p medscale-cli --locked` (`80,713,728` B) — **PASS**
- **Comparative performance vs. pinned OpenMed `v4.0.0` ([`BENCHMARKS.md`](../openmed/BENCHMARKS.md)):** Cold CLI startup `35.999 ms` vs `8,724.916 ms` (`~242.4x` faster), live RAM `11.69 MB` vs `158.02 MB` (`~13.5x` smaller), `1,000`-note batch `202.544 ms` (`4,937.2 docs/sec`) vs `748.051 ms` (`1,336.8 docs/sec`, `~3.69x` faster), `/v1/clinical/analyze` `1.367 ms` vs `24.153 ms` `p50` (`~17.7x` lower latency), and `7` local CPU runtime families (`1,482` receipts, `weights_retained_on_disk: false`).
- **Python clinical package (`integrations/clinical-evidence-python`):** `python -m pytest tests -q` — **459 passed, 182 subtests passed** (58.90s).
- **TypeScript & cross-platform SDKs/kits:** `@medscale/sdk` (`sdk.test.mjs` + `live_serve.test.mjs` against release `medscale.exe`, **4/4 PASS**), `medscale-kit-web` (**2/2 PASS**), `kit-electron` / `kit-tauri` / `react-native` `tsc --noEmit` — **PASS**; Go SDK verified in CI (`clinical-evidence-python / Go SDK unit & HTTP mock suite` PASS).
- **Desktop & Website:** `apps/desktop-tauri` `npm test` (**85/85 PASS**) + `tsc --noEmit`; `web` release gate tests (**26/26 PASS**) + `node scripts/check-proof.mjs` (**PASS**: `2266 models, 35 languages, 5 families, 103 specs, 1453 Rust tests`); in-memory `checkedManifest` dry-run against `run 46340120610` (`13` platforms) — **PASS**.
- **Candidate artifact `15350345176` local verification:** **34/34 SHA-256 verified** (0 mismatches), **6/6 CycloneDX 1.5 SBOMs** valid (844 components each), **5/5 package manifests** cross-checked, ClamAV `1.5.4` **0 infected**, `gh attestation verify` SLSA v1 **PASS**, standalone Windows RC CLI (`medscale 0.1.0`) smoke-run **PASS**, and installed Windows RC Desktop Dark/Light capture (16 screens) & silent uninstall — **PASS**.
- `python scripts/check_public_repository_hygiene.py` & `pwsh -NoProfile -File scripts/check-dependency-direction.ps1`: **PASS**.

---

## 6. Remaining Founder-Only & External Decisions

Engineering has no remaining implementation or qualification blockers for the `0.1.0-beta.1` public engineering Beta. Only founder-only and external-authority gates remain open:

1. **Public Beta publication decision (the one remaining step for `0.1.0-beta.1`):** Review artifact `15350345176` (run [`46340120610`](https://github.com/AbdulazizShehri/MedScale/actions/runs/46340120610)), create immutable GitHub Release `v0.1.0-beta.1` at `3d120c0100d0c8ffc74c3bd681d6a00a8937f75a` with all 34 files + `SHA256SUMS`, post the founder `APPROVE` + `SIGNING` comment, and authorize activating `medscale.si` downloads.
2. **Code signing & distribution route (`#507` / Draft PR `#508`):** Decide timing of Microsoft Store MSIX submission (Partner Center) and SignPath Foundation application (once first public release exists) or paid Windows/Apple Developer ID certificates.
3. **Independent human security review (OPEN):** Commission an external security assessment (required to close `TAURI_WEBVIEW_PRIVACY_QUALIFICATION` and `PRIVATE_DATA_READY`).
4. **Legal & regulatory review (B6, OPEN):** Have qualified counsel review `docs/legal/drafts/` (FTC Health Breach Notification Rule, GDPR Art. 9, Saudi PDPL/SFDA, Washington MHMDA, EU MDR Rule 11 / FDA CDS, and SNOMED/LOINC/ICD terminology licensing).
5. **Disk encryption policy & real-PHI authorization (OPEN):** Decide BitLocker/FileVault check policy and whether to ever authorize real patient data or clinical use in writing (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED` and `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED` remain strictly in force).
