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
import copy
import json
from pathlib import Path

fixture_path = Path("integrations/medscale-skills/synthetic-clinical-research/fixtures/synthetic_clinical_trial_fixture.json")
data = json.loads(fixture_path.read_text(encoding="utf-8"))
protocol = data["protocol"]
patient = data["synthetic_patient_sample"]

def evaluate_synthetic_screening(proto: dict, pt: dict) -> dict:
    """Three valued evaluation. Missing evidence is unknown, never a pass."""
    failed: list[str] = []
    unknown: list[str] = []
    labs = pt.get("labs") if isinstance(pt.get("labs"), dict) else {}

    age = pt.get("age")
    if not isinstance(age, (int, float)) or isinstance(age, bool):
        unknown.append("age_between_18_and_75")
    elif not proto["minimum_age"] <= age <= proto["maximum_age"]:
        failed.append("age_between_18_and_75")

    conditions = pt.get("conditions")
    if not isinstance(conditions, list):
        unknown.append("type_2_diabetes_diagnosis")
    elif proto["target_condition"] not in conditions:
        failed.append("type_2_diabetes_diagnosis")

    hba1c = labs.get("hba1c")
    if not isinstance(hba1c, (int, float)) or isinstance(hba1c, bool):
        unknown.append("hba1c_between_7_and_10")
    elif not 7.0 <= hba1c <= 10.0:
        failed.append("hba1c_between_7_and_10")

    egfr = labs.get("egfr")
    if not isinstance(egfr, (int, float)) or isinstance(egfr, bool):
        unknown.append("egfr_at_least_30")
    elif egfr < 30.0:
        failed.append("egfr_at_least_30")

    pregnancy = pt.get("pregnancy_status")
    if not isinstance(pregnancy, bool):
        unknown.append("not_pregnant")
    elif pregnancy:
        failed.append("not_pregnant")

    allergy = pt.get("known_allergy_to_test_compound")
    if not isinstance(allergy, bool):
        unknown.append("no_known_allergy_to_test_compound")
    elif allergy:
        failed.append("no_known_allergy_to_test_compound")

    return {
        "eligible": not failed and not unknown,
        "failed_criteria": failed,
        "unknown_criteria": unknown,
    }

result = evaluate_synthetic_screening(protocol, patient)
assert result == data["expected_evaluation"], result

no_conditions = copy.deepcopy(patient)
no_conditions["conditions"] = []
assert evaluate_synthetic_screening(protocol, no_conditions) == {
    "eligible": False,
    "failed_criteria": ["type_2_diabetes_diagnosis"],
    "unknown_criteria": [],
}

pregnant = copy.deepcopy(patient)
pregnant["pregnancy_status"] = True
assert evaluate_synthetic_screening(protocol, pregnant) == {
    "eligible": False,
    "failed_criteria": ["not_pregnant"],
    "unknown_criteria": [],
}

missing_egfr = copy.deepcopy(patient)
del missing_egfr["labs"]["egfr"]
assert evaluate_synthetic_screening(protocol, missing_egfr) == {
    "eligible": False,
    "failed_criteria": [],
    "unknown_criteria": ["egfr_at_least_30"],
}

too_young = copy.deepcopy(patient)
too_young["age"] = 10
assert evaluate_synthetic_screening(protocol, too_young)["failed_criteria"] == ["age_between_18_and_75"]

wrong_condition = copy.deepcopy(patient)
wrong_condition["conditions"] = ["I10"]
assert evaluate_synthetic_screening(protocol, wrong_condition)["failed_criteria"] == ["type_2_diabetes_diagnosis"]
print("PASS", result)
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
