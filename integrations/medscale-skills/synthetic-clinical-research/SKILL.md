---
name: synthetic-clinical-research
description: "Executes reproducible, privacy-first synthetic clinical research workflows using non-patient test fixtures and MedScale extracted facts. Use when evaluating trial criteria matching, validating synthetic surrogate generation, or testing retrospective research pipelines offline without real PHI. Trigger keywords: synthetic clinical research, synthetic trial fixture, surrogate research, non-clinical evaluation, reproducible research. Pairs after MedScale and after parsing-trial-eligibility to benchmark screening logic against deterministic synthetic cohorts."
license: Apache-2.0
metadata:
  project: MedScale
  category: research-genomics
  pairs: after
  version: "1.0"
---

# Reproducible synthetic clinical research & trial screening

This skill provides a reproducible workflow for running **synthetic clinical research** evaluations using non-patient test fixtures and **MedScale** extracted clinical entities. It enables deterministic offline testing of trial eligibility screening, cohort phenotyping, and surrogate evaluation without handling real Protected Health Information (PHI).

All data used in this workflow must be **invented or algorithmically generated synthetic data**.

## When to use

- You need to test or benchmark trial eligibility matching logic offline using a reproducible synthetic fixture.
- You want to validate that your research pipeline runs deterministically without network calls or cloud dependencies.
- You are constructing test suites for clinical decision support or research pipelines where real patient data cannot be used.

## Quick start

Load the synthetic trial protocol and evaluate a synthetic patient fixture:

```python
import json
from pathlib import Path

# Load synthetic fixture from the skill's fixture folder
fixture_path = Path("integrations/medscale-skills/synthetic-clinical-research/fixtures/synthetic_clinical_trial_fixture.json")
data = json.loads(fixture_path.read_text(encoding="utf-8"))

protocol = data["protocol"]
patient = data["synthetic_patient_sample"]

def evaluate_synthetic_screening(proto: dict, pt: dict) -> dict:
    """Evaluate a synthetic patient against trial protocol criteria."""
    passed_inclusions = []
    failed_exclusions = []

    # Check age & sex gates
    if not (proto["minimum_age"] <= pt["age"] <= proto["maximum_age"]):
        passed_inclusions.append(False)
    if proto["eligible_sex"] != "ALL" and pt["sex"] != proto["eligible_sex"]:
        passed_inclusions.append(False)

    # Check HbA1c criterion
    hba1c = pt["labs"].get("hba1c", 0.0)
    if 7.0 <= hba1c <= 10.0:
        passed_inclusions.append(True)
    else:
        passed_inclusions.append(False)

    # Check eGFR exclusion (eGFR < 30)
    egfr = pt["labs"].get("egfr", 100.0)
    if egfr < 30.0:
        failed_exclusions.append("eGFR < 30 mL/min/1.73m2")

    is_eligible = all(passed_inclusions) and len(failed_exclusions) == 0
    return {
        "patient_id": pt["patient_id"],
        "trial_id": data["study_id"],
        "eligible": is_eligible,
        "failed_exclusions": failed_exclusions,
    }

result = evaluate_synthetic_screening(protocol, patient)
assert result["eligible"] is True
```

## Workflow

1. **Load Fixture**: Read the synthetic trial definition (`synthetic_clinical_trial_fixture.json`) containing inclusion/exclusion rules and patient facts.
2. **Extract Facts**: Map patient conditions, medications, and labs extracted via `medscale.analyze_text` into standardized codes (`coding-icd10`, `normalizing-rxnorm`, `mapping-loinc`).
3. **Execute Gates**: Check numeric age, sex, and lab ranges deterministically against protocol bounds.
4. **Audit Safety**: Confirm that zero real patient identifiers exist in inputs or outputs using `medscale.core.pii_i18n` or `auditing-safe-harbor-checklist`.
5. **Verify Parity**: Compare the screening outcome against `expected_evaluation` in the fixture.

## Hand-off to / from MedScale

- **From `parsing-trial-eligibility`.** Takes structured criteria rules and applies them to synthetic test cohorts.
- **From `generating-synthea-data`.** Evaluates clinical trial eligibility logic across synthetic Synthea patient populations.
- **To `authoring-model-cards`.** Records evaluation benchmarks and pass rates for model cards without exposing sensitive data.

## Edge cases & gotchas

- **Synthetic Data Only**: Never substitute real patient notes or production MRNs into research test fixtures.
- **Deterministic Checksums**: Keep fixture structures versioned and deterministic so CI pipelines yield reproducible pass/fail verdicts across runs.
- **Three-Valued Screening**: Missing patient facts must yield `unknown` rather than assumed `pass` or `fail`.

## Standards & references

- ClinicalTrials.gov Protocol Section Data Element Definitions — https://clinicaltrials.gov/policy/protocol-definitions
- MedScale Synthetic Data & Privacy Guidelines — `generating-synthetic-surrogates`
- Open Agent Skills Spec — https://agentskills.io
