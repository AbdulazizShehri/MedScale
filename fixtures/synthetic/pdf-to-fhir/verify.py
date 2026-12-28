"""Compare fixture outputs or a candidate output directory. Python 3.11+."""
from pathlib import Path
import hashlib
import json
import sys

ROOT = Path(__file__).resolve().parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT
if not __debug__:
    raise RuntimeError("Run without -O so assertions are enabled")

for case, date, heart, glucose, units in [
    ("en", "2025-03-08", 72, 98, 12),
    ("ar", "2025-04-05", 81, 104, 21),
    ("mixed", "2025-04-13", 76, 112, 12),
]:
    src, dst = ROOT / case, OUT / case
    pdf = (src / "input.pdf").read_bytes()
    assert hashlib.sha256(pdf).hexdigest() == json.loads(
        (ROOT / "sha256.json").read_text(encoding="utf8")
    )[case], case
    original = (src / "input.txt").read_text(encoding="utf8").splitlines()
    clean = (dst / "expected.txt").read_text(encoding="utf8").splitlines()
    assert clean == (src / "expected.txt").read_text(encoding="utf8").splitlines()
    assert original[3:] == clean[3:] and len(clean) == 6
    outputs = {}
    for filename in ["fhir-r4.json", "omop-5.4.json"]:
        outputs[filename] = json.loads((dst / filename).read_text(encoding="utf8"))
        assert outputs[filename] == json.loads((src / filename).read_text(encoding="utf8"))
    for row in original[:3]:
        assert row.split(": ", 1)[1] not in json.dumps([clean, outputs], ensure_ascii=False)
    entries = outputs["fhir-r4.json"]["entry"]
    patient, pulse, lab, med = [entry["resource"] for entry in entries]
    assert patient["resourceType"] == "Patient"
    for record in [pulse, lab, med]:
        assert record["subject"]["reference"] == entries[0]["fullUrl"]
        assert record["effectiveDateTime"] == date
    omop = outputs["omop-5.4.json"]
    for resource, row, code, value, unit in zip(
        [pulse, lab], omop["measurement"], ["8867-4", "2339-0"],
        [heart, glucose], ["/min", "mg/dL"], strict=True
    ):
        assert resource["code"]["coding"][0]["code"] == row["measurement_source_value"] == code
        assert resource["valueQuantity"]["value"] == row["value_as_number"] == value
        assert resource["valueQuantity"]["code"] == row["unit_source_value"] == unit
        assert row["measurement_date"] == date
    dose = med["dosage"][0]["doseAndRate"][0]["doseQuantity"]
    assert dose["value"] == units and dose["code"] == "[iU]"
    drug = omop["drug_exposure"][0]
    assert drug["sig"] == f"Insulin {units} units"
    assert drug["drug_exposure_start_date"] == drug["drug_exposure_end_date"] == date
    print(case, "OK")
