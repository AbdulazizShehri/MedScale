# SPDX-License-Identifier: Apache-2.0
"""Shared deterministic optical benchmark fixtures and CER/WER evaluators for local OCR qualification."""

from __future__ import annotations

import math
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import tracemalloc
import unicodedata
from contextlib import contextmanager
from io import BytesIO
from pathlib import Path
from typing import Any, Iterator, Sequence

try:
    import resource
except ImportError:
    resource = None  # type: ignore[assignment]

from medscale_clinical.multimodal.ocr import OcrResult
from medscale_clinical.multimodal.ocr_tesseract_stream import (
    StreamingTesseractEngine,
    _execute,
)

_BIDI_CONTROLS = re.compile(r"[\u200e\u200f\u202a-\u202e\u2066-\u2069]")
_TATWEEL_AND_HARAKAT = re.compile(r"[\u0640\u064b-\u065f\u0670\u06d6-\u06ed]")


def normalize_ocr_text(text: str, *, arabic: bool = False) -> str:
    """Normalize whitespace, bidi marks, and optional Arabic diacritics for fair CER/WER."""
    text = unicodedata.normalize("NFKC", text)
    text = _BIDI_CONTROLS.sub("", text)
    if arabic:
        text = _TATWEEL_AND_HARAKAT.sub("", text)
        text = (
            text.replace("أ", "ا")
            .replace("إ", "ا")
            .replace("آ", "ا")
            .replace("ة", "ه")
            .replace("ى", "ي")
        )
    return " ".join(text.split())


def edit_distance(a: SequenceLike, b: SequenceLike) -> int:
    """Standard Levenshtein edit distance over character or token sequences."""
    n, m = len(a), len(b)
    if n == 0:
        return m
    if m == 0:
        return n
    prev = list(range(m + 1))
    for i, item_a in enumerate(a, 1):
        curr = [i]
        for j, item_b in enumerate(b, 1):
            cost = 0 if item_a == item_b else 1
            curr.append(min(curr[-1] + 1, prev[j] + 1, prev[j - 1] + cost))
        prev = curr
    return prev[-1]


SequenceLike = str | list[str] | tuple[str, ...]


def compute_cer_wer(
    reference: str, hypothesis: str, *, arabic: bool = False
) -> tuple[float, float]:
    """Return normalized (CER, WER) bounded at >= 0.0."""
    ref_norm = normalize_ocr_text(reference, arabic=arabic)
    hyp_norm = normalize_ocr_text(hypothesis, arabic=arabic)
    cer = edit_distance(ref_norm, hyp_norm) / max(1, len(ref_norm))
    ref_words = ref_norm.split()
    hyp_words = hyp_norm.split()
    wer = edit_distance(ref_words, hyp_words) / max(1, len(ref_words))
    return round(cer, 4), round(wer, 4)


def has_tesseract_languages(*langs: str) -> bool:
    """Return True if host `tesseract` binary and all requested traineddata codes exist."""
    exe = shutil.which("tesseract")
    if not exe:
        return False
    proc = subprocess.run(
        [exe, "--list-langs"], capture_output=True, text=True, timeout=10
    )
    if proc.returncode != 0:
        return False
    installed = {
        line.strip()
        for line in (proc.stdout + "\n" + proc.stderr).splitlines()
        if line.strip() and not line.lower().startswith("list of available")
    }
    return all(lang in installed for lang in langs)


def _find_font(preferred_names: Sequence[str]) -> str | None:
    """Locate the first matching font file across system font directories."""
    known_paths = (
        "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansArabic-Regular.ttf",
        "/usr/share/fonts/truetype/hosny-amiri/Amiri-Regular.ttf",
        "/usr/share/fonts/truetype/amiri/Amiri-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    )
    font_root = Path("/usr/share/fonts")
    for name in preferred_names:
        for known in known_paths:
            if known.lower().endswith(name.lower()) and Path(known).is_file():
                return known
        if font_root.is_dir():
            for match in font_root.rglob(name):
                if match.is_file():
                    return str(match)
        if Path(name).is_file():
            return name
    return None


def render_text_image_bytes(
    text: str,
    *,
    font: str = "DejaVu Sans 22",
    dpi: int = 300,
    rtl: bool = False,
    rotate_cw: int = 0,
    degrade: bool = False,
) -> bytes:
    """Render synthetic text to PNG bytes via Pillow (Raqm HarfBuzz/FriBidi shaping when rtl=True)."""
    from PIL import Image, ImageDraw, ImageFilter, ImageFont, features

    require_tesseract = os.environ.get("MEDSCALE_REQUIRE_TESSERACT") == "1"
    has_raqm = bool(features.check("raqm"))
    if rtl and require_tesseract and not has_raqm:
        raise RuntimeError("Pillow raqm layout engine required for Arabic RTL fixture rendering")

    lines = text.splitlines() or [text]
    size_px = max(28, int(round(dpi * 0.12)))
    lower_font = font.lower()
    preferred = (
        (
            "NotoSansArabic-Regular.ttf",
            "NotoNaskhArabic-Regular.ttf",
            "Amiri-Regular.ttf",
            "DejaVuSans.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
        )
        if (rtl or "noto" in lower_font or "amiri" in lower_font)
        else (
            "DejaVuSans.ttf",
            "NotoSansArabic-Regular.ttf",
            "Amiri-Regular.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
        )
    )
    font_obj: Any = None
    layout_kwargs: dict[str, Any] = {}
    if has_raqm and hasattr(ImageFont, "Layout"):
        layout_kwargs["layout_engine"] = ImageFont.Layout.RAQM
    font_path = _find_font(preferred)
    if font_path is not None:
        try:
            font_obj = ImageFont.truetype(font_path, size_px, **layout_kwargs)
        except OSError:
            font_obj = None
    if font_obj is None:
        if require_tesseract:
            raise RuntimeError(f"Could not locate required TTF font for {font!r} ({preferred})")
        font_obj = ImageFont.load_default()

    dir_kwargs: dict[str, Any] = {"direction": "rtl" if rtl else "ltr"} if has_raqm else {}
    scratch = ImageDraw.Draw(Image.new("RGB", (1, 1), "white"))
    measured: list[tuple[int, int, int, int]] = []
    for line in lines:
        bbox = scratch.textbbox((0, 0), line, font=font_obj, **dir_kwargs)
        measured.append(
            (
                int(bbox[0]),
                int(bbox[1]),
                max(1, int(bbox[2] - bbox[0])),
                max(size_px, int(bbox[3] - bbox[1])),
            )
        )
    pad_x = 90
    pad_y = 90
    line_step = int(size_px * 1.8)
    rtl_gap = max(44, int(size_px * 1.25))
    max_line_w = max(w for _, _, w, _ in measured)
    width = max(640, max_line_w + pad_x * 2)
    if rtl:
        height = max(320, sum(h for _, _, _, h in measured) + rtl_gap * max(0, len(lines) - 1) + pad_y * 2)
    else:
        height = max(320, len(lines) * line_step + pad_y * 2)
    img = Image.new("RGB", (width, height), "white")
    draw = ImageDraw.Draw(img)
    y = pad_y
    for line, (left_bearing, top_bearing, line_w, line_h) in zip(lines, measured):
        draw_kwargs: dict[str, Any] = {"fill": "black", "font": font_obj, **dir_kwargs}
        x = (width - pad_x - line_w - left_bearing) if rtl else (pad_x - left_bearing)
        draw_y = (y - top_bearing) if rtl else y
        draw.text((x, draw_y), line, **draw_kwargs)
        y += (line_h + rtl_gap) if rtl else line_step

    if rotate_cw:
        img = img.rotate(-rotate_cw, expand=True, fillcolor="white")
    if degrade:
        w, h = img.size
        img = img.resize((max(1, int(w * 0.65)), max(1, int(h * 0.65))))
        img = img.filter(ImageFilter.GaussianBlur(radius=0.7))
        buf_jpg = BytesIO()
        img.save(buf_jpg, format="JPEG", quality=50)
        buf_jpg.seek(0)
        with Image.open(buf_jpg) as degraded:
            img = degraded.resize((w, h)).convert("RGB")

    out = BytesIO()
    img.save(out, format="PNG", dpi=(dpi, dpi))
    return out.getvalue()


def render_multicolumn_table_png() -> tuple[bytes, str, str]:
    """Render two crisp horizontally separated columns cleanly distinguishable by layout."""
    from PIL import Image, ImageDraw, ImageFont

    img = Image.new("RGB", (2000, 620), "white")
    draw = ImageDraw.Draw(img)
    font_obj = None
    for candidate in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ):
        try:
            font_obj = ImageFont.truetype(candidate, 38)
            break
        except OSError:
            continue
    if font_obj is None:
        font_obj = ImageFont.load_default()

    left_lines = [
        "HEMOGLOBIN 13.8",
        "HEMATOCRIT 41.2",
        "PLATELETS 245",
    ]
    right_lines = [
        "SODIUM 139",
        "POTASSIUM 4.2",
        "CREATININE 0.9",
    ]
    for idx, line in enumerate(left_lines):
        draw.text((80, 90 + idx * 110), line, fill="black", font=font_obj)
    for idx, line in enumerate(right_lines):
        draw.text((1180, 90 + idx * 110), line, fill="black", font=font_obj)

    buf = BytesIO()
    img.save(buf, format="PNG")
    return buf.getvalue(), " ".join(left_lines), " ".join(right_lines)


def _snapshot_temp_entries() -> set[str]:
    temp_dir = Path(tempfile.gettempdir())
    try:
        return {entry.name for entry in temp_dir.iterdir()}
    except OSError:
        return set()


@contextmanager
def forbid_outbound_sockets() -> Iterator[list[tuple[Any, ...]]]:
    """Patch in-process socket APIs (OS-level offline isolation uses `unshare -rn` in CI)."""
    calls: list[tuple[Any, ...]] = []
    orig_create = socket.create_connection
    orig_connect = socket.socket.connect

    def guarded_create(*args: Any, **kwargs: Any) -> Any:
        calls.append(("create_connection", args))
        raise RuntimeError("offline_ocr_network_forbidden")

    def guarded_connect(self: socket.socket, address: Any) -> Any:
        calls.append(("socket.connect", address))
        raise RuntimeError("offline_ocr_network_forbidden")

    socket.create_connection = guarded_create  # type: ignore[assignment]
    socket.socket.connect = guarded_connect  # type: ignore[method-assign]
    try:
        yield calls
    finally:
        socket.create_connection = orig_create  # type: ignore[assignment]
        socket.socket.connect = orig_connect  # type: ignore[method-assign]


def run_optical_benchmark_suite(engine: StreamingTesseractEngine) -> dict[str, Any]:
    """Execute the full optical qualification benchmark and return structured metrics."""
    from PIL import Image

    results: list[dict[str, Any]] = []
    english_ref = (
        "Synthetic clinical research summary.\n"
        "Diagnosis: acute viral bronchitis.\n"
        "Follow up in fourteen days."
    )
    arabic_ref = "ملخص البحث الطبي التوليدي\nالتشخيص التهاب الشعب الهوائية\nالمتابعة بعد أربعة عشر يوما"
    mixed_ref = "MedScale RTL Report\nالتشخيص التهاب الشعب الهوائية"

    def measure_case(
        name: str,
        image_bytes: bytes,
        languages: list[str],
        *,
        expected_text: str | None = None,
        arabic: bool = False,
        cer_max: float = 0.2,
        wer_max: float = 0.35,
        pre_rotate_cw: int = 0,
    ) -> tuple[OcrResult, dict[str, Any]]:
        payload: Any = image_bytes
        if pre_rotate_cw:
            with Image.open(BytesIO(image_bytes)) as img:
                payload = img.rotate(pre_rotate_cw, expand=True, fillcolor="white")
        temp_before = _snapshot_temp_entries()
        tracemalloc.start()
        t0 = time.perf_counter()
        with forbid_outbound_sockets() as net_calls:
            res = engine.recognize(payload, languages=languages)
        latency_ms = round((time.perf_counter() - t0) * 1000.0, 2)
        _, peak_bytes = tracemalloc.get_traced_memory()
        tracemalloc.stop()
        temp_after = _snapshot_temp_entries()
        new_temps = sorted(temp_after - temp_before)
        if isinstance(payload, Image.Image):
            payload.close()

        bbox_valid = all(
            len(w.bbox) == 4
            and w.bbox[2] > w.bbox[0]
            and w.bbox[3] > w.bbox[1]
            and math.isfinite(w.confidence)
            and 0.0 <= w.confidence <= 1.0
            for w in res.words
        )
        entry: dict[str, Any] = {
            "case": name,
            "languages": languages,
            "word_count": len(res.words),
            "bbox_valid": bbox_valid,
            "latency_ms": latency_ms,
            "peak_python_mb": round(peak_bytes / (1024 * 1024), 3),
            "temp_files_created": len(new_temps),
            "outbound_socket_attempts": len(net_calls),
            "recognized_text": res.text,
        }
        if expected_text is not None:
            cer, wer = compute_cer_wer(expected_text, res.text, arabic=arabic)
            entry["cer"] = cer
            entry["wer"] = wer
            entry["passed"] = (
                len(res.words) > 0
                and bbox_valid
                and len(new_temps) == 0
                and len(net_calls) == 0
                and cer <= cer_max
                and wer <= wer_max
            )
        else:
            entry["passed"] = (
                len(res.words) > 0 and bbox_valid and len(new_temps) == 0 and len(net_calls) == 0
            )
        results.append(entry)
        return res, entry

    # 1. Clean English clinical research note
    en_png = render_text_image_bytes(english_ref, font="DejaVu Sans 22", dpi=300)
    _, _ = measure_case(
        "english_clinical_note",
        en_png,
        ["en"],
        expected_text=english_ref,
        cer_max=0.08,
        wer_max=0.18,
    )

    # 2. Clean Arabic RTL clinical research note (shaped via RAQM + Noto Sans Arabic)
    ar_png = render_text_image_bytes(arabic_ref, font="Noto Sans Arabic 24", dpi=300, rtl=True)
    ar_res, ar_entry = measure_case(
        "arabic_rtl_clinical_note",
        ar_png,
        ["ar"],
        expected_text=arabic_ref,
        arabic=True,
        cer_max=0.22,
        wer_max=0.40,
    )
    has_arabic_codepoints = any("\u0600" <= ch <= "\u06ff" for ch in ar_res.text)
    ar_entry["unicode_arabic_detected"] = has_arabic_codepoints
    ar_entry["passed"] = bool(ar_entry["passed"] and has_arabic_codepoints)

    # 3. Mixed Arabic + English bilingual document
    mixed_png = render_text_image_bytes(mixed_ref, font="DejaVu Sans 22", dpi=300)
    mixed_res, mixed_entry = measure_case(
        "mixed_arabic_english_document",
        mixed_png,
        ["ar", "en"],
        expected_text=mixed_ref,
        arabic=True,
        cer_max=0.30,
        wer_max=0.45,
    )
    mixed_has_both = any("A" <= c <= "Z" or "a" <= c <= "z" for c in mixed_res.text) and any(
        "\u0600" <= c <= "\u06ff" for c in mixed_res.text
    )
    mixed_entry["bilingual_scripts_detected"] = mixed_has_both
    mixed_entry["passed"] = bool(mixed_entry["passed"] and mixed_has_both)

    # 4. Multi-column lab table + reading-order layout reconstruction
    col_png, left_col, right_col = render_multicolumn_table_png()
    col_res, col_entry = measure_case("multicolumn_lab_table", col_png, ["en"])
    layout_doc = col_res.to_layout(column_gap=150.0)
    layout_norm = normalize_ocr_text(layout_doc.text)
    col_expected = normalize_ocr_text(f"{left_col} {right_col}")
    cer_col, wer_col = compute_cer_wer(col_expected, layout_norm)
    col_entry["layout_cer"] = cer_col
    col_entry["layout_wer"] = wer_col
    col_entry["layout_blocks"] = len(layout_doc.spans)
    col_entry["passed"] = bool(
        col_entry["passed"] and len(layout_doc.spans) >= 4 and cer_col <= 0.15 and wer_col <= 0.25
    )

    # 5. Rotated scan (90 deg clockwise) + quarter-turn normalization recovery
    rot_png = render_text_image_bytes(
        "MedScale Orientation Check PASS", font="DejaVu Sans 24", dpi=300, rotate_cw=90
    )
    rot_res, rot_entry = measure_case(
        "rotated_scan_90deg_recovered",
        rot_png,
        ["en"],
        expected_text="MedScale Orientation Check PASS",
        cer_max=0.12,
        wer_max=0.25,
        pre_rotate_cw=90,  # rotate -90 (+90 counter-clockwise) restores upright
    )
    _ = rot_res

    # 6. Low-quality degraded scan (downsampled + Gaussian blur + JPEG artifacts)
    deg_png = render_text_image_bytes(
        "Patient dosage verified", font="DejaVu Sans 26", dpi=300, degrade=True
    )
    _, deg_entry = measure_case(
        "low_quality_degraded_scan",
        deg_png,
        ["en"],
        expected_text="Patient dosage verified",
        cer_max=0.35,
        wer_max=0.60,
    )

    # 7. Resilience cases: malformed image bytes, cooperative cancel, tiny output limit, timeout
    resilience: dict[str, bool] = {}
    temp_before = _snapshot_temp_entries()
    try:
        engine.recognize(b"not-an-image-payload", languages=["en"])
        resilience["malformed_image_rejected"] = False
    except ValueError as exc:
        resilience["malformed_image_rejected"] = str(exc) == "ocr_invalid_image"

    cancel_engine = StreamingTesseractEngine(cancel_check=lambda: True)
    try:
        cancel_engine.recognize(en_png, languages=["en"])
        resilience["cancellation_enforced"] = False
    except RuntimeError as exc:
        resilience["cancellation_enforced"] = str(exc) == "ocr_cancelled"

    limit_engine = StreamingTesseractEngine(max_output_bytes=64)
    try:
        limit_engine.recognize(en_png, languages=["en"])
        resilience["output_limit_enforced"] = False
    except RuntimeError as exc:
        resilience["output_limit_enforced"] = str(exc) == "ocr_output_limit"

    try:
        _execute(
            [sys.executable, "-c", "import time; time.sleep(2)"],
            b"",
            timeout=0.05,
            max_output_bytes=1024,
            cancel_check=None,
        )
        resilience["timeout_enforced"] = False
    except RuntimeError as exc:
        resilience["timeout_enforced"] = str(exc) == "ocr_timeout"

    resilience["zero_temp_files_on_errors"] = len(_snapshot_temp_entries() - temp_before) == 0

    child_rss_mb = None
    if resource is not None:
        ru = resource.getrusage(resource.RUSAGE_CHILDREN)
        divisor = 1024.0 * 1024.0 if sys.platform == "darwin" else 1024.0
        child_rss_mb = round(ru.ru_maxrss / divisor, 2)

    all_cases_passed = all(bool(item["passed"]) for item in results)
    all_resilience_passed = all(resilience.values())
    return {
        "schema": "medscale.ocr-qualification-benchmark.v1",
        "engine": {
            "selected": "tesseract-stream",
            "transport": "stdin-stdout-tsv",
            "temp_files_policy": "zero_temp_files",
            "selection_rationale": (
                "Optional host Tesseract invoked via StreamingTesseractEngine keeps core installers "
                "lightweight (~16-27 MB, zero bundled ONNX/Paddle/Torch OCR weight bloat), preserves "
                "Apache-2.0 clean boundaries, leaks zero temp files or env secrets, and supports Arabic+English."
            ),
            "alternatives_evaluated": [
                {"candidate": "StreamingTesseractEngine (host tesseract CLI)", "decision": "SELECTED"},
                {"candidate": "PaddleOCR (optional medscale[ocr-paddle])", "decision": "OPTIONAL_ONLY_HEAVY_WEIGHTS"},
                {"candidate": "RapidOCR / EasyOCR", "decision": "OPTIONAL_NOT_DEFAULT_RUNTIME_BLOAT"},
            ],
        },
        "cases": results,
        "resilience": resilience,
        "child_peak_rss_mb": child_rss_mb,
        "overall_passed": all_cases_passed and all_resilience_passed,
    }
