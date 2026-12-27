"""Optional synthetic OCR probe. A mismatch exits nonzero, including a missing dose."""
from pathlib import Path
import json
import subprocess
import tempfile
import unicodedata

import pypdfium2 as pdf


def norm(s):
    return " ".join("".join(str(unicodedata.decimal(c)) if c.isdecimal() else c
                           for c in s if unicodedata.category(c) != "Cf").split())


def fields(path):
    return [line.split(": ", 1)[1] for line in path.read_text(encoding="utf8").splitlines()]


def probe(case, temporary):
    folder = Path(__file__).resolve().parent / case
    with pdf.PdfDocument(str(folder / "input.pdf")) as doc:
        image = temporary / (case + ".png")
        doc[0].render(scale=4).to_pil().save(image)
    output = subprocess.check_output(
        ["tesseract", str(image), "stdout", "-l", "ara+eng", "--psm", "6"]
    ).decode("utf8")
    lines = [norm(line) for line in output.splitlines()]
    values = fields(folder / "input.txt")
    keys = ["name", "test_id", "date", "pulse", "glucose", "dose"]
    # A complete normalized field must occur on one line. Never repair the OCR here.
    return {k: norm(v) in lines for k, v in zip(keys, values, strict=True)}


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        results = {case: probe(case, Path(temp)) for case in ("en", "ar", "mixed")}
    print(json.dumps(results, indent=2))
    raise SystemExit(int(not all(all(row.values()) for row in results.values())))
