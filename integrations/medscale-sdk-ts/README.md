# `@medscale/sdk` (`0.1.0`)

Zero-dependency TypeScript client for MedScale local REST and clinical governance services (`medscale serve`).

## Install

```bash
npm install @medscale/sdk
```

## Clinical & Data Boundary Disclaimer

- **Non-diagnostic & not cleared:** `@medscale/sdk` provides assistive review and local workflow utilities. It is **not** cleared or approved as a medical device, does not perform autonomous clinical decisions, and requires qualified human review for any clinical output.
- **Synthetic / authorized scope:** Default qualification tracks use synthetic or authorized non-identifiable data only.
- **Catalog truth:** `describeCatalogModel` and `qualifyCatalogEntry` report deterministic catalog posture (`cataloged`, `downloadable_opt_in`, `runtime_compatible`, `entity_f1_benchmarked`, `clinically_evaluated`) and preserve immutable upstream provenance without claiming unverified execution or original weight authorship.

## License & Provenance

Licensed under Apache-2.0 (see `LICENSE`, `NOTICE`, and `UPSTREAM.md`).
