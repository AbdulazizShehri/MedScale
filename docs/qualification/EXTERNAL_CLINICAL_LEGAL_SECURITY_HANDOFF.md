# MedScale External Clinical, Legal, Privacy & Human Security Handoff

**Current Governance & Safety State (`main@e5e3be85`, Qualified `v0.1.0` Build `b40bb743` / RC [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467)):**

- `RELEASE_READY = false`
- `REAL_PHI_AUTHORIZATION = NOT_AUTHORIZED`
- `CLINICAL_USE_AUTHORIZATION = NOT_AUTHORIZED`
- `TAURI_WEBVIEW_PRIVACY_QUALIFICATION = OPEN`
- `FINAL_V0_UI_ACCESSIBILITY_QUALIFICATION = EXTERNAL_MEASUREMENT_REQUIRED`

> [!IMPORTANT]
> Automated CI checks, AI-assisted code reviews, and synthetic test suites do **not** constitute legal sign-off, clinical validation, medical-device clearance, regulatory compliance (HIPAA, GDPR, Saudi PDPL/SFDA, EU MDR, US FDA), or an independent human security audit.

---

## 1. Research Release vs. Clinical / Real-PHI Boundary Separation

| Scope Dimension | `v0.1.0` Research Software Release | Real PHI / Clinical Deployment (PROHIBITED) |
|---|---|---|
| **Authorized Data** | Bundled synthetic fixtures, user-created synthetic data, opted-in non-patient licensed recordings (e.g., LibriSpeech) | Real patient records, identifiable health data, live clinical encounters (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`) |
| **Permitted Users & Purpose** | Clinicians, informaticists, researchers, and developers evaluating local software workflows | Clinical diagnosis, triage, treatment decisions, or patient care (`CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`) |
| **Why Open Privacy / A11y Gates Do Not Block Research Release** | Sample workspace is intentionally non-clinical/synthetic and explicitly refuses user FHIR imports (B1); encrypted vaults protect research artifacts; unsigned/ad-hoc + `OPEN` WebView/manual AT status are openly disclosed per [`ZERO_COST_DISTRIBUTION.md`](../release/ZERO_COST_DISTRIBUTION.md) | Any real-PHI or clinical authorization requires closing `TAURI_WEBVIEW_PRIVACY_QUALIFICATION`, `FINAL_V0_UI_ACCESSIBILITY_QUALIFICATION`, independent human security review, legal/regulatory review (B6), and explicit written founder authorization ([`REAL_PHI_AUTHORIZATION_PACKAGE.md`](../beta/REAL_PHI_AUTHORIZATION_PACKAGE.md)) |

---

## 2. System, Security & Data-Flow Architecture

```mermaid
flowchart TD
  UI["Tauri 2 WebView Client (InPrivate / Ephemeral)"] -->|Named Command Allowlist / Strict CSP| HOST["Local Rust Desktop Host (apps/desktop-tauri)"]
  CLI["Local CLI / MCP / medscale serve (127.0.0.1 Bearer)"] --> CORE["Rust Core Authority Facade (crates/medscale-core)"]
  HOST --> CORE
  CORE --> VAULT["Encrypted Vault: SQLCipher AES-256 + Keyed AES-GCM Blobs (crates/medscale-storage)"]
  CORE --> KEYS["Argon2id (64 MiB) + OS Keyring + Zeroizing Keystore (crates/medscale-keys)"]
  CORE --> MULTIMODAL["Clinical Multimodal OCR (StreamingTesseractEngine: stdin PNG -> stdout TSV, 0 temp files)"]
  CORE --> ASR["Local Candle / ONNX / Whisper / GLiNER Runtimes (opt-in weights, pinned SHA-256)"]
  CORE -. Denied by Default .-> NET["Network Broker (No Telemetry / Zero Idle Egress)"]
  ASR -. Explicit User Opt-In Download Only .-> HF["Public Allowlisted Hugging Face Whisper Weights"]
```

- **Reference Documents for External Reviewers:**
  - Architecture & Trust Boundaries: [`docs/security/TRUST_AND_PRIVACY_MODEL.md`](../security/TRUST_AND_PRIVACY_MODEL.md)
  - WebView Privacy Evidence & Open Gaps: [`docs/qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md`](WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md)
  - Known Technical Issues & Residual Limits: [`docs/beta/KNOWN_ISSUES.md`](../beta/KNOWN_ISSUES.md)
  - Real-PHI Blockers & Decision Package: [`docs/beta/REAL_DATA_READINESS.md`](../beta/REAL_DATA_READINESS.md), [`docs/beta/REAL_PHI_AUTHORIZATION_PACKAGE.md`](../beta/REAL_PHI_AUTHORIZATION_PACKAGE.md)
  - Vulnerability Disclosure & Incident Handling: [`SECURITY.md`](../../SECURITY.md)

---

## 3. Consolidated Risk Register & Residual Technical Limits

| Area | Control Implemented on `main` | Residual Risk Requiring External Review / Acceptance |
|---|---|---|
| **Unlocked Vault Working DB** | AES-GCM sealed blobs (`k1_<hmac>.sealed`), Argon2id 64 MiB (`crates/medscale-keys`), 15-min Rust-enforced idle auto-lock, verified backup/restore, SQLCipher page-encrypted `meta.work.sqlite3` (`crates/medscale-storage`) | While unlocked, SQLCipher DEK & plaintext buffers reside in process memory and temporary WAL/journal state; OS swap/pagefile, volume shadow copies, full-disk encryption (BitLocker/FileVault/LUKS), and backup media reside with the host OS/operator |
| **Crash Dumps & Memory** | `disable_crash_dumps()` at Desktop & CLI startup; `Zeroizing`/`ZeroizeOnDrop` on passphrase/DEK/recovery buffers | OS-level swap, WebView compositor/GPU process memory, and external clipboard history managers (90s best-effort app clear) remain outside full app erasure |
| **Rollback Detection (B4)** | Sealed monotonic generation counter + hash-chained `audit_chain` (`medscale vault verify-audit`) | Device-local generation file sits beside the vault; an attacker with full filesystem delete privileges can remove the external counter |
| **Model Catalog & Local AI** | `2,266` catalog entries (`medscale/<slug>`), pinned SHA-256 verification on allowlisted Whisper downloads, proposal-only UI | Appearing in catalog is **not** clinical or runtime endorsement; unverified external Packs are refused until trusted Pack signing exists |
| **Code Signing & Updates** | SHA256SUMS + SLSA v1 provenance (`attestations/81747707`) + ClamAV `1.5.5` (`0/34`); manual update check only | Windows/Linux/CLI are `unsigned`; macOS DMGs are `ad-hoc` / not notarized until Store (`#507`), SignPath, or Apple Developer ID enrollment |

---

## 4. Preserved Local OCR Qualification Scope & Explicit Limitations

- **Verified Evidence Source:** Hosted Ubuntu workflow [`49437152242`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49437152242) (`tesseract 5.5.0`, `Python 3.12.16`, `Linux-7.0.0-1020-azure-x86_64`), artifact `ocr-benchmark-report` (`16832535174`), executed under kernel `unshare -n` network-namespace isolation.
- **Selected Engine:** `StreamingTesseractEngine` (`stdin-stdout-tsv`, `0` temporary files created, `0` outbound socket attempts, `child_peak_rss_mb: 57.44`, DP chunk preserved with `50 <= DPI <= 2400`, `-c textord_noise_rejrows=0 -c textord_noise_rejwords=0` enabled when `"ara"` is requested).
- **Measured Synthetic Benchmark (`overall_passed: true`):** `0.0` CER and `0.0` WER across all 6 synthetic test cases:
  1. `english_clinical_note` (`en`, `13` words, `147.92 ms`)
  2. `arabic_rtl_clinical_note` (`ar`, `13` words, `80.85 ms`, Unicode Arabic verified)
  3. `mixed_arabic_english_document` (`ar`/`en`, `7` words, `154.04 ms`, bilingual scripts verified)
  4. `multicolumn_lab_table` (`en`, `12` layout blocks, `196.23 ms`, `layout_CER=0.0`, `layout_WER=0.0`)
  5. `rotated_scan_90deg_recovered` (`en`, `4` words, `108.52 ms`)
  6. `low_quality_degraded_scan` (`en`, `3` words, `108.10 ms`)
  - Plus fail-closed rejection/enforcement for malformed images, cancellation, output size limit, and timeouts (`zero_temp_files_on_errors: true`).
- **Explicit OCR Limitations (Must Be Disclosed):**
  1. Measured strictly on rendered/synthetic PNG fixtures using English (`eng`) and Arabic (`ara`) traineddata — **not** universal accuracy across handwritten clinical charts, complex multi-page PDFs with skew/stamps/noise, non-EN/AR scripts, or real hospital scans.
  2. Requires user-installed host `tesseract` (keeps installers compact at `15.3–26.0 MiB`); if absent or language packs are missing, OCR is unavailable locally.

---

## 5. Human Oversight, Legal Drafts & Reviewer Questionnaires

- **Human Oversight Guarantee:** All AI extractions, de-identification previews, transcripts, and workflow outputs remain advisory **proposals** citing exact underlying source spans/conflicts; no AI output automatically alters canonical vault records.
- **Data Retention & Deletion:** Research vaults persist locally until the user unlinks/deletes them (`Settings -> Back up vault` / explicit vault deletion; NSIS/DMG/DEB uninstall intentionally preserves user vault data and warns that OS backups/snapshots/SSD wear-leveling prevent absolute cryptographic overwrite guarantees).
- **Legal Documentation Packet (`docs/legal/drafts/` — Drafts Only, Not Legal Advice):**
  - [`INTENDED_USE_DRAFT.md`](../legal/drafts/INTENDED_USE_DRAFT.md), [`PRIVACY_NOTICE_DRAFT.md`](../legal/drafts/PRIVACY_NOTICE_DRAFT.md), [`TERMS_OF_USE_DRAFT.md`](../legal/drafts/TERMS_OF_USE_DRAFT.md), [`LICENSE_COUNSEL_PACKET.md`](../legal/LICENSE_COUNSEL_PACKET.md), [`NOTICE_INVENTORY.md`](../legal/NOTICE_INVENTORY.md), and [`PHI_READINESS_CHECKLIST.md`](../legal/PHI_READINESS_CHECKLIST.md).
- **Questions Requiring External Professional Sign-Off:**
  - **Qualified Legal Counsel:** Confirm medical-device exclusion boundaries (Saudi SFDA, EU MDR Rule 11, US FDA CDS guidance); confirm local-first controller/processor posture (Saudi PDPL, GDPR Article 9, HIPAA, FTC HBNR, Washington MHMDA); approve public notices, Apache-2.0 interaction, and terminology/model licensing terms (`SNOMED CT`, `LOINC`, `ICD`, `ATC`, `UMLS`, `webpki-roots` `CDLA-Permissive-2.0`).
  - **Clinical / Regulatory Reviewer:** Evaluate proposal-only citation UI, conflict/absence preservation, and hallucination/calibration evidence before any prospective clinical evaluation study.
  - **Independent Human Security Assessor:** Penetration-test key wrapping, `meta.work.sqlite3` lifecycle, Tauri capability/CSP IPC boundary, WebView2/WKWebView/WebKitGTK isolated profiles on real customer OS images, swap/crash/clipboard behavior, and Pack supply-chain threat model prior to any Option B/C real-PHI authorization.
