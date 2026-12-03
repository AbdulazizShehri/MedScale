# MedScale Clinical & Privacy Ecosystem (Python `v0.1.0`)

An optional, **offline-capable** MedScale Python package containing the full
eligible Apache-2.0 source port of the OpenMed v4.0.0 Python package tree under
both `medscale_clinical` and its compatibility alias namespace `medscale`.

## Included capabilities

- Full clinical NLP, assertion/ConText, entity extraction, de-identification,
  i18n calendars, RTL rendering, disclosure risk (`k`-anonymity/`l`-diversity/DP),
  compliance (Safe Harbor, Part 11, ISO-27701, DSAR), multimodal/DICOM helpers,
  FHIR/HL7v2/C-CDA/X12/OMOP interop, agent governance, MCP policy, evaluation, and
  clinical evidence validators (`v0.1.0`, zero mandatory runtime dependencies).
- Supervised stdio entrypoint (`python -m medscale_clinical.worker_stdio`)
  used optionally by `medscale-core::python_bridge` under `compute_supervisor`
  with cleared environment and bounded I/O (zero `pyo3` FFI).
- Quarantined copyleft/non-OSI bridges (`medcat` Elastic-2.0, `sdcmicro` GPL-2.0,
  and `extract-msg` GPL-3.0) fail closed with `QuarantinedBridgeError` (`BLOCKED_EXTERNAL_RIGHTS`).

See [UPSTREAM.md](UPSTREAM.md) and the preserved upstream [LICENSE](third_party/openmed/LICENSE)
and [NOTICE](third_party/openmed/NOTICE).

## Additional audit and safety validators (preserved curated layer)

A second, source-pinned port contributes 26 further modules including guarded
clinical-decision-support envelopes, explicit uncertainty disclosures,
NLI abstention/batching/premise guards, empty-evidence and omission gates for
summaries, SDOH prohibited-use labels, lab reference-range provenance and
human-review state transitions. See [FEATURE_PARITY_V2.md](FEATURE_PARITY_V2.md)
for the exact file inventory, excluded whole-stack tests and implementation
limits. Neither tranche is activated inside MedScale Desktop or Rust Core.

## Installation and tests

From this directory in an isolated Python 3.11+ virtual environment:

```bash
python -m pip install -e ".[test]"
python -m pytest tests -q
```

There is no runtime dependency on an upstream OpenMed package, a hosted API,
or model weights. The optional test dependencies are development-only. (The
historical `scripts/vendor_openmed_*.py` import scripts were retired after
repository unification; see `UPSTREAM.md` and `docs/identity/PROVENANCE_AND_ATTRIBUTION.md`.)

## Safety and integration status

These validators are assistive review primitives, **not** autonomous clinical
reasoning, approved diagnosis, or treatment advice. Numeric checks require
already-paired structured values; citation checks require supplied sources and
coordinates. They do not establish semantic entailment or clinical safety.

This optional Python package is **not yet wired into MedScale's Rust authority
plane, native desktop workflow, or FHIR clinical decision pathway**. Use only
synthetic test data until separate clinical, security, and platform gates pass.
