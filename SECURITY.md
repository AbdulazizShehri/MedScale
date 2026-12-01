# Security Policy

## Scope and support status

MedScale `0.1.0-beta.1` is a **public unsigned engineering beta** (Windows/Linux/CLI binaries are unsigned; macOS DMGs are ad-hoc signed and not notarized). It runs on synthetic workspaces and on lawfully sourced **non-patient** recordings a user deliberately chooses. It is not authorized for real patient data, clinical decisions or production deployment. Current gates: `RELEASE_READY = false`, `REAL_PHI_AUTHORIZATION = NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION = OPEN` ([external gates](docs/qualification/EXTERNAL_GATES.md)). Known risks are in the [Beta readiness report](docs/beta/BETA_READINESS.md). Open-source availability is not a warranty, a vulnerability-free claim or a commitment to support any particular release.

There are no clinical or production deployment versions. We triage security reports against `main`, the published [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1) immutable release (`3341ddb9f9d0ce15d6cee1326dd3ad2dabd8105d`), and ongoing qualification builds.

## Report vulnerabilities privately

**Never disclose an exploitable vulnerability, credentials or patient information in a public Issue, Pull Request, Discussion or screenshot.**

Use GitHub's **[Report a vulnerability](https://github.com/AbdulazizShehri/MedScale/security/advisories/new)** private reporting path. If GitHub does not offer that control to you, avoid publishing exploit details; ask a maintainer for an appropriate private reporting channel without disclosing the vulnerability in the public request.

Please include, where safe: affected commit/version, operating system, impact, a minimal reproduction with **synthetic data only**, relevant redacted logs and any mitigations. Do not test against real patients or systems you do not own or have permission to assess.

Maintainers will triage privately, seek a reproducible fix, run regression/security tests and coordinate disclosure where appropriate. No fixed response or remediation SLA is promised.

## Sensitive data and supply chain

- Do not commit secret values, real PHI, private keys or proprietary partner records.
- Preserve original `LICENSE`/`NOTICE` records, third-party attributions, SBOM evidence and source pinning.
- Prefer smallest-possible security patches; do not hide residual risk or invent clinical/regulatory certification.
- Do not treat a passed CI run or unsigned installer as production release authorization.

See [the external release and privacy gates](docs/qualification/EXTERNAL_GATES.md) and [contribution policy](CONTRIBUTING.md).
