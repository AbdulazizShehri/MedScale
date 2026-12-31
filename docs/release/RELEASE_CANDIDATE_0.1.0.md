# MedScale 0.1.0 Release Candidate

**Status: PUBLISHED IMMUTABLE RELEASE [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) (Release ID `471725312`, `immutable: true`, `35` assets) built at `b40bb743b6aa1016a1df1bdc4b2556ddfe389285` (RC run [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467), attempt 3, `16/16` green, `34/34` `SHA256SUMS` + SLSA [`attestations/81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707) verified, ClamAV `1.5.5` `0/34` infected). Approved by unedited founder comment [#566#issuecomment-7810126928](https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-7810126928).**

- **Target release tag:** `v0.1.0`
- **Qualified build source commit:** `b40bb743b6aa1016a1df1bdc4b2556ddfe389285` (subsequent documentation-only commits modify zero binary, Rust crate, desktop, CLI, packaging, or website bundle files, preserving `49572114467` qualification).
- **Release candidate run:** [`49572114467`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49572114467) (**16/16** jobs passed across Stage-1 builds, all 4 Stage-2 installed-package journeys — Windows x64, Ubuntu 22.04 `.deb`, macOS ARM64 DMG, macOS Intel DMG — and Stage-3 assemble, ClamAV `1.5.5` `0/34` infected, `SHA256SUMS` `878bffd43b5087e46e4f68f0f84d5c89d6cfbbc09facfed224b6962b0c29a9f8`, SLSA v1 [`attestations/81747707`](https://github.com/AbdulazizShehri/MedScale/attestations/81747707) `34/34` verified). Prior baseline RC `49306528918` (`e8cae30a`) and superseded earlier draft `47714486421` (`03526a25`) are replaced for `v0.1.0` publication.
- **Preserved Immutable Beta Fallback:** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (ID `464747000`, `35` assets, `immutable: true`) remains permanently preserved as a fallback release alongside published [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0).
- **Safety & Clinical Boundaries (Preserved):**
  - `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
  - `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
  - `RELEASE_READY=false`
  - `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN` (see [WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md](../qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md))
  - Synthetic workspaces and opted-in, licensed non-patient speech only. Patient records and live clinical deployment are not authorized.
- **Signing & Store Policy (Preserved):** Windows installers/portable ZIPs, Linux packages, and all 5 CLI targets (including macOS `aarch64` & `x86_64` CLI archives; Apple's ARM64 linker adds a minimal ad-hoc linker header without Developer ID or notarization) are **`unsigned`**, and macOS DMGs are **`ad-hoc` signed / not notarized**. Zero-cost Microsoft Store MSIX ([#507](https://github.com/AbdulazizShehri/MedScale/issues/507)) and SignPath Foundation packets remain prepared and founder-gated ([SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md), [MICROSOFT_STORE_SUBMISSION.md](MICROSOFT_STORE_SUBMISSION.md), [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)).

## Completed Publication & Website Activation

1. Validated all 13 `64`-hex digests via [`scripts/verify_approval_packet.py`](../../scripts/verify_approval_packet.py) (`verified_platforms=13`) and posted unedited founder approval [#566#issuecomment-7810126928](https://github.com/AbdulazizShehri/MedScale/issues/566#issuecomment-7810126928).
2. Published immutable [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) (`471725312`, `immutable: true`, `35` assets, `target_commitish: b40bb743b6aa1016a1df1bdc4b2556ddfe389285`) while preserving immutable `v0.1.0-beta.1` (`464747000`).
3. Activated `v0.1.0` in `web/` via `activate-release.mjs --apply` & `verify-release.mjs`, verified all `13` live release downloads, and deployed `https://medscale.si`.
