# MedScale SignPath Foundation OSS Application Packet

- **Application portal:** <https://signpath.org/apply>
- **Current status:** `PREPARED_NOT_ACTIVE` (`SIGNING = UNSIGNED_OR_ADHOC` until SignPath Foundation approves the project and onboarding secrets are enabled by the founder).
- **Zero-cost prerequisite check (`2026-12-01`):** Every published prerequisite for submitting a SignPath OSS application is **satisfied**:
  1. First unsigned release is **publicly released and immutable**: [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (`published_at: 2026-12-01T19:24:16Z`, tag commit `3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`).
  2. Live public download page describes exact behavior, checksums, and signing state: <https://medscale.si/download/>.
  3. Public Code Signing Policy page published: [CODE_SIGNING_POLICY.md](https://github.com/AbdulazizShehri/MedScale/blob/main/docs/release/CODE_SIGNING_POLICY.md).
  4. Machine-readable SignPath policy & artifact configuration staged: [`packaging/signpath/signpath-policy.json`](https://github.com/AbdulazizShehri/MedScale/blob/main/packaging/signpath/signpath-policy.json).
  5. Automated readiness verifier: `python scripts/verify_signpath_readiness.py`.

---

## Copy-Paste Answers for SignPath OSS Application Form

| Application Field | Verified Value |
| --- | --- |
| **Project / Product Name** | `MedScale` (`projectSlug: medscale`) |
| **Source Repository** | `https://github.com/AbdulazizShehri/MedScale` |
| **Project Website / Download Page** | `https://medscale.si` · `https://medscale.si/download/` |
| **Already Released Artifacts** | `https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1` (`35` assets incl. `SHA256SUMS`, CycloneDX 1.5 SBOMs, third-party notices/MPL source bundles, SLSA v1 provenance `attestations/74436760`); `v0.1.0` candidate staged as unpublished draft `471725312` (`b40bb743`, run `49572114467`, SLSA v1 `attestations/81747707`) |
| **Public Code Signing Policy URL** | `https://github.com/AbdulazizShehri/MedScale/blob/main/docs/release/CODE_SIGNING_POLICY.md` |
| **First-Party License** | `Apache-2.0` (`LICENSE`), no commercial dual-licensing or proprietary runtime components |
| **Third-Party License / Data Asset Disclosure** | All third-party notices and MPL source archives ship in `*-notices.zip` & `THIRD_PARTY_NOTICES.md`. Rust crate `webpki-roots` carries `CDLA-Permissive-2.0` (certificate authority root data license rather than an OSI software license) and is explicitly disclosed for SignPath Foundation data-asset exception review. Typography (`Inter`, `JetBrains Mono`) uses `OFL-1.1`. |
| **Telemetry / Privacy Guarantee** | Local-first Clinical Intelligence OS; zero mandatory accounts, zero unsolicited network calls or telemetry (`0` idle remote connections verified in CI E2E); model weights are opt-in user downloads validated by pinned SHA-256 digests. |
| **Uninstall Mechanism** | Per-user NSIS uninstaller (`Settings -> Apps`) preserving user-created encrypted data folders unless manually removed; optional MSIX package via Windows Package Manager / Microsoft Store. |
| **Trusted Build Environment** | GitHub Actions on `refs/heads/main` with OIDC (`id-token: write` scoped strictly to signing job upon activation) in `.github/workflows/release-candidate.yml`, `.github/workflows/tauri-preview.yml`, and `.github/workflows/cli-release.yml`. |
| **Windows Artifacts Scoped for Signing** | `MedScale_*_x64-setup.exe`, `MedScale.exe` (inside `MedScale_*_x64-portable.zip`), `medscale.exe` (inside `medscale-*-x86_64-pc-windows-msvc.zip`), optional `MedScale_*_x64.msix` (if side-loaded outside Microsoft Store). |
| **Author / Reviewer / Approver Split** | Founder `@AbdulazizShehri` (GitHub user ID `222180173`, MFA enforced) acts as sole Approver (`requireFounderExplicitApproval: true`, `autoPublish: false`). No AI agent holds signing approval authority. |
| **Mandatory Attribution Statement (once active)** | `Free code signing provided by SignPath.io, certificate by SignPath Foundation.` |

---

## Governance & Safety Boundaries Unchanged

- Applying for or enabling SignPath Foundation signing remains strictly founder-controlled (`@AbdulazizShehri`).
- Clinical & patient-data boundaries remain enforced: `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`, `RELEASE_READY=false`.
