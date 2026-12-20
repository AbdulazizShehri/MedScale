# MedScale Code Signing Policy

- **Status:** `PREPARED_NOT_ACTIVE` (`RELEASE_READY=false`)
- **Current `0.1.0` signing state:** Windows desktop installer/portable zip, Linux `.deb`/AppImage, and all 5 CLI archives (including standalone macOS `aarch64` & `x86_64` CLI binaries — Apple's ARM64 linker adds an un-notarized linker code-signature stub while Intel omits it; neither carries Developer ID or notarization) are **unsigned**. macOS ARM64 and x64 `.dmg` bundles are **ad-hoc signed only** (`0x10002`, not Developer ID signed and not notarized).
- **Integrity & provenance verification available today:** Every release artifact ships with `SHA256SUMS` and GitHub SLSA v1 build-provenance attestations (`gh attestation verify <file> --repo AbdulazizShehri/MedScale`).

---

## 1. Planned SignPath Foundation OSS Integration

MedScale has satisfied SignPath Foundation's pre-application public release prerequisites (immutable [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) and fallback [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) published with descriptions on `https://medscale.si/download/`), and is ready for founder submission at [`https://signpath.org/apply`](https://signpath.org/apply) using [`docs/release/SIGNPATH_APPLICATION_PACKET.md`](SIGNPATH_APPLICATION_PACKET.md) (verified via `scripts/verify_signpath_readiness.py`). Nothing in this repository implies SignPath acceptance before onboarding is completed and approved by the founder.

Upon active onboarding:
- **Public SignPath attribution (mandatory once active):**  
  *Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by SignPath Foundation.*
- **No unsolicited telemetry or background network calls:** MedScale operates local-first with opt-in user-initiated model downloads only (verified with `0` idle remote connections and `0` WebView disk residue in release-candidate end-to-end qualification).

---

## 2. Governance, Role Separation & Approval Controls

Signing policy configuration is staged in [`packaging/signpath/signpath-policy.json`](../../packaging/signpath/signpath-policy.json) (`schema: medscale.signpath-prep.v1`):

| Control | Policy Requirement |
| --- | --- |
| **Role separation** | Founder (`@AbdulazizShehri`, GitHub account ID `222180173`) holds sole **Approver** authority; automated CI/engineering agents act only as unprivileged submitters and cannot approve or trigger signing. |
| **Authentication & MFA** | GitHub and SignPath accounts for maintainers/approvers must enforce hardware/app MFA (`requireMfa: true`). |
| **Immutable build origin** | Signing requests may originate only from GitHub Actions OIDC (`id-token: write` scoped exclusively to the signing job) running on a pinned, verified `main` commit SHA (`requireImmutableSourceSha: true`). Existing workflows remain `contents: read`. |
| **No auto-publication** | `autoPublish: false` — signing does not publish a GitHub Release, mutate immutable tags, or activate `medscale.si` downloads (`requireFounderExplicitApproval: true`). |
| **Clean uninstall** | Every Windows install path maintains an explicit uninstall/removal mechanism (NSIS per-user uninstaller; Microsoft Store MSIX uninstall). |

---

## 3. Covered Artifacts & Licensing Scope

1. **Windows artifacts scoped for future SignPath signing (when enabled by founder):**
   - `MedScale.exe` and `medscale.exe` (signed before bundling portable/CLI `.zip` archives)
   - `MedScale_<version>_x64-setup.exe` (NSIS installer)
   - Optional side-loaded `.msix` packages when not countersigned directly via Microsoft Store Partner Center
2. **License transparency:**
   - First-party MedScale code is **Apache-2.0**.
   - Third-party dependency notices and MPL/LGPL source archives ship alongside every release (`*-NOTICE.md`, `*-notices.zip`, CycloneDX 1.5 `*.cdx.json`).
   - Note for SignPath Foundation review: Rust crate `webpki-roots` is licensed under `CDLA-Permissive-2.0` (certificate authority data license rather than an OSI software license) and must be disclosed/confirmed during SignPath Foundation onboarding.

---

## 4. Safety & Non-Clinical Boundaries

Code signing authenticates publisher integrity; it does **not** alter product safety gates:
- `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
- `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
- `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`
