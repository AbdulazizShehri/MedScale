# MedScale Local Performance Benchmarks & Execution Evidence

Measured on `Windows-11-10.0.26300-SP0` (`AMD64`, Python `3.14.7`) against the release-mode native binary `medscale.exe` (`80,713,728` bytes, zero Python runtime dependency), MedScale's zero-dependency Python stdlib package (`medscale_clinical`), and an isolated reference Python virtual environment running pinned upstream OpenMed `v4.0.0` (`commit 5b79cae5df6bc22b0fcdc799be480ee4ffc23c57`). All benchmarks use synthetic clinical notes, synthetic DICOM payloads, or temporary public Apache-2.0 / MIT model snapshots whose weights are purged immediately after verification (`weights_retained_on_disk: false`; `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`).

Raw machine-readable receipts:
- Comparative measurements: [`evidence/openmed-v4/comparative_benchmarks.json`](../../evidence/openmed-v4/comparative_benchmarks.json)
- 7-family real CPU model execution registry (`1,482` receipts): [`evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json`](../../evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json)
- 7-model `BigMed-278M` XLM-R execution: [`evidence/103-local-model-catalog/wave_c_real_execution_7_models.json`](../../evidence/103-local-model-catalog/wave_c_real_execution_7_models.json)

---

## 1. Native Rust vs. Reference Python (`2026-11-29T21:13:41Z`)

| Workload | MedScale (Native Rust / Stdlib Python) | Reference Python (`v4.0.0@5b79cae5`) | Observed Ratio / Comparison |
| --- | --- | --- | --- |
| Cold CLI / import startup (`p50`) | `35.999 ms` (`medscale.exe --version`, `n=15`, min `32.832`, p95 `42.434`) | `8,724.916 ms` (`n=8`, min `8,401.180`, p95 `9,377.225`) | **~242.4x faster** native Rust cold start (`medscale_clinical` Python stdlib `p50 = 1,646.454 ms`, ~5.3x faster than reference Python) |
| Live RAM working set (`WorkingSet64`) | `11.69 MB` (`medscale serve` after 450 authenticated HTTP Keep-Alive requests) | `158.02 MB` (Python process after idle clinical NLP + regex privacy) | **~13.5x smaller** memory footprint |
| `1,000`-note batch de-identification | `202.544 ms` median (**`4,937.2 docs/sec`**, `n=5`, min `181.607`, mean `211.255`, max `266.850`; full `medscale batch` JSONL read + parallel `std::thread::scope` redact + output) | `748.051 ms` (**`1,336.8 docs/sec`**, in-process loop without JSONL file I/O) | **~3.69x faster** end-to-end CLI pipeline |
| Warm clinical NLP (`sections` + `ConText` + `Sig`) | `1.367 ms` `p50` (**`706.7 req/sec`**, `POST /v1/clinical/analyze` over HTTP/1.1 Keep-Alive, `n=150`, p95 `1.701 ms`, max `10.749`) | `24.153 ms` `p50` (in-process Python calls, `n=200`, p95 `28.701 ms`, max `160.799`) | **~17.7x lower p50 latency** even over authenticated loopback HTTP JSON |
| Gold bilingual EN/AR privacy recall & clinical preservation | **`7/7`** secrets redacted (SSN, EN/AR MRNs, emails, phones, IP) & **`4/4`** clinical terms preserved | `5/7` secrets matched by regex layer alone (`MRN-998877` & `MRN-445511` missed without NER) | Higher deterministic recall + `clinical_protect` term shield |
| Loopback `POST /pii/deidentify` (HTTP/1.1 Keep-Alive, `n=150`) | `1.206 ms` `p50`, `1.663 ms` `p95`, max `26.630 ms`, **`719.3 req/sec`** (`saudi_pdpl`/`hipaa_safe_harbor`, Bearer auth) | — | **~9.5x throughput gain** over short-lived HTTP connections |
| Loopback `POST /v1/workflows/preflight` (Keep-Alive, `n=150`) | `0.608 ms` `p50`, `0.832 ms` `p95`, max `17.306 ms`, **`1,282.9 req/sec`** | — | Sub-millisecond governed preflight |
| Cold CLI `medscale dicom deidentify --json` (`n=8`) | `36.201 ms` `p50` (min `35.028`, mean `40.654`, max `68.269`) | — | Clean-room pure-Rust PS3.15 scrubber |

---

## 2. Same-Snapshot ONNX CPU Comparison (`ElectraMed-33M`)

Shared public checkpoint: `OpenMed/OpenMed-NER-DiseaseDetect-ElectraMed-33M-v1-onnx-android` (`revision 54c9cc119d325ddad23300a1e9108bafa9643a06`, `model.onnx` `133,100,723` bytes, `weights_retained_on_disk: false`).

### Matched-Thread & Matched-Sequence Reconfirmation (`2026-12-01T12:43:00Z`)

Reproduced on the same host via `python scripts/run_comparative_benchmarks.py --download --threads 8,1 --iters 25 --ort-python ...` (`onnxruntime 1.32.0`, `CPUExecutionProvider`, `ORT_SEQUENTIAL`, `ORT_ENABLE_ALL`, `inter_op_num_threads=1`; synthetic sample text tokenizes to `36` non-pad tokens, padded to `48` for bucketed execution and `128` for the static baseline):

| Runtime & Configuration | `prepare_ms` | `threads=8` Warm `p50` | `threads=1` Warm `p50` | Notes |
| --- | --- | --- | --- | --- |
| **MedScale Pure Rust** (`tract-onnx` + `tokenizers`, `bucket_48` end-to-end) | `1,381` (`8t`) / `1,362` (`1t`) | **`53.614 ms`** (`min 46.635`, `p95 61.865`) | **`97.020 ms`** (`min 86.932`, `p95 173.217`) | `#![deny(unsafe_code)]`, zero C++/Python FFI; **~5.8x faster** than MedScale's earlier `static_128` baseline (`310.977 ms` @ `8t`, `561.378 ms` @ `1t`, Wave G `389 ms`) |
| Same-machine `onnxruntime 1.32.0` (`bucket_48`, `L=48`, matched) | `416.875` (`8t`) / `354.883` (`1t`) | `15.053 ms` e2e (`14.857 ms` `session.run`) | `32.535 ms` e2e (`32.073 ms` `session.run`) | Hand-tuned C++ MLAS GEMM kernels lead pure-Rust `tract-onnx` by **~3.0x–3.6x** at identical thread counts (`8` and `1`) and shape `48` |
| Same-machine `onnxruntime 1.32.0` (`unpadded`, `L=36`) | — | `13.628 ms` e2e (`11.614 ms` `session.run`) | `25.564 ms` e2e (`24.810 ms` `session.run`) | Unpadded exact sequence (`36` tokens) |
| Same-machine `onnxruntime 1.32.0` (`static_128`, `L=128`) | — | `41.875 ms` e2e (`36.377 ms` `session.run`) | `96.035 ms` e2e (`82.741 ms` `session.run`) | Fixed `128`-token window comparison |
| Full Python OpenMed `v4.0.0@5b79cae5` pipeline (`transformers` + runtime) | `27,679.49 ms` | — | `295.8 ms` (median) | MedScale is **~20x faster** on cold model prepare and **~5.5x faster** on warm 8-thread inference (`53.614 ms` vs `295.8 ms`) |

- **Output equivalence:** Both MedScale pure-Rust (`0.833988`, `0.631257`, `0.550307`) and C++ `onnxruntime 1.32.0` extract the exact same `3` `DISEASE` spans (`type 2 diabetes mellitus`, `pain in`, `left knee`), matching probabilities within `1e-6`. MedScale also supports compiled `tract` plan caching (`Written 4,382 ms` -> `Hit 3,950 ms`, `132.7 MB` cache).

---

## 3. Seven-Family Local CPU Model Execution Evidence (`1,482` Receipts, Purged)

Consolidated in [`evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json`](../../evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json) (`weights_retained_on_disk: false`):

| Runtime Family | Representative Qualified Checkpoints | Key Measured Telemetry (CPU) | Purged |
| --- | --- | --- | --- |
| `candle_token_classifier_v1` (incl. `compatibility.rs` mixed registry) | `1,473` executed compatibility checkpoints total (Candle SafeTensors, MLX-layout SafeTensors, and compatibility ONNX entries — incl. 7 `BigMed-278M` XLM-R runs & `OpenMed-PII-SuperClinical-Small-44M-v1` DeBERTa-v2) | `BigMed-278M` warm `50–58 ms` (6/7 returned domain entities on the synthetic note; `BloodCancerDetect` returned 0 entities); `SuperClinical-44M` `prepare_ms=16,124`, `warm_run_ms=690` | `true` |
| `onnx_token_classifier_v1` | `ElectraMed-33M`, `AnatomyDetect-TinyMed-65M`, `AnatomyDetect-TinyMed-82M` (`tract-onnx`) | `prepare_ms` `2,085–7,055 ms`; `warm_run_ms` `389–915 ms` (`ElectraMed-33M` & `TinyMed-65M` wrote/hit plan caches; `TinyMed-82M` recorded `NotCached`, `cache_bytes=0`) | `true` |
| `gliner_zero_shot_v1` | `OpenMed/OpenMed-ZeroShot-NER-Anatomy-Small-166M-mlx` (`02a3c8ba`, `weights.safetensors`) | `prepare_ms=11,689`, `warm_run_ms=605` (zero-shot spans) | `true` |
| `candle_whisper_asr_v1` | `openai/whisper-tiny.en` (`87c71024`, 8 synthetic speech cases) | `prepare_ms=2,716`, `corpus_wer=0.0`, mel max abs diff `3.73e-9` | `true` |
| `candle_seq2seq_t5_v1` | `google-t5/t5-small` (`df1b051c`, `runtime_families_external_104`) | `"Der Patient hat kein Fieber."`, `prepare_ms=2,143`, `warm_run_ms=148` | `true` |
| `candle_sequence_classifier_v1` | `distilbert/distilbert-base-uncased-finetuned-sst-2-english` (`714eb0fa`) | `POSITIVE` (`0.999826`) / `NEGATIVE` (`0.999698`), `prepare_ms=2,949`, `warm_run_ms=19` | `true` |
| `candle_gguf_generation_v1` | `bartowski/SmolLM2-135M-Instruct-GGUF` (`09816acd` + `SmolLM2-135M-Instruct@12fd25f7`) | `prepare_ms=1,105`, `warm_run_ms=1,290` | `true` |

---

## 4. Reproducibility & Non-Claim Disclosure

- Benchmarks measure local engineering performance and resource bounds on synthetic inputs only; they do not establish clinical accuracy, population generalization, or production deployment qualification.
- Governance gates remain unchanged: `REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`, `CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`, `TAURI_WEBVIEW_PRIVACY_QUALIFICATION=OPEN`.
