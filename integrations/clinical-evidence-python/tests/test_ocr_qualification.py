# SPDX-License-Identifier: Apache-2.0
"""Local OCR qualification suite (contract, subprocess security, limits, and optical benchmarks)."""

from __future__ import annotations

import os
import subprocess
import sys
from io import BytesIO
from pathlib import Path
from unittest import mock

import pytest

from medscale_clinical.multimodal.exceptions import MissingDependencyError
from medscale_clinical.multimodal.ocr import (
    FakeOcrEngine,
    OcrResult,
    OcrWord,
    available_ocr_engines,
    ocr,
    resolve_engine,
    tesseract_language,
)
from medscale_clinical.multimodal.ocr_tesseract_stream import (
    StreamingTesseractEngine,
    _execute,
    _parse_tsv,
    _png,
)

sys.path.insert(0, str(Path(__file__).resolve().parent))
from ocr_eval_lib import (
    compute_cer_wer,
    has_tesseract_languages,
    render_text_image_bytes,
    run_optical_benchmark_suite,
)

try:
    from PIL import Image

    HAS_PILLOW = True
except ImportError:
    HAS_PILLOW = False

REQUIRE_TESSERACT = os.environ.get("MEDSCALE_REQUIRE_TESSERACT") == "1"
HAS_REAL_TESSERACT = HAS_PILLOW and has_tesseract_languages("eng", "ara")


def test_tesseract_language_mapping_and_rejection() -> None:
    assert tesseract_language(None) == "eng"
    assert tesseract_language("en") == "eng"
    assert tesseract_language("ar") == "ara"
    assert tesseract_language(["ar", "en"]) == "ara+eng"
    with pytest.raises(ValueError, match="Unsupported OCR language"):
        tesseract_language(["xx"])


def test_ocr_discovery_and_missing_dependency_fail_closed(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("shutil.which", lambda _cmd: None)
    engine = StreamingTesseractEngine()
    with pytest.raises(MissingDependencyError) as exc_info:
        engine.recognize(b"irrelevant", languages=["en"])
    assert "tesseract" in str(exc_info.value).lower()

    fake = FakeOcrEngine([OcrWord("Synthetic", (1, 2, 30, 12), 0.99)])
    assert resolve_engine(fake) is fake
    res = ocr(b"unused", engine=fake, languages=["ar"])
    assert fake.last_languages == ["ar"]
    assert res.text == "Synthetic"
    assert isinstance(available_ocr_engines(), tuple)


def test_preserve_lines_and_bbox_projection() -> None:
    result = OcrResult(
        words=(
            OcrWord("Patient", (10, 10, 80, 30), 0.98, page=0),
            OcrWord("ID", (90, 10, 115, 30), 0.97, page=0),
            OcrWord("SYNTH-01", (10, 50, 100, 70), 0.95, page=0),
        ),
        metadata={"line_ids": ((1, 1, 1), (1, 1, 1), (1, 1, 2))},
    )
    doc = result.to_document(preserve_lines=True)
    assert doc.text == "Patient ID\nSYNTH-01"
    assert len(doc.spans) == 3
    assert doc.spans[2].bbox == (10, 50, 100, 70)

    bad = OcrResult(words=result.words, metadata={"line_ids": ((1, 1, 1), (1, 1, 2), (1, 1, 1))})
    with pytest.raises(ValueError, match="ocr_noncontiguous_line_ids"):
        bad.to_document(preserve_lines=True)


def test_streaming_engine_config_validation() -> None:
    with pytest.raises(ValueError):
        StreamingTesseractEngine(timeout_seconds=0)
    with pytest.raises(ValueError):
        StreamingTesseractEngine(timeout_seconds=121)
    with pytest.raises(ValueError):
        StreamingTesseractEngine(max_pixels=0)
    with pytest.raises(ValueError):
        StreamingTesseractEngine(max_output_bytes=0)
    with pytest.raises(ValueError):
        StreamingTesseractEngine(cancel_check="not-callable")  # type: ignore[arg-type]


def test_execute_strips_sensitive_env_and_enforces_limits(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("OPENAI_API_KEY", "sk-secret-should-not-leak")
    monkeypatch.setenv("HTTP_PROXY", "http://proxy.invalid:8080")
    script = (
        "import os, sys; "
        "assert 'OPENAI_API_KEY' not in os.environ; "
        "assert 'HTTP_PROXY' not in os.environ; "
        "data = sys.stdin.buffer.read(); "
        "sys.stdout.buffer.write(b'ok:' + str(len(data)).encode())"
    )
    out = _execute(
        [sys.executable, "-c", script],
        b"payload-bytes",
        timeout=5.0,
        max_output_bytes=1024,
        cancel_check=None,
    )
    assert out == b"ok:13"

    with pytest.raises(RuntimeError, match="ocr_cancelled"):
        _execute(
            [sys.executable, "-c", "import time; time.sleep(2)"],
            b"",
            timeout=5.0,
            max_output_bytes=1024,
            cancel_check=lambda: True,
        )

    with pytest.raises(RuntimeError, match="ocr_timeout"):
        _execute(
            [sys.executable, "-c", "import time; time.sleep(2)"],
            b"",
            timeout=0.05,
            max_output_bytes=1024,
            cancel_check=None,
        )

    with pytest.raises(RuntimeError, match="ocr_output_limit"):
        _execute(
            [sys.executable, "-c", "import sys; sys.stdout.buffer.write(b'x' * 70000)"],
            b"",
            timeout=5.0,
            max_output_bytes=1000,
            cancel_check=None,
        )


def test_parse_tsv_validates_bounds_and_rejects_corruption() -> None:
    header = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext"
    good = (
        f"{header}\n"
        "5\t1\t1\t1\t1\t1\t10\t20\t40\t15\t95.0\tHemoglobin\n"
        "5\t1\t1\t1\t1\t2\t60\t20\t30\t15\t91.5\t14.1\n"
    ).encode("utf-8")
    parsed = _parse_tsv(good, width=200, height=200, max_words=50, max_text_chars=500)
    assert parsed.text == "Hemoglobin 14.1"
    assert len(parsed.words) == 2

    oob = f"{header}\n5\t1\t1\t1\t1\t1\t190\t20\t40\t15\t95.0\toverflow\n".encode("utf-8")
    with pytest.raises(ValueError, match="ocr_invalid_output"):
        _parse_tsv(oob, width=200, height=200, max_words=50, max_text_chars=500)


def test_pillow_limits_and_malformed_rejection() -> None:
    if not HAS_PILLOW:
        if REQUIRE_TESSERACT:
            pytest.fail("Pillow must be installed when MEDSCALE_REQUIRE_TESSERACT=1")
        pytest.skip("Pillow not installed")

    with pytest.raises(ValueError, match="ocr_invalid_image"):
        _png(b"corrupted-not-png", max_pixels=1_000_000)

    # Exceeding max_pixels fails deterministically
    img = Image.new("RGB", (200, 200), "white")
    buf = BytesIO()
    img.save(buf, format="PNG")
    with pytest.raises(ValueError, match="ocr_pixel_limit"):
        _png(buf.getvalue(), max_pixels=10_000)

    # Animated multi-frame GIF fails deterministically
    frames = [Image.new("RGB", (20, 20), "white"), Image.new("RGB", (20, 20), "black")]
    gif = BytesIO()
    frames[0].save(gif, format="GIF", save_all=True, append_images=frames[1:])
    with pytest.raises(ValueError, match="ocr_multiple_frames"):
        _png(gif.getvalue(), max_pixels=10_000)


def test_cer_wer_metric_accuracy() -> None:
    cer, wer = compute_cer_wer("Acute viral bronchitis", "Acute viral bronchitis")
    assert cer == 0.0 and wer == 0.0
    ar_cer, ar_wer = compute_cer_wer("التهاب الشعب", "التهاب الشعب", arabic=True)
    assert ar_cer == 0.0 and ar_wer == 0.0


def test_png_preserves_valid_dpi_strips_text_chunks_and_ignores_invalid_dpi() -> None:
    if not HAS_PILLOW:
        if REQUIRE_TESSERACT:
            pytest.fail("Pillow must be installed when MEDSCALE_REQUIRE_TESSERACT=1")
        pytest.skip("Pillow not installed")

    from PIL.PngImagePlugin import PngInfo

    meta = PngInfo()
    meta.add_text("Comment", "sensitive-patient-note-should-be-stripped")
    src = Image.new("RGB", (64, 32), "white")
    buf = BytesIO()
    src.save(buf, format="PNG", dpi=(300, 300), pnginfo=meta)

    encoded, width, height = _png(buf.getvalue(), max_pixels=100_000)
    assert (width, height) == (64, 32)
    with Image.open(BytesIO(encoded)) as decoded:
        dpi = decoded.info.get("dpi")
        assert isinstance(dpi, tuple) and len(dpi) == 2
        assert abs(dpi[0] - 300.0) <= 1.0 and abs(dpi[1] - 300.0) <= 1.0
        assert "Comment" not in decoded.info

    # Out-of-range DPI should be ignored safely without failing encoding
    bad_buf = BytesIO()
    src.save(bad_buf, format="PNG", dpi=(1, 99999))
    bad_encoded, _, _ = _png(bad_buf.getvalue(), max_pixels=100_000)
    with Image.open(BytesIO(bad_encoded)) as decoded_bad:
        assert "dpi" not in decoded_bad.info


def test_real_optical_tesseract_benchmark_end_to_end() -> None:
    if not HAS_REAL_TESSERACT:
        if REQUIRE_TESSERACT:
            pytest.fail("tesseract (with eng and ara traineddata) and Pillow are required when MEDSCALE_REQUIRE_TESSERACT=1")
        pytest.skip("Host tesseract+eng+ara+Pillow not installed in this environment")

    report = run_optical_benchmark_suite(StreamingTesseractEngine(timeout_seconds=30))
    if not report["overall_passed"]:
        arabic_ref = "ملخص البحث الطبي التوليدي\nالتشخيص التهاب الشعب الهوائية\nالمتابعة بعد أربعة عشر يوما"
        ar_png_rtl = render_text_image_bytes(arabic_ref, font="DejaVu Sans 24", dpi=300, rtl=True)
        ar_png_auto = render_text_image_bytes(arabic_ref, font="DejaVu Sans 24", dpi=300, rtl=False)
        ver = subprocess.run(["tesseract", "--version"], capture_output=True, text=True, timeout=10)
        ver_lines = " | ".join((ver.stdout + "\n" + ver.stderr).splitlines()[:2])
        with Image.open(BytesIO(ar_png_rtl)) as im:
            gray = im.convert("L")
            w, h = gray.size
            t_b = max(1, h // 3)
            thirds = [
                sum(1 for y in range(r0, r1) for x in range(w) if gray.getpixel((x, y)) < 200)
                for r0, r1 in ((0, t_b), (t_b, 2 * t_b), (2 * t_b, h))
            ]
            img_meta = f"size=({w},{h}) info={dict(im.info)} dark_thirds={thirds}"

        def _probe(args: list[str], png_bytes: bytes) -> str:
            p = subprocess.run(["tesseract", "stdin", "stdout", *args, "tsv"], input=png_bytes, capture_output=True, timeout=20)
            rows = [
                ln.split("\t") for ln in p.stdout.decode("utf-8", errors="replace").splitlines()[1:]
                if ln.startswith("5\t") and len(ln.split("\t")) >= 12 and ln.split("\t")[11].strip()
            ]
            words = " ".join(r[11].strip() for r in rows)
            err = p.stderr.decode("utf-8", errors="replace").strip().replace("\n", " | ")
            return f"rc={p.returncode} words={words!r} rows={rows} stderr={err!r}"

        diag = (
            f"TESS_VER={ver_lines} | IMG={img_meta} | "
            f"DEFAULT_RTL=[{_probe(['-l', 'ara', '-c', 'tessedit_write_images=0'], ar_png_rtl)}] | "
            f"PSM6_RTL=[{_probe(['-l', 'ara', '--psm', '6', '-c', 'tessedit_write_images=0'], ar_png_rtl)}] | "
            f"DEFAULT_AUTO=[{_probe(['-l', 'ara', '-c', 'tessedit_write_images=0'], ar_png_auto)}] | "
            f"ARA_ENG_RTL=[{_probe(['-l', 'ara+eng', '-c', 'tessedit_write_images=0'], ar_png_rtl)}]"
        )
        pytest.fail(f"Optical benchmark failures: {report}\nDIAGNOSTIC: {diag}")
    assert report["overall_passed"] is True, f"Optical benchmark failures: {report}"
    for case in report["cases"]:
        assert case["temp_files_created"] == 0, f"{case['case']} leaked temp files"
        assert case["outbound_socket_attempts"] == 0
        assert case["passed"] is True, f"Case failed: {case}"
    assert all(report["resilience"].values()), f"Resilience checks failed: {report['resilience']}"
