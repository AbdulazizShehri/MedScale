#!/usr/bin/env python3
"""Reproducible same-snapshot ONNX benchmark runner for MedScale.

Runs `medscale-pack`'s Spec 103 external ONNX harness against a caller-supplied
or freshly downloaded Hugging Face snapshot directory, captures multi-iteration
warm latency statistics (`min`, `p50`, `mean`, `p95`, `max`) alongside extracted
entities and SHA-256 integrity verification, and removes any temporary download
directory when finished so no weights are retained on disk.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_REPO = "OpenMed/OpenMed-NER-DiseaseDetect-ElectraMed-33M-v1-onnx-android"
DEFAULT_REV = "54c9cc119d325ddad23300a1e9108bafa9643a06"
DEFAULT_TEXT = (
    "Patient John Smith (MRN-445566, DOB: 1980-03-12) "
    "has type 2 diabetes mellitus and pain in the left knee."
)

BENCH_LINE_RE = re.compile(
    r"BENCH_SUMMARY repo=(\S+) threads=(\d+) iters=(\d+) "
    r"min_ms=([0-9.]+) p50_ms=([0-9.]+) mean_ms=([0-9.]+) p95_ms=([0-9.]+) max_ms=([0-9.]+)"
)
SNAPSHOT_LINE_RE = re.compile(
    r"SNAPSHOT_EVIDENCE repo=(\S+) revision=(\S+) pack=(\S+) prepare_ms=(\d+) warm_run_ms=(\d+)"
)
STAGES_LINE_RE = re.compile(
    r"PREPARE_STAGES load_ms=(\d+) typed_and_decluttered_ms=(\d+) optimized_ms=(\d+) runnable_ms=(\d+)"
)


def fetch_snapshot(repo_id: str, revision: str, dest: Path) -> str:
    dest.mkdir(parents=True, exist_ok=True)
    meta_url = f"https://huggingface.co/api/models/{repo_id}/revision/{revision}?blobs=true"
    req = urllib.request.Request(meta_url, headers={"User-Agent": "MedScale-Bench/0.1"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        meta_bytes = resp.read()
    meta = json.loads(meta_bytes.decode("utf-8"))
    if meta.get("id") != repo_id or meta.get("sha") != revision:
        raise ValueError(f"Hub metadata mismatch for {repo_id}@{revision}")
    (dest / "metadata.json").write_bytes(meta_bytes)

    siblings = {s["rfilename"]: s for s in meta.get("siblings", []) if "rfilename" in s}
    onnx_file = "model.onnx" if "model.onnx" in siblings else next(
        (name for name in sorted(siblings) if name.endswith(".onnx")),
        "",
    )
    if not onnx_file:
        raise ValueError(f"No ONNX artifact found in {repo_id}@{revision}")

    for rel in ("config.json", "tokenizer.json", onnx_file):
        sib = siblings.get(rel)
        if not sib:
            raise ValueError(f"Missing {rel!r} in Hub siblings for {repo_id}@{revision}")
        rel_path = Path(rel)
        if rel_path.is_absolute():
            raise ValueError(f"Unsafe absolute snapshot path: {rel!r}")
        out = (dest / rel_path).resolve()
        if not out.is_relative_to(dest.resolve()):
            raise ValueError(f"Path traversal outside snapshot dir: {rel!r}")
        out.parent.mkdir(parents=True, exist_ok=True)
        dl_url = f"https://huggingface.co/{repo_id}/resolve/{revision}/{rel}"
        dl_req = urllib.request.Request(dl_url, headers={"User-Agent": "MedScale-Bench/0.1"})
        max_bytes = 2 * 1024 * 1024 * 1024
        with urllib.request.urlopen(dl_req, timeout=300) as resp:
            data = resp.read(max_bytes + 1)
        if len(data) > max_bytes:
            raise ValueError(f"Artifact {rel!r} exceeded 2 GiB safety cap")
        lfs = sib.get("lfs")
        if lfs and "sha256" in lfs:
            digest = hashlib.sha256(data).hexdigest()
            if digest != lfs["sha256"].lower():
                raise ValueError(f"SHA-256 mismatch on {rel}: {digest} != {lfs['sha256']}")
        out.write_bytes(data)
    return onnx_file


def run_rust_bench(
    *,
    snapshot_dir: Path,
    onnx_file: str,
    sample_text: str,
    iters: int,
    threads: str | None,
) -> dict[str, object]:
    source = json.loads(
        (ROOT / "third_party" / "medscale-model-catalog-v3" / "source.json").read_text(encoding="utf-8")
    )
    env = os.environ.copy()
    env["MEDSCALE_CATALOG_SNAPSHOT"] = str(ROOT / "third_party" / "medscale-model-catalog-v3" / "models.jsonl")
    env["MEDSCALE_CATALOG_COMMIT"] = source["commit"]
    env["MEDSCALE_HF_SNAPSHOT_DIR"] = str(snapshot_dir)
    env["MEDSCALE_HF_ONNX_FILE"] = onnx_file
    env["MEDSCALE_SAMPLE_TEXT"] = sample_text
    env["MEDSCALE_BENCH_ITERS"] = str(iters)
    if threads is None:
        env.pop("MEDSCALE_ONNX_THREADS", None)
    else:
        env["MEDSCALE_ONNX_THREADS"] = threads

    cmd = [
        "cargo",
        "test",
        "--release",
        "-p",
        "medscale-pack",
        "--test",
        "reference_snapshot_external_103",
        "--locked",
        "--",
        "--ignored",
        "--nocapture",
    ]
    proc = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, check=True)
    stdout = proc.stdout

    bench_m = BENCH_LINE_RE.search(stdout)
    snap_m = SNAPSHOT_LINE_RE.search(stdout)
    stage_m = STAGES_LINE_RE.search(stdout)
    if not bench_m or not snap_m or not stage_m:
        raise RuntimeError(f"Missing expected benchmark output markers:\n{stdout}")

    payload = None
    for line in stdout.splitlines():
        if line.startswith("SNAPSHOT_OUTPUT "):
            payload = json.loads(line.removeprefix("SNAPSHOT_OUTPUT ").strip())
            break
    if payload is None:
        raise RuntimeError("Missing SNAPSHOT_OUTPUT payload")

    return {
        "repo_id": bench_m.group(1),
        "threads": int(bench_m.group(2)),
        "iters": int(bench_m.group(3)),
        "min_ms": float(bench_m.group(4)),
        "p50_ms": float(bench_m.group(5)),
        "mean_ms": float(bench_m.group(6)),
        "p95_ms": float(bench_m.group(7)),
        "max_ms": float(bench_m.group(8)),
        "pack_id": snap_m.group(3),
        "prepare_ms": int(snap_m.group(4)),
        "warm_run_ms_int": int(snap_m.group(5)),
        "prepare_stages_ms": {
            "load_ms": int(stage_m.group(1)),
            "typed_and_decluttered_ms": int(stage_m.group(2)),
            "optimized_ms": int(stage_m.group(3)),
            "runnable_ms": int(stage_m.group(4)),
        },
        "entities": payload.get("entities", []),
        "evidence_line": snap_m.group(0),
        "bench_line": bench_m.group(0),
        "stages_line": stage_m.group(0),
    }


def _summarize_samples_ms(samples: list[float]) -> dict[str, float]:
    ordered = sorted(samples)
    n = len(ordered)
    if n == 0:
        raise ValueError("samples must not be empty")
    return {
        "iters": n,
        "min_ms": round(ordered[0], 3),
        "p50_ms": round(ordered[n // 2], 3),
        "mean_ms": round(sum(ordered) / n, 3),
        "p95_ms": round(ordered[(n * 95) // 100], 3),
        "max_ms": round(ordered[-1], 3),
    }


_ORT_WORKER = r"""
import json, sys, time
from pathlib import Path
import numpy as np
import onnxruntime as ort
from tokenizers import Tokenizer

cfg = json.loads(sys.stdin.read())
snap = Path(cfg["snapshot_dir"])
model_path = snap / cfg["onnx_file"]
tok = Tokenizer.from_file(str(snap / "tokenizer.json"))
tok.no_padding()
tok.no_truncation()

raw_enc = tok.encode(cfg["sample_text"])
raw_len = len(raw_enc.ids)
model_cfg = json.loads((snap / "config.json").read_text(encoding="utf-8"))
pad_id = int(model_cfg.get("pad_token_id", 0) or 0)
id2label = {int(k): v for k, v in model_cfg.get("id2label", {}).items()}

modes = [("unpadded", raw_len)]
if raw_len <= 48:
    modes.append(("bucket_48", 48))
if raw_len <= 128:
    modes.append(("static_128", 128))

def pct_stats(vals):
    s = sorted(vals)
    n = len(s)
    return {
        "iters": n,
        "min_ms": round(s[0], 3),
        "p50_ms": round(s[n // 2], 3),
        "mean_ms": round(sum(s) / n, 3),
        "p95_ms": round(s[(n * 95) // 100], 3),
        "max_ms": round(s[-1], 3),
    }

results = []
for th in cfg["threads"]:
    so = ort.SessionOptions()
    so.execution_mode = ort.ExecutionMode.ORT_SEQUENTIAL
    so.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL
    so.inter_op_num_threads = 1
    if th is not None:
        so.intra_op_num_threads = int(th)

    t0 = time.perf_counter()
    tok_local = Tokenizer.from_file(str(snap / "tokenizer.json"))
    tok_local.no_padding()
    tok_local.no_truncation()
    sess = ort.InferenceSession(str(model_path), sess_options=so, providers=["CPUExecutionProvider"])
    prepare_ms = round((time.perf_counter() - t0) * 1000.0, 3)
    input_names = [inp.name for inp in sess.get_inputs()]

    mode_out = {}
    for label, target_len in modes:
        pad = target_len - raw_len
        ids = raw_enc.ids + [pad_id] * pad
        mask = [1] * raw_len + [0] * pad
        types = list(raw_enc.type_ids) + [0] * pad
        feeds = {}
        if "input_ids" in input_names:
            feeds["input_ids"] = np.asarray([ids], dtype=np.int64)
        if "attention_mask" in input_names:
            feeds["attention_mask"] = np.asarray([mask], dtype=np.int64)
        if "token_type_ids" in input_names:
            feeds["token_type_ids"] = np.asarray([types], dtype=np.int64)

        for _ in range(2):
            sess.run(None, feeds)

        kernel_ms = []
        for _ in range(cfg["iters"]):
            s = time.perf_counter()
            out = sess.run(None, feeds)
            kernel_ms.append((time.perf_counter() - s) * 1000.0)

        e2e_ms = []
        for _ in range(cfg["iters"]):
            s = time.perf_counter()
            enc = tok_local.encode(cfg["sample_text"])
            n_tok = len(enc.ids)
            p = target_len - n_tok
            f = {}
            if "input_ids" in input_names:
                f["input_ids"] = np.asarray([enc.ids + [pad_id] * p], dtype=np.int64)
            if "attention_mask" in input_names:
                f["attention_mask"] = np.asarray([[1] * n_tok + [0] * p], dtype=np.int64)
            if "token_type_ids" in input_names:
                f["token_type_ids"] = np.asarray([list(enc.type_ids) + [0] * p], dtype=np.int64)
            logits = sess.run(None, f)[0][0][:n_tok]
            shifted = logits - logits.max(axis=-1, keepdims=True)
            exp = np.exp(shifted)
            probs = exp / exp.sum(axis=-1, keepdims=True)
            _pred_ids = probs.argmax(axis=-1)
            e2e_ms.append((time.perf_counter() - s) * 1000.0)

        mode_out[label] = {
            "seq_len": target_len,
            "session_run_ms": pct_stats(kernel_ms),
            "end_to_end_ms": pct_stats(e2e_ms),
        }

    results.append({
        "threads": th if th is not None else "default",
        "intra_op_num_threads": so.intra_op_num_threads,
        "inter_op_num_threads": so.inter_op_num_threads,
        "raw_token_len": raw_len,
        "prepare_ms": prepare_ms,
        "providers": sess.get_providers(),
        "modes": mode_out,
        "label_count": len(id2label),
    })

print(json.dumps({"onnxruntime_version": ort.__version__, "runs": results}))
"""


def run_ort_bench(
    *,
    ort_python: Path,
    snapshot_dir: Path,
    onnx_file: str,
    sample_text: str,
    iters: int,
    threads: list[int | None],
) -> dict[str, object]:
    payload = {
        "snapshot_dir": str(snapshot_dir),
        "onnx_file": onnx_file,
        "sample_text": sample_text,
        "iters": iters,
        "threads": threads,
    }
    proc = subprocess.run(
        [str(ort_python), "-c", _ORT_WORKER],
        input=json.dumps(payload),
        capture_output=True,
        text=True,
        check=True,
    )
    return json.loads(proc.stdout)


def main() -> int:
    parser = argparse.ArgumentParser(description="Run MedScale same-snapshot ONNX benchmark")
    parser.add_argument("--repo-id", default=DEFAULT_REPO)
    parser.add_argument("--revision", default=DEFAULT_REV)
    parser.add_argument("--model-dir", type=Path, help="Existing local snapshot dir with metadata.json")
    parser.add_argument("--download", action="store_true", help="Explicitly fetch pinned snapshot into temp dir and purge after")
    parser.add_argument("--onnx-file", default="")
    parser.add_argument("--text", default=DEFAULT_TEXT)
    parser.add_argument("--iters", type=int, default=25)
    parser.add_argument("--threads", default="default,1", help="Comma-separated thread settings ('default' omits override)")
    parser.add_argument(
        "--ort-python",
        type=Path,
        default=None,
        help="Optional Python executable with onnxruntime + tokenizers for equal-thread reference runs",
    )
    parser.add_argument("--json-out", type=Path)
    args = parser.parse_args()

    temp_dir: Path | None = None
    try:
        if args.model_dir is not None:
            snapshot_dir = args.model_dir
            meta = json.loads((snapshot_dir / "metadata.json").read_text(encoding="utf-8"))
            repo_id = str(meta.get("id") or args.repo_id)
            revision = str(meta.get("sha") or args.revision)
            onnx_file = args.onnx_file or next(
                (s["rfilename"] for s in meta.get("siblings", []) if s.get("rfilename", "").endswith(".onnx")),
                "model.onnx",
            )
        elif args.download:
            temp_dir = Path(tempfile.mkdtemp(prefix="medscale-bench-onnx-"))
            repo_id = args.repo_id
            revision = args.revision
            onnx_file = fetch_snapshot(repo_id, revision, temp_dir)
            snapshot_dir = temp_dir
        else:
            parser.error("Provide --model-dir or --download")

        thread_specs = [part.strip() for part in args.threads.split(",") if part.strip()]
        runs = []
        ort_threads: list[int | None] = []
        for spec in thread_specs:
            th = None if spec == "default" else spec
            ort_threads.append(None if th is None else int(th))
            runs.append(
                run_rust_bench(
                    snapshot_dir=snapshot_dir,
                    onnx_file=onnx_file,
                    sample_text=args.text,
                    iters=args.iters,
                    threads=th,
                )
            )
        report: dict[str, object] = {
            "repo_id": repo_id,
            "revision": revision,
            "onnx_file": onnx_file,
            "runs": runs,
            "weights_retained_on_disk": False if temp_dir is not None else "caller_managed",
        }
        if args.ort_python is not None:
            report["ort_reference"] = run_ort_bench(
                ort_python=args.ort_python,
                snapshot_dir=snapshot_dir,
                onnx_file=onnx_file,
                sample_text=args.text,
                iters=args.iters,
                threads=ort_threads,
            )
        rendered = json.dumps(report, indent=2)
        if args.json_out:
            args.json_out.write_text(rendered + "\n", encoding="utf-8")
        print(rendered)
        return 0
    finally:
        if temp_dir is not None and temp_dir.exists():
            shutil.rmtree(temp_dir, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
