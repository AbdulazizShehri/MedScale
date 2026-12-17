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

- **Note on Store-Ready vs. Offline Layout Verification:** The local `MedScale_0.1.65535.0_x64.msix` package above uses placeholder identity (`MedScale.Desktop.Preview` / `CN=PENDING_MICROSOFT_PARTNER_CENTER_SUBJECT`) with `signed: false` solely to verify MSIX layout, manifest schema, and `MakeAppx.exe` compression. It is **not** a Store-ready signed submission package. Only a package built against Partner Center's assigned `Identity.Name` and `Publisher`, tested locally with Windows App Certification Kit (`appcert.exe`) without elevation (`allowElevation` is intentionally omitted), and countersigned by Microsoft Store certification may be distributed via the Store.

## 4. Founder Account, Partner Center & Submission Checklist

1. **Enroll / sign in (Individual developer account at `$0`):** Register via [`https://storedeveloper.microsoft.com`](https://storedeveloper.microsoft.com) / [`https://partner.microsoft.com/dashboard`](https://partner.microsoft.com/dashboard) using a personal Microsoft Account + MFA and complete Microsoft's required **government photo ID + mobile selfie identity verification** before submitting any package (no fees incurred without founder authorization).
2. **Reserve app name & inspect exact identity attributes:**
   - Reserve `MedScale`.
   - Copy the Partner Center-assigned **Package/Identity/Name** (e.g., `<PublisherPrefix>.MedScale`) and **Package/Identity/Publisher** (`CN=<GUID>` assigned by Partner Center). Never guess either field.
   - Use **monotonically increasing 4-part Store versions** (e.g., `0.1.65535.0` or `0.2.0.0`) strictly higher than any earlier sideloaded/Store MSIX, and add `<Resource Language="ar-sa" />` alongside `en-us` when Arabic Store metadata is uploaded.
3. **Stage, pack, and validate with WACK:**
   ```powershell
   Expand-Archive D:\MedScale-RC-0.1.0-49572114467\files\MedScale_0.1.0_x64-portable.zip -DestinationPath .\msix-input
   python scripts/prepare_msix_layout.py `
     --exe .\msix-input\MedScale.exe `
     --out-dir .\msix-partner-stage\layout `
     --version 0.1.65535.0 `
     --arch x64 `
     --identity-name "<PARTNER_CENTER_IDENTITY_NAME>" `
     --publisher "<PARTNER_CENTER_PUBLISHER_CN>" `
     --publisher-display "<PARTNER_CENTER_DISPLAY_NAME>" `
     --pack
   # Optional local Windows App Certification Kit baseline verification before Partner Center upload:
   # "C:\Program Files (x86)\Windows Kits\10\App Certification Kit\appcert.exe" test -appxpackagepath .\msix-partner-stage\MedScale_0.1.65535.0_x64.msix -reportoutputpath .\wack-report.xml
   ```
   Confirm `AppxManifest.xml` does **not** request administrator elevation (`allowElevation` / `requireAdministrator` absent) and passes Windows 10/11 clean-install + upgrade tests over `0.1.0`.
4. **Complete Store declarations & localized metadata truthfully (mandatory boundaries):**
   - **Privacy Policy URL:** `https://medscale.si/security/` (local-first; zero telemetry, accounts, or unsolicited egress).
   - **Healthcare / Clinical-Use Declarations (EN):** *"MedScale is free, open-source (Apache-2.0) local research software for organizing synthetic health records (FHIR), browsing cited document evidence, and running opt-in local speech transcription and biomedical NLP tools. It is NOT a medical device, is NOT clinically validated, and is NOT authorized for real patient records (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`) or clinical decision-making (`CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`)."*
   - **Localized Arabic Store Description (AR):** *«MedScale برنامج بحثي مجاني ومفتوح المصدر (Apache-2.0) يعمل محليًا على جهازك لتنظيم السجلات الصحية الاصطناعية (FHIR) واستعراض الأدلة الموثقة وتشغيل نماذج الذكاء الاصطناعي المحلية اختياريًا. هذا التطبيق ليس جهازًا طبيًا، ولم يخضع للتحقق السريري، وغير مصرح به لبيانات المرضى الحقيقية أو اتخاذ القرارات السريرية.»*
   - **Screenshot assets:** Verified dark/light desktop screenshots in [`web/public/shots/`](../../web/public/shots/) and `D:\MedScale-RC-0.1.0-49572114467\qualification\installed-journey-windows\screens\` (`0` fabricated claims).
5. **Submit unsigned Partner Center-bound MSIX for Microsoft certification & countersigning:**
   - Microsoft Store certifies the `.msix`, countersigns it with Microsoft's Store certificate, and distributes it cleanly to Windows 11 Smart App Control systems.
   - Verify Store install and subsequent version upgrade on a clean Windows 11 system with **Smart App Control** enabled **before** adding any Store badge link on `medscale.si/download/`.
