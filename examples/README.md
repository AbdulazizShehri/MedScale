# MedScale Examples

Runnable, synthetic-only starter recipes for exploring **MedScale v0.1.0** without real patient data, cloud credentials, or paid APIs.

> **Research & Engineering Notice:** MedScale is an open-source healthcare AI workspace and developer toolkit, not a certified medical device. All fixtures in this directory are synthetic and non-identifying by construction. Do **not** run these examples with real patient records (PHI).

## Available Examples

| Example | What it demonstrates | Requirements |
|---|---|---|
| [`synthetic-fhir-workspace/`](synthetic-fhir-workspace/README.md) | Clean first-run CLI checks (`status`, `capabilities`, `packs card --model medscale/...`), zero-dependency Python `medscale_clinical` de-identification & catalog search, and an importable synthetic FHIR R4 bundle | `medscale` CLI `0.1.0` and/or Python 3.11+ |

## Related Documentation

- [Downloads & Checksums](https://medscale.si/download/)
- [First-Run Guide](../docs/BETA_FIRST_RUN.md)
- [Contributing Guide](../CONTRIBUTING.md)
- [Support & Community Discussions](../SUPPORT.md)
