# Apple macOS Distribution Readiness

- **Current `v0.1.0` candidate status (`main@b40bb743`, RC [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467)):**
  - `MedScale_0.1.0_aarch64.dmg` (`23,426,900` B, SHA-256 `5fff158d288ae0658cbce1b243f10f08241814636b5ddebb8fec3cf00062f68f`)
  - `MedScale_0.1.0_x64.dmg` (`25,861,678` B, SHA-256 `6cfbcbb99ed27d20acee3365df042f1cea3632c42099c2593d7a1d1214de9005`)
  - **Signature state:** **`ad-hoc (not Developer ID, not notarized)`** (`CODESIGN_FLAGS=0x10002(adhoc,runtime)`, `TeamIdentifier=not set`, `spctl --assess: rejected`) on macOS `.dmg` desktop bundles; standalone macOS CLI `.tar.gz` archives are marked **`unsigned`** (`cli-macos-arm64` carries Apple linker's default un-notarized ARM64 `LC_CODE_SIGNATURE`, while `cli-macos-x64` has no signature header; neither is Developer ID signed or notarized).
  - **Non-Store / zero-cost distribution truth:** Users install from GitHub Releases or [`https://medscale.si/download/`](https://medscale.si/download/) by verifying `SHA256SUMS` / SLSA v1 provenance (`gh attestation verify <file> --repo AbdulazizShehri/MedScale`), dragging `MedScale.app` into `/Applications`, choosing **Done**, and approving once via **System Settings → Privacy & Security → Open Anyway** ([ZERO_COST_DISTRIBUTION.md](ZERO_COST_DISTRIBUTION.md)). MedScale never recommends `spctl --master-disable` and never equates ad-hoc signatures with Developer ID notarization.

---

## 1. Paid Developer ID & Notarization Requirements (`MACOS_SIGNED_PRODUCT_QUALIFICATION`)

Apple does not waive the `$99/year` Apple Developer Program fee for individual open-source projects (fee waivers are restricted to qualifying nonprofit 501(c)(3), accredited educational, or government entities). Paid enrollment and credential provisioning are strictly founder-gated (`@AbdulazizShehri`) and must not be incurred or claimed without explicit founder authorization.

| Requirement | Current State (`v0.1.0` RC) | Post-Enrollment Production Standard |
|---|---|---|
| **Bundle Identifier** | `org.medscale.desktop.preview` ([`tauri.conf.json`](../../apps/desktop-tauri/src-tauri/tauri.conf.json)) | Preserve or migrate cleanly with vault backup/upgrade compatibility before notarized GA |
| **Apple Signing Identity** | `signingIdentity: "-"` (ad-hoc) | `Developer ID Application: <Holder Name> (<TEAMID>)` |
| **Hardened Runtime** | `0x10002(adhoc,runtime)` | `--options runtime` with `--timestamp` (RFC 3161 trusted timestamp) |
| **Entitlements Posture** | None custom; zero debug entitlements | Zero `com.apple.security.get-task-allow`; zero JIT or `disable-library-validation` overrides unless strictly required and reviewed |
| **Embedded Binary & Inside-Out Signing Order** | Ad-hoc bundle only | 1) Any nested Mach-O helpers / dylibs, 2) `MedScale.app/Contents/MacOS/medscale-desktop-tauri`, 3) `MedScale.app` bundle, 4) `.dmg` outer container (`codesign --force --sign ... --timestamp`) |
| **Notarization & Stapling** | `NOTARIZED=no` | `xcrun notarytool submit <dmg> --apple-id ... --password ... --team-id ... --wait`, followed by `xcrun stapler staple <dmg>` and `xcrun stapler validate` |
| **Gatekeeper Verification (`spctl`)** | `rejected` (`Insufficient Context` / ad-hoc) | `spctl --assess --type open --context context:primary-signature -vv <dmg>` and `spctl --assess --type execute -vv <app>` returning `source=Notarized Developer ID` |
| **Architectures** | Dual native builds: Apple Silicon (`aarch64` on `macos-latest`) and Intel (`x86_64` on `macos-15-intel`) | Signed & notarized workflow must cover both `aarch64.dmg` (required primary) and `x64.dmg` (`macos-15-intel`) if Intel DMG remains offered on [`release-macos-signed.yml`](../../.github/workflows/release-macos-signed.yml) |

---

## 2. Pre-Staged Signed Build Workflow & Secret Custody

The repository already provides a fail-closed manual signing workflow in [`.github/workflows/release-macos-signed.yml`](../../.github/workflows/release-macos-signed.yml):
- Triggers only via `workflow_dispatch` on a verified commit SHA already merged to `refs/heads/main`.
- Requires a protected GitHub Environment named **`macos-signing`** (founder `@AbdulazizShehri` as mandatory reviewer, self-review disabled, deployment branch restricted to `main`).
- Fails closed immediately if any of the 6 secrets is missing (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) — never falls back to ad-hoc signing.
- **Note for dual-arch parity:** [`release-macos-signed.yml`](../../.github/workflows/release-macos-signed.yml) now builds a matrix across both `macos-latest` (`arm64`) and `macos-15-intel` (`x64`) so both `aarch64.dmg` and `x64.dmg` pass `notarytool`, `stapler`, and `spctl` cleanly once Apple Developer credentials are provisioned in `macos-signing`.

---

## 3. Mandatory Post-Signing Qualification & Upgrade Checklist

A successful `.dmg` build in `release-macos-signed.yml` certifies **only** Apple signing, notarization, and stapling. Before cutting over any signed macOS release:
1. Run [`scripts/e2e/installed-dmg-macos.sh`](../../scripts/e2e/installed-dmg-macos.sh) on the exact signed/notarized `.dmg` artifacts across Apple Silicon and Intel runners and confirm:
   - `QUARANTINE_ON_APP=yes` with `spctl --assess --type execute` **accepted** (`source=Notarized Developer ID`) **without** clearing `com.apple.quarantine`.
   - Clean LaunchServices launch (`open /Applications/MedScale.app` exit `0`, window count `>= 1`), quit, reopen, `WKWEBVIEW_STORAGE_FILES=0`, and `WKWEBVIEW_PERSISTENT_COOKIES=0`.
2. Verify in-place upgrade over an existing `~/Library/Application Support/org.medscale.desktop.preview` encrypted vault created on `v0.1.0-beta.1` / `v0.1.0` (`Settings -> Back up vault` validated first) and clean removal (`Trash / Move to Bin`) keeping user vault data intact.
3. Preserve all safety boundaries: Developer ID notarization authenticates software origin and malware scan status; it does **not** alter `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, or `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`.
