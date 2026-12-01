# MedScale Windows MSIX Distribution Preparation (Non-Publishing)

This directory contains the offline preparation template and documentation for packaging MedScale Desktop as a Windows MSIX Desktop Bridge package.

## Status & Governance Boundaries

- **Distribution status:** `PREPARED_NOT_PUBLISHED` (`RELEASE_READY=false`).
- **Signing status:** `UNSIGNED_OR_ADHOC` until SignPath Foundation / Microsoft Partner Center enrollment is approved by the founder.
- **Clinical scope:** Synthetic workspaces and user-approved licensed nonpatient audio only (`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`).
- **Store publication:** No Microsoft Partner Center ID, publisher subject, or Store submission is active in this repository. All identity fields in `AppxManifest.template.xml` remain explicit placeholders (`__MSIX_*__`) unless supplied explicitly during local layout staging.

## Offline Layout Staging

Stage a deterministic MSIX layout from a locally built desktop executable (Tauri builds `apps/desktop-tauri/src-tauri/target/release/medscale-desktop-tauri.exe`):

```powershell
python scripts/prepare_msix_layout.py `
  --exe apps/desktop-tauri/src-tauri/target/release/medscale-desktop-tauri.exe `
  --icons-dir apps/desktop-tauri/src-tauri/icons `
  --out-dir target/msix-layout `
  --version 0.1.0-beta.1 `
  --arch x64
```

To also pack an unsigned `.msix` using the Windows 10/11 SDK (`MakeAppx.exe`), supply Store-proportioned PNG assets (`StoreLogo.png` 50x50, `Square44x44Logo.png` 44x44, `Square150x150Logo.png` 150x150, `Wide310x150Logo.png` 310x150) in `--icons-dir` and pass `--pack`. `--out-dir` must not contain stale files from a prior run, and `--pack` rejects square placeholder artwork for `Wide310x150Logo.png`. Any `.msix` built locally remains unsigned until signed under a founder-approved certificate or SignPath policy.
