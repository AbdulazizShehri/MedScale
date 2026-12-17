# Synthetic FHIR R4 Workspace & CLI Walkthrough

This self-contained example walks through a **2-minute local-first onboarding tour** using synthetic FHIR R4 data, the `medscale` `0.1.0` CLI, and the zero-dependency Python `medscale_clinical` package.

> **Synthetic Data Only:** Every subject name, identifier, date, and observation in [`synthetic-research-bundle.json`](synthetic-research-bundle.json) is fabricated for local testing. Never substitute real patient data or PHI.

## 1. Run the CLI Onboarding Tour

Install or extract the `medscale` `0.1.0` CLI from the [verified release](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0), then run:

### Windows (PowerShell)

```powershell
powershell -ExecutionPolicy Bypass -File examples/synthetic-fhir-workspace/run_cli_tour.ps1
# Or pass an explicit binary path:
powershell -ExecutionPolicy Bypass -File examples/synthetic-fhir-workspace/run_cli_tour.ps1 -MedscaleBin C:\path\to\medscale.exe
```

### macOS / Linux (Bash)

```bash
bash examples/synthetic-fhir-workspace/run_cli_tour.sh
# Or pass an explicit binary path:
MEDSCALE_BIN=/path/to/medscale bash examples/synthetic-fhir-workspace/run_cli_tour.sh
```

What this checks offline:
- `medscale --version`
- `medscale status --json` (confirms local-only, default-deny egress, and research-gate posture)
- `medscale capabilities --json` (inspects CLI/Desktop feature parity)
- `medscale packs card --model medscale/ner-anatomy-pubmed-v2-109m --json` (resolves a unified `medscale/<slug>` catalog alias with preserved upstream provenance)

## 2. Run the Zero-Dependency Python Toolkit Demo

No `pip install` of PyTorch, Hugging Face, or external APIs is required to run the synthetic catalog & de-identification recipe:

```bash
python examples/synthetic-fhir-workspace/run_python_deidentify.py
```

The script:
1. Summarizes resources inside [`synthetic-research-bundle.json`](synthetic-research-bundle.json).
2. Runs deterministic synthetic de-identification using `medscale_clinical.CustomRecognizer`, `medscale_clinical.normalize_label`, and `medscale_clinical.get_patterns_for_language`.
3. Searches the local [`third_party/medscale-model-catalog-v3/models.jsonl`](../../third_party/medscale-model-catalog-v3/models.jsonl) index using `medscale_clinical.search_models(...)` and prints unified `medscale/<slug>` catalog IDs alongside qualification tiers and licenses.

## 3. Open in MedScale Desktop

1. Launch **MedScale Desktop** (`v0.1.0`) and click **Try MedScale with sample data**.
2. Open **Projects**, create a synthetic workspace project, and import [`synthetic-research-bundle.json`](synthetic-research-bundle.json) under **Data** (or review the built-in sample workspace).
3. Inspect **Patients**, **Documents**, **Evidence**, **Models**, and **Exports** to review citations and FHIR disclosures locally.
