# MedScale SignPath Code-Signing Configuration Preparation (Non-Active)

`signpath-policy.json` prepares the artifact configuration, GitHub Actions OIDC origin constraints, and SHA-256 verification gates for future SignPath OSS enrollment.

## Current State

- **Enrollment status:** `PREPARED_NOT_ACTIVE`
- **Current binary signing state:** `UNSIGNED_OR_ADHOC` (`RELEASE_READY=false`)
- **Automated publishing:** Disabled (`autoPublish: false`)

## Activation Prerequisites (Founder-Controlled)

1. Approve SignPath Foundation project onboarding for `AbdulazizShehri/MedScale` (`projectSlug: "medscale"`), guided by [docs/release/CODE_SIGNING_POLICY.md](../../docs/release/CODE_SIGNING_POLICY.md) (which stays marked `PREPARED_NOT_ACTIVE` until onboarding is approved).
2. Register the `SIGNPATH_*` organization/project/policy identifiers in GitHub repository Environments protected by founder review, and add `id-token: write` to the dedicated signing job (existing workflows run read-only `contents: read` by default).
3. Enable Authenticode / MSIX signing (signing raw `MedScale.exe` and `medscale.exe` prior to portable/CLI `.zip` archival, plus NSIS installer and optional MSIX outputs) only on explicit founder-dispatched release workflows tied to a verified `main` commit SHA and matching `SHA256SUMS`.
