# MedScale Windows MSIX Distribution Preparation (Non-Publishing)

This directory contains the offline preparation template and documentation for packaging MedScale Desktop as a Windows MSIX Desktop Bridge package.

## Status & Governance Boundaries

- **Distribution status:** `PREPARED_NOT_PUBLISHED` (`RELEASE_READY=false`).
- **Signing status:** `UNSIGNED_OR_ADHOC` until SignPath Foundation / Microsoft Partner Center enrollment is approved by the founder.
- **Clinical scope:** Synthetic workspaces and user-approved licensed nonpatient audio only (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`).
- **Store publication:** No Microsoft Partner Center ID, publisher subject, or Store submission is active in this repository. All identity fields in `AppxManifest.template.xml` remain explicit placeholders (`__MSIX_*__`) unless supplied explicitly during local layout staging.

## Offline Layout Staging

Official Store brand assets (`StoreLogo.png` 50x50, `Square44x44Logo.png` 44x44, `Square150x150Logo.png` 150x150, `Wide310x150Logo.png` 310x150) are checked in under `packaging/windows-msix/assets/` and used by default when `--icons-dir` is omitted.

Stage a deterministic MSIX layout from a built MedScale Desktop executable (either a local Tauri build or `MedScale.exe` extracted from `MedScale_0.1.0_x64-portable.zip`):

```powershell
python scripts/prepare_msix_layout.py `
  --exe <path-to>\MedScale.exe `
  --out-dir target/msix-layout `
  --version 0.1.0-beta.1 `
  --arch x64
```

To also pack an unsigned `.msix` using the Windows 10/11 SDK (`MakeAppx.exe` is auto-discovered from `PATH` or installed `Windows Kits\10\bin\*\<arch>\makeappx.exe`), pass `--pack`. `--out-dir` must not contain stale files from a prior run, and `--pack` rejects square placeholder artwork for `Wide310x150Logo.png`.

- **Local unsigned verification (`main@3341ddb9` candidate):** Packed `MedScale_0.1.0.0_x64.msix` (`23,506,205` bytes, SHA-256 `d34e13e8b968693a4226bc2c99639c27fdaf00b92a774b463468526b913c4d82`) from `MedScale_0.1.0_x64-portable.zip`'s `MedScale.exe` (`2b515d62...`) using Windows SDK `10.0.26100.0` `MakeAppx.exe`. Any `.msix` built locally remains unsigned and offline (`signed: false`, `store_published: false`) until submitted via founder-owned Microsoft Store Partner Center onboarding or signed under an approved certificate/SignPath policy.
- **Ephemeral runner package-identity CI & Store submission packet:** Disposable GitHub Actions workflow [`.github/workflows/windows-msix-qualification.yml`](../../.github/workflows/windows-msix-qualification.yml) (`scripts/qualify_msix_package_identity.ps1`) tests MSIX install/launch/WebView2/zero-remote-TCP/uninstall using a temporary runner-only certificate (refuses to run outside `GITHUB_ACTIONS=true` and never uploads signed binaries). Full Partner Center submission steps and `runFullTrust` justification are documented in [`docs/release/MICROSOFT_STORE_SUBMISSION.md`](../../docs/release/MICROSOFT_STORE_SUBMISSION.md).
