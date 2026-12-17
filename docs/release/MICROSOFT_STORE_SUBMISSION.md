# MedScale Microsoft Store (MSIX) Submission Guide

- **Status:** `PREPARED_NOT_SUBMITTED` (`store_published: false`, `RELEASE_READY=false`)
- **Primary tracking issue:** [#507](https://github.com/AbdulazizShehri/MedScale/issues/507)
- **Zero-cost basis:** Microsoft eliminated the individual developer registration fee for Microsoft Store apps. Store-distributed MSIX packages are countersigned by Microsoft at $0 cost, satisfying Windows SmartScreen and Windows 11 Smart App Control without buying a commercial EV/OV certificate.

---

## 1. Engineering Preparation Completed

| Deliverable | Path / Evidence | Status |
| --- | --- | --- |
| Manifest template | [`packaging/windows-msix/AppxManifest.template.xml`](../../packaging/windows-msix/AppxManifest.template.xml) | Ready (`BackgroundColor="#080808"`, `rescap:runFullTrust`, `Windows.Desktop` `10.0.19041.0`–`10.0.26100.0`) |
| Store visual tiles | [`packaging/windows-msix/assets/`](../../packaging/windows-msix/assets/) | Ready (`StoreLogo.png` 50x50, `Square44x44Logo.png` 44x44, `Square150x150Logo.png` 150x150, `Wide310x150Logo.png` 310x150) |
| Offline staging & pack CLI | [`scripts/prepare_msix_layout.py`](../../scripts/prepare_msix_layout.py) | Ready (default `--icons-dir`, Windows SDK `MakeAppx.exe` auto-discovery, input/XML validation) |
| Unsigned `v0.1.0-beta.1` pack proof | `MedScale_0.1.0.0_x64.msix` (`23,506,205` B, SHA-256 `d34e13e8b968693a4226bc2c99639c27fdaf00b92a774b463468526b913c4d82` from published `MedScale_0.1.0_x64-portable.zip` `MedScale.exe`) | Verified locally (`signed: false`, `store_published: false`) |
| Unsigned `v0.1.0` RC pack proof | `MedScale_0.1.65535.0_x64.msix` (`24,107,304` B, SHA-256 `3aeadcba67beeda19506e63d0317c8bc15f4e6a5540ea6271fe9ffa7273ab1b0` from qualified `b40bb743` run `49572114467` `MedScale.exe` `76,876,288` B SHA-256 `eb3c7d54cfa3d0c17f8580226a28b33fca94baec58aa551dbf3f7b3be0fe5748`) | Verified locally (`signed: false`, `store_published: false`, monotonic quad `0.1.65535.0`) |
| Ephemeral runner package-identity CI | [`.github/workflows/windows-msix-qualification.yml`](../../.github/workflows/windows-msix-qualification.yml) & [`scripts/qualify_msix_package_identity.ps1`](../../scripts/qualify_msix_package_identity.ps1) | Ready (disposable runner test using throwaway self-signed cert; never uploads signed `.msix` or runs locally) |

---

## 2. Exact `runFullTrust` Restricted Capability Justification

Microsoft Partner Center reviews require explicit written justification for `rescap:runFullTrust` (Desktop Bridge full-trust execution). Provide this exact statement during submission:

> MedScale is a Rust + Tauri 2 local-first desktop application (`MedScale.exe`) that executes local CPU machine-learning inference (Whisper speech transcription, Pure-Rust NER/de-identification), manages user-selected SQLCipher AES-256 encrypted local workspace vaults via embedded `rusqlite`/`SQLCipher`, binds only to user-initiated local loopback/stdio helpers, and embeds Microsoft Edge WebView2 configured with non-persistent / private profile controls and default-denied background networking. It requires `Windows.FullTrustApplication` + `rescap:runFullTrust` as a Win32 Desktop Bridge application because native Tauri 2 + SQLCipher + Win32 crash-dump/memory zeroization APIs operate outside the legacy UWP AppContainer sandbox.

---

## 3. Windows App Container / VFS Storage Contract Note

- Direct NSIS / portable builds store user data in `%LOCALAPPDATA%\org.medscale.desktop.preview`.
- Inside an MSIX packaged app identity (`Windows 10/11`), writes under `%LOCALAPPDATA%` are virtualized cleanly by Windows into `%LOCALAPPDATA%\Packages\<PackageFamilyName>\LocalCache\Local\org.medscale.desktop.preview` while existing NSIS installs remain untouched (`org.medscale.desktop.preview` folder layout and SQLCipher sealed vault format stay identical).
- Backup/restore (`Settings -> Back up vault`) produces portable verified `.tar`/sealed archive exports so users can migrate cleanly between direct NSIS and Store MSIX installations.

---

## 4. Founder Steps in Microsoft Partner Center

1. **Enroll / sign in (free individual developer account):** Register at <https://partner.microsoft.com/dashboard> using founder Microsoft account + MFA.
2. **Reserve app name & inspect exact identity attributes:**
   - Reserve `MedScale`.
   - Copy the Partner Center-assigned **Package/Identity/Name** (e.g., `<PublisherPrefix>.MedScale`) and **Package/Identity/Publisher** (`CN=...` GUID assigned by Partner Center). Never guess either field.
3. **Stage and pack the exact Partner Center MSIX (`0.1.65535.0` once `v0.1.0` is published, or `0.1.0.0` for `v0.1.0-beta.1`):**
   ```powershell
   Expand-Archive MedScale_0.1.0_x64-portable.zip -DestinationPath .\msix-input
   python scripts/prepare_msix_layout.py `
     --exe .\msix-input\MedScale.exe `
     --out-dir .\msix-partner-stage\layout `
     --version 0.1.65535.0 `
     --arch x64 `
     --identity-name "<PARTNER_CENTER_IDENTITY_NAME>" `
     --publisher "<PARTNER_CENTER_PUBLISHER_CN>" `
     --publisher-display "<PARTNER_CENTER_DISPLAY_NAME>" `
     --pack
   ```
4. **Complete Store declarations truthfully (mandatory boundaries):**
   - **Privacy Policy URL:** `https://medscale.si/security/` (and `https://medscale.si/download/` — note: MedScale is local-first with zero telemetry/account collection and no unsolicited network connections).
   - **Medical / Clinical Disclaimer:** Explicitly state that `MedScale` (`v0.1.0-beta.1` live / `v0.1.0` candidate) is for synthetic workspaces and opted-in licensed non-patient audio only; **it is not a medical device, is not clinically validated, and is not authorized for real patient records (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`)**.
   - **Screenshot assets:** Use verified dark/light `1440×900` desktop screenshots from [`web/public/shots/`](../../web/public/shots/) or the `release-candidate.yml` `installed-journey-windows/screens/` captures (`0` placeholder claims).
5. **Submit unsigned MSIX for Microsoft certification & countersigning:**
   - Microsoft Store certifies the `.msix`, countersigns it with Microsoft's Store certificate, and distributes it cleanly to Windows 11 Smart App Control systems.
   - Only **after** the Store listing is certified and published (and independently tested on a clean Windows 11 machine with Smart App Control active), add a Store badge link on `medscale.si/download/`.
