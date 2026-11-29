# MedScale Local Performance Benchmarks & Runtime Telemetry

Measured on `Windows-11-10.0.26300-SP0` (`AMD64`, Python `3.14.7`) against the release-mode native binary `medscale.exe` (`79,607,808` bytes, zero Python runtime dependency) and MedScale's zero-dependency Python stdlib clinical package (`medscale_clinical`), alongside the 7 real OpenMed weight executions recorded during Wave C qualification. All benchmarks use synthetic clinical notes and synthetic DICOM payloads; `weights_retained_on_disk` is `false` (zero patient PHI and zero retained third-party weight blobs on disk).

> **Note:** OpenMed upstream v4.0.0 Python package imports were not directly runnable in a bare Python 3.14 environment (`ModuleNotFoundError: No module named 'faker'`), whereas MedScale's pure-Python `medscale_clinical` stdlib modules and standalone native `medscale.exe` run with zero external Python dependencies.

---

## 1. CLI, Service & Batch Benchmarks (Measured `2026-11-29T03:57:23Z`)

Source harness: local Python runner against `medscale.exe` (`release` profile) and `medscale_clinical.clinical.{sections, context, sig_parser}`.

| Workload | Iterations (`n`) | Min (ms) | Median / p50 (ms) | Mean (ms) | p95 (ms) | Max (ms) | Throughput / Memory |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Cold startup: `medscale.exe --version` | 15 | 14.342 | 17.631 | 18.364 | 22.625 | 24.289 | ~29.5x faster p50 vs stdlib Python import |
| Cold startup: Python stdlib `medscale_clinical` import | 10 | 387.316 | 519.840 | 509.930 | 595.638 | 609.018 | — |
| Warm pure-Python stdlib NLP (`detect_sections` + `assert_context` + `parse_sig`) | 250 | 5.768 | 7.788 | 8.890 | 13.429 | 80.742 | — |
| Native CLI batch de-identification (`medscale batch --policy saudi_pdpl --max-lines 500`, 500 synthetic bilingual notes) | 5 | 51.324 | 63.390 | 68.362 | 73.434 | 99.160 | **7,887.7 docs/sec** (median 500-note batch) |
| Warm loopback `medscale serve` `POST /pii/deidentify` (`saudi_pdpl`, `rtl_isolate: true`, Bearer auth) | 150 | 1.282 | 15.969 | 13.145 | 18.162 | 24.587 | **75.7 req/sec** (short-lived HTTP connections) |
| Warm loopback `medscale serve` `POST /v1/clinical/analyze` (`specialty: "pathology"`, Bearer auth) | 150 | 1.114 | 16.115 | 13.269 | 17.456 | 25.372 | **74.9 req/sec** (short-lived HTTP connections) |
| Warm loopback `medscale serve` `POST /v1/workflows/preflight` (governed workflow snapshot, Bearer auth) | 150 | 0.796 | 13.803 | 9.730 | 17.364 | 21.982 | **101.9 req/sec** (short-lived HTTP connections) |
| Cold single-shot CLI `medscale dicom deidentify --json` (synthetic PS3.15 explicit-VR DICOM) | 8 | 19.751 | 22.989 | 25.259 | 25.471 | 41.949 | — |

- **Live `medscale serve` Process Memory (`WorkingSet64`) after 450 authenticated HTTP requests:** **`11.65 MB`** (measured while serving request #451 before clean exit).
- **Zero Retainment:** Temporary `synth_500.jsonl` and synthetic `.dcm` files were removed immediately after measurement; `weights_retained_on_disk: false`.

---

## 2. Real OpenMed Weight Execution Evidence (Wave C, Candle `safetensors` on CPU)

Recorded in [`evidence/103-local-model-catalog/wave_c_real_execution_7_models.json`](../../evidence/103-local-model-catalog/wave_c_real_execution_7_models.json). Each model (`xlm-roberta`, `apache-2.0`, 512-token window) was downloaded verbatim, verified by SHA-256 (`config.json`, `tokenizer.json`, `model.safetensors`), executed locally on synthetic clinical text via Candle CPU runtime (since Metal is macOS-only), and purged (`verified_and_purged: true`, zero weights retained in the repository):

| Hugging Face Repository ID | Revision (short) | Runtime / Device | `prepare_ms` | `warm_run_ms` | Wall Total (s) | Purged |
| --- | --- | --- | ---: | ---: | ---: | --- |
| `OpenMed/OpenMed-NER-AnatomyDetect-BigMed-278M` | `8917a1ce` | `candle_safetensors` / CPU | 11,362 | 58 | 19.36 | `true` |
| `OpenMed/OpenMed-NER-BloodCancerDetect-BigMed-278M` | `a104c72d` | `candle_safetensors` / CPU | 9,974 | 53 | 15.55 | `true` |
| `OpenMed/OpenMed-NER-ChemicalDetect-BigMed-278M` | `7ef77639` | `candle_safetensors` / CPU | 10,209 | 51 | 15.75 | `true` |
| `OpenMed/OpenMed-NER-DiseaseDetect-BigMed-278M` | `9ec5ad37` | `candle_safetensors` / CPU | 9,565 | 58 | 14.88 | `true` |
| `OpenMed/OpenMed-NER-OncologyDetect-BigMed-278M` | `a9e64ea4` | `candle_safetensors` / CPU | 8,652 | 50 | 14.01 | `true` |
| `OpenMed/OpenMed-NER-PathologyDetect-BigMed-278M` | `df94043f` | `candle_safetensors` / CPU | 9,836 | 52 | 15.06 | `true` |
| `OpenMed/OpenMed-NER-PharmaDetect-BigMed-278M` | `62c23bae` | `candle_safetensors` / CPU | 9,690 | 50 | 16.08 | `true` |

Warm CPU forward-pass inference latency across all seven 278M-parameter (`554,934,846`-byte `model.safetensors`) XLM-RoBERTa models ranged from **`50 ms` to `58 ms`**.

---

## 3. Reproducibility & Non-Claim Disclosure

- Benchmarks measure local engineering performance and resource bounds on synthetic inputs only; they do not represent clinical accuracy, population generalization, or production deployment qualification.
- Governance flags remain unchanged: `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`.
