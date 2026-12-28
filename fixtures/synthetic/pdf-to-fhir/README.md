# Synthetic PDF to FHIR R4 and OMOP CDM 5.4

These are fabricated test inputs and expected results. No clinical use. Never add real identifiers. The fixed seven-day shift is a reproducible test convention, unsuitable for production privacy protection.

| Case | Input | Original date | Expected date | Pulse / glucose / insulin |
| --- | --- | --- | --- | --- |
| [English](en/input.pdf) | PDF text | 2025-03-01 | 2025-03-08 | 72 / 98 / 12 |
| [Arabic](ar/input.pdf) | Raster OCR, Arabic-Indic digits | 29 Ramadan 1446 (2025-03-29) | 7 Shawwal 1446 (2025-04-05) | 81 / 104 / 21 |
| [Mixed](mixed/input.pdf) | Raster OCR, bidirectional drug and unit text | 8 Shawwal 1446 (2025-04-06) | 15 Shawwal 1446 (2025-04-13) | 76 / 112 / 12 |

Read the six body fields in display order. Ignore page furniture and join labels to values with a colon and space as in input.txt. Preserve logical Unicode order. Replace only the name and test identifier with [NAME] and [ID]. Shift the encounter date by seven civil days using Umm al-Qura for Arabic dates. Keep the original numeral style in expected.txt. Preserve the pulse, glucose and dose lines exactly, especially 12 versus 21. Normalize numeric quantities and dates for export.

Each fhir-r4.json is a collection with local UUID references. Each omop-5.4.json is a projection of MEASUREMENT and DRUG_EXPOSURE rows. Synthetic person keys 1–3 assume a parent fixture. Concept 0 means unmapped. Preserve the source codes and dose instruction. No demographics, vocabulary mappings or dispensed quantities are inferred.

Run python verify.py here to check hashes and expected-result consistency. To compare normalized adapter output, run python verify.py /path/to/results with en, ar and mixed subfolders containing expected.txt, fhir-r4.json and omop-5.4.json. The comparator expects deterministic IDs and array order. It does not run OCR, a clinical pipeline, a FHIR validator or an OMOP database load.

## Optional OCR failure reproduction

Run `python ocr_probe.py` after installing Tesseract 5.5.2 with ara and eng language data, pypdfium2 5.16.1 and Pillow 13.0.0. It renders each PDF at 4x, uses page segmentation mode 6 and checks full field lines after normalizing decimal digits, spacing and bidirectional controls. Order differences and merged lines count as mismatches. Exit 1 indicates a mismatch.

The Apple Silicon reference run matched 6/6 English, 0/6 Arabic and 2/6 mixed fields. In particular, OCR emitted 6 units for the Arabic 21-unit line. The mixed 12-unit line retained its number but changed word order. Preserve the original fixtures. Never infer a corrected dose from these results. This is a standalone Tesseract diagnostic, not a MedScale application or clinical accuracy result.
