# Zero-cost distribution of the MedScale beta

**Founder decision (2026-11-12):** MedScale is distributed like a conventional desktop app, through the website and GitHub Releases, **without** buying a Windows code-signing certificate or an Apple Developer Program membership. Paid signing is optional and is not a prerequisite for the unsigned engineering beta.

This page explains what that means for people who install it, what still has to be true before any release is published, and what zero-cost signing or store channels exist.

**Unchanged:** `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`. Clinical use is not authorized. The public beta is for synthetic workspaces and licensed non-patient audio only; real patient data is not authorized.

## 1. Release blockers, reclassified

| Class | Items | Blocks an unsigned public beta? |
|---|---|---|
| **Engineering failures** | None open on `main`. Every PR merged only after its exact head passed CI | Yes, whenever one appears |
| **Security and privacy qualification** | Installed-package E2E per platform; checksums, SBOM and provenance per artifact; dependency, vulnerability and malware scans; verified uninstall and data-retention behaviour; a safe update path; the sample workspace refusing accidental real-data import | **Yes.** These are free and required (section 4) |
| **Optional paid platform signing** | Windows Authenticode certificate; Apple Developer ID and notarization | **No.** The founder has declined them. Builds are published as unsigned and labelled so |
| **Platform installation warnings** | SmartScreen and Smart App Control (Windows); Gatekeeper (macOS) | No, but every download must explain them honestly (section 2) |
| **Founder approval of exact artifacts** | One approval per release, naming each file and its SHA-256 | **Yes.** Nothing is published without it |

An unsigned build is never described as signed, notarized or trusted by the operating system. The macOS build's ad-hoc signature is not Developer ID trust and does not pass notarization.

## 2. What people will see, by platform

### Windows

- **SmartScreen.** A downloaded unsigned installer shows *"Windows protected your PC"*. Choose **More info**, check the publisher reads *Unknown publisher* and the file name matches, then choose **Run anyway**. Do this only after checking the SHA-256 on the download page.
- **Smart App Control.** On Windows 11 PCs with Smart App Control **on**, unsigned apps without established reputation are **blocked**, and there is no per-app exception. MedScale won't run on those PCs until it is signed (or distributed through Microsoft Store MSIX signing). We never recommend turning Smart App Control off.
- **Microsoft Defender** scans the installer as usual. Never disable it.
- The installer is **per-user** (`%LOCALAPPDATA%`): no administrator rights. It creates a Start menu shortcut and an uninstaller in *Settings → Apps*. Uninstalling keeps your data in `%LOCALAPPDATA%\org.medscale.desktop.preview` (verified by the Windows lifecycle journey).
- The app needs the Microsoft Edge WebView2 Runtime, which Windows 10 and 11 normally include. The installer does not download it.

### macOS

- The app is **ad-hoc signed and not notarized**. The first time you open it, macOS says it can't verify that MedScale is free of malware.
- To open it: choose **Done**, open **System Settings → Privacy & Security**, find the message about MedScale, and choose **Open Anyway**. You only need to do this once per installed version. On macOS 15 and later, right-click → Open no longer bypasses this.
- Install by dragging **MedScale** into **Applications** from the DMG. To uninstall, move it to the Bin. Your data stays in `~/Library/Application Support/org.medscale.desktop.preview` until you delete it.
- Never disable Gatekeeper for the whole Mac (`spctl --master-disable`). Approving this one app is enough.

### Linux

- Linux **arm64** builds need an ARMv8.2-A CPU with the FP16 extension (for example Raspberry Pi 5, AWS Graviton2 or newer). Older arm64 CPUs such as the Raspberry Pi 4's aren't supported.
- `.deb` packages are installed with `sudo apt install ./MedScale_<version>_amd64.deb` and removed with `sudo apt remove medscale`. Your data stays in `~/.local/share/org.medscale.desktop.preview`.
- AppImages aren't signed. Check the SHA-256, `chmod +x` the file, and run it.
- There's no package repository yet, so updates are manual: download the new package and install it over the old one.

### CLI

- Standalone archives for Windows x64, macOS (Apple Silicon and Intel) and Linux (x64 and arm64), each with `SHA256SUMS`, licenses and an SBOM. Both the standalone CLI binaries and Desktop installers embed the 74 governed clinical skill specifications read-only offline with zero network calls, while local model weights remain opt-in external downloads. They're unsigned, so the same SmartScreen and Gatekeeper behaviour applies to the binary.

## 3. Updates

The app has **no automatic updater**. *Help → Check for updates* runs only when the user clicks it, queries `api.github.com` over HTTPS with redirects refused, and reports whether a newer release exists. It never downloads or installs anything. An unsigned update channel can't be authenticated independently of the download host, so automatic updates stay off until releases are signed, with an update key held apart from the build.

Rollback means installing the previous version's package. Vault metadata carries a schema version, and Core reports an unsupported schema rather than rewriting it. Back up the vault (Settings → Back up vault) before installing a different version.

## 4. What every release candidate must include

Each item below is free, and none needs a paid service.

| Requirement | How |
|---|---|
| Pinned source | One workflow run builds every artifact from one commit SHA, recorded in each manifest |
| Checksums | `SHA256SUMS` for every artifact, and per-file sums inside each archive |
| SBOM | CycloneDX SBOM for the workspace (`scripts/generate-release-sbom.ps1`) and the desktop's dependency inventory |
| Provenance | GitHub artifact attestations (SLSA build provenance), free for public repositories. Verify with `gh attestation verify <file> --repo AbdulazizShehri/MedScale` |
| Dependency and vulnerability scanning | `cargo-deny` (advisories, bans, licenses, sources) on the workspace and on each shipped desktop graph. No advisory ignored without a founder-approved exception |
| Malware scanning | ClamAV with fresh signatures on the runner, over every artifact |
| Artifact inventory | One JSON listing every file, its size, its SHA-256 and the run that built it |
| Installed-package E2E | Install, launch, use, uninstall and data retention on clean runners per platform |
| Reproducibility | Locked dependencies and a pinned toolchain. Byte-identical rebuilds are **not** claimed |
| Public limitations | This page, linked from every download |

## 5. Free signing: SignPath Foundation (Windows)

SignPath Foundation signs open-source Windows binaries for free with a certificate issued to the Foundation, and attributes them to the project (<https://signpath.org/terms>).

| Condition | MedScale status |
|---|---|
| OSI-approved license for all components, no commercial dual licensing | MedScale is Apache-2.0. **Note:** `webpki-roots` carries `CDLA-Permissive-2.0` (root certificates data license, not OSI software-approved — confirm SignPath Foundation data-asset exception during onboarding). Fonts are OFL-1.1 |
| No proprietary components | Met. Models are opt-in external downloads, not bundled |
| Actively maintained | Met |
| **Already released in the form to be signed** | **Met (`2026-12-01`).** Immutable unsigned [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) Release (`464747000`) is published |
| Functionality described on the download page | **Met** by <https://medscale.si/download/> |
| Privacy: no unsolicited telemetry / network calls | Met by design |
| A matching uninstall for every install method | Met (NSIS per-user uninstaller) |
| MFA, author/reviewer/approver role split & code-signing policy page | Public policy staged at [docs/release/CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) (`PREPARED_NOT_ACTIVE`) and form packet at [SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md); MFA & onboarding remain **Founder-owned** during SignPath review |

**Plan if the founder chooses to apply:**
1. Verified prerequisites (`python scripts/verify_signpath_readiness.py`): unsigned `v0.1.0-beta.1` Release is published, `medscale.si/download/` is live, and [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) + [SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md) are ready.
2. Confirm GitHub/SignPath MFA, define maintainer roles, and submit the prepared packet at <https://signpath.org/apply>.
3. Upon acceptance, configure protected `SIGNPATH_*` GitHub environment secrets and add SignPath Foundation signing inside `release-candidate.yml` / release workflow with manual founder approver sign-off.
4. Activate SignPath Foundation attribution on `CODE_SIGNING_POLICY.md` once signed binaries ship.

MedScale has **not** applied, and nothing here implies SignPath approval. macOS has no equivalent free notarization path without a paid Apple Developer membership.

### Zero-Cost Signing Channel Evaluation (Windows & macOS)

| Option / Program | Platform | Cost | Status & Verdict for MedScale |
| --- | --- | --- | --- |
| **Microsoft Store Individual Account (MSIX)** | Windows | `$0` (registration fee eliminated for individual developers) | **Prepared (`#507`, `store_published: false`).** Store-distributed MSIX packages are countersigned by Microsoft, satisfying SmartScreen and Smart App Control once certified by Partner Center. |
| **SignPath Foundation Open-Source Signing** | Windows | `$0` (approved OSS projects only) | **Prepared (`PREPARED_NOT_ACTIVE`).** All public pre-application prerequisites are satisfied; `webpki-roots` (`CDLA-Permissive-2.0`) is explicitly disclosed for exception review during founder application at `https://signpath.org/apply`. |
| **Azure Trusted Signing** | Windows | Paid ($9.99+/month) | **Excluded** under the project's strict zero-cost rule (`No mandatory paid services`). |
| **Apple Developer Program Fee Waiver** | macOS | `$0` only for eligible 501(c)(3) / accredited educational / government entities | **Unavailable to individual OSS developers** (standard individual Apple Developer membership is `$99/year`). Unsigned/ad-hoc `.dmg` builds remain openly documented with SHA-256, SLSA v1 provenance (`gh attestation verify`), and Gatekeeper **Open Anyway** instructions. |

## 6. Free Windows Store evaluation: Microsoft Store Individual Account

Microsoft eliminated the individual developer registration fee for Windows apps in the Microsoft Store, and Store-distributed MSIX packages are countersigned by Microsoft (satisfying both SmartScreen and Windows 11 Smart App Control).

| Criterion | MedScale assessment |
|---|---|
| Direct GitHub Release NSIS & ZIP CLI | Active today at $0 with no third-party store approval (`unsigned` warning disclosed) |
| Microsoft Store MSIX route | Prepared offline, documented ([MICROSOFT_STORE_SUBMISSION.md](MICROSOFT_STORE_SUBMISSION.md)), and equipped with ephemeral runner package-identity CI ([`.github/workflows/windows-msix-qualification.yml`](../../.github/workflows/windows-msix-qualification.yml), `store_published: false`). Requires founder Partner Center onboarding, reserved `Identity.Name` / `CN=` publisher subject, Store health/privacy disclosures, and Microsoft countersigning before any Store publication |
| Automated Store upload | Intentionally disabled (`PREPARED_LAYOUT_ONLY`); never enabled without explicit founder Partner Center submission |
