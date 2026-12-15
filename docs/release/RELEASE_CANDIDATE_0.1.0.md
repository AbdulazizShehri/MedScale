# MedScale 0.1.0 Release Candidate

**Status: Prior `0.1.0` candidate qualified at `e8cae30a128a625929e12f844bff64ecc3e57419` (RC run [`49306528918`](https://github.com/AbdulazizShehri/MedScale/actions/runs/49306528918), 15/15 green, `34/34` SHA-256 + SLSA verified, ClamAV `0` infected). Staged earlier draft (`471725312`, built from superseded commit `03526a25d93506eb38c52823ee1cf19bb59cbb9e` / run [`47714486421`](https://github.com/AbdulazizShehri/MedScale/actions/runs/47714486421)) remains unpublished. Final release publication requires explicit founder approval in [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) bound to the exact final merged `main` commit and fresh RC run.**

- **Target release tag:** `v0.1.0`
- **Most recent completed RC run on `main`:** `e8cae30a128a625929e12f844bff64ecc3e57419` / run `49306528918` (**15/15** jobs passed; `34/34` SHA-256 digests + SLSA v1 attestations verified; ClamAV `0` infected across `34` files). A fresh non-publishing `release-candidate.yml` run will supersede `49306528918` once `feat/v0.1.0-blocker-resolution` merges to `main`.
- **Preserved Immutable Beta Release:** [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) (ID `464747000`, `35` assets, `immutable: true`) remains untouched and live on [`https://medscale.si/download/`](https://medscale.si/download/) until explicit founder authorization activates `v0.1.0`.
- **Safety & Clinical Boundaries (Preserved):**
  - `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`
  - `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`
  - `RELEASE_READY=false`
  - `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN` (see [WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md](../qualification/WEBVIEW_PRIVACY_QUALIFICATION_EVIDENCE.md))
  - Synthetic workspaces and opted-in, licensed non-patient speech only. Patient records and live clinical deployment are not authorized.
- **Signing & Store Policy (Preserved):** Windows, Linux, and CLI artifacts remain **unsigned** and macOS DMGs remain **ad-hoc signed / not notarized**. Zero-cost Microsoft Store MSIX ([#507](https://github.com/AbdulazizShehri/MedScale/issues/507)) and SignPath Foundation packets remain prepared and founder-gated ([SIGNPATH_APPLICATION_PACKET.md](SIGNPATH_APPLICATION_PACKET.md), [MICROSOFT_STORE_SUBMISSION.md](MICROSOFT_STORE_SUBMISSION.md), [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md)).

## Release Candidate Qualification Sequence

1. Merge qualified engineering PRs into `main`, deploy/verify bilingual EN/AR site compatibility (`medscale.si` keeps `v0.1.0-beta.1` live until founder sign-off).
2. Run `.github/workflows/release-candidate.yml` (`version=0.1.0`) from the exact merged `main` commit and verify `SHA256SUMS`, `gh attestation verify` SLSA v1 provenance (`34/34`), ClamAV `0` infected, strict identity audit (`unnecessary_inherited_branding: 0`), and installed-journey qualification across Windows, macOS (arm64 & Intel), and Linux `.deb`.
3. Validate `npm --prefix web run activate-release -- ...` in **dry-run mode only** bound to [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) without modifying `v0.1.0-beta.1` or live `medscale.si`.
4. Refresh Approval Issue [#566](https://github.com/AbdulazizShehri/MedScale/issues/566) with the exact final merged `main` commit, new RC workflow run ID, updated 34-artifact checksums, SLSA attestations, and unsigned/ad-hoc disclosures for founder decision (do not reuse superseded `03526a25` / `47714486421` hashes).
