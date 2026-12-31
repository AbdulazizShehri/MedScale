# Arabic clinical privacy challenge v1

A deterministic developer stress test for field masking and measurement retention. Synthetic only. This is a disclosed template set, not a sealed holdout or a clinical validation. Do not enter real data.

## Reproduce

Use a local checkout and Python 3.11. Run from this directory. Each command emits JSON. The CLI mode starts one process per note. This measures output quality, not inference speed.

```sh
python compare.py regex
python compare.py cli --exe /absolute/path/to/medscale
python -m pip install presidio-analyzer==2.2.366 spacy==3.8.21 phonenumbers==9.0.46
python -m pip install https://github.com/explosion/spacy-models/releases/download/en_core_web_sm-3.8.0/en_core_web_sm-3.8.0-py3-none-any.whl
python compare.py presidio
python compare.py spacy
```

## Scope

10,000 distinct synthetic notes use five fixed Arabic wording styles (standard, Gulf, Egyptian, Levantine and Maghrebi), three digit families, Arabic names, Saudi test phone formats, a fixed checksum test ID, numeric Hijri or Gregorian dates and English medication text. Each style contributes 2,000 notes. Every tenth note deliberately lacks a name label. Those 1,000 notes are in the standard Arabic group. Do not interpret differences between groups as dialect effects. Names and field shapes repeat, and the notes are correlated. Five phrases do not establish dialect coverage.

Each note has four identifiers and four clinical values. A name leaks when an original name token remains in the first field. A numeric field leaks when a digit remains after its field marker and before the Arabic comma. Missing markers make measurement scoring conservative and may confound identifier scoring. Clinical loss means the original pulse, blood pressure, dose or HbA1c string was absent in its labeled field. This is a literal preservation test, not semantic equivalence. Review raw examples before using these scores.

The regex comparator replaces all Unicode digit runs. Presidio uses its English analyzer with en_core_web_sm, no Arabic model or Saudi custom recognizers. The standalone spaCy comparator masks PERSON, DATE, CARDINAL, GPE and ORG. It is a simple entity baseline, not a clinical privacy product. All comparisons are configuration-specific. No superiority or regulatory claims follow.

## Apple Silicon baseline

| Configuration | Notes with an identifier left | Notes with clinical loss | Lost values out of 40,000 |
| --- | ---: | ---: | ---: |
| MedScale v0.1.0 saudi_pdpl | 10,000 | 0 | 0 |
| Digit replacement | 10,000 | 10,000 | 40,000 |
| Presidio (English) | 7,979 | 656 | 687 |
| spaCy (English) | 10,000 | 9,971 | 19,117 |

The v0.1.0 CLI left Arabic name tokens in every case, phone digits in 6,665 cases and date digits in 8,332. All synthetic national IDs were masked. The reference CLI archive was medscale-0.1.0-aarch64-apple-darwin.tar.gz, SHA-256 375142f742dcd47313cc39d0d2e7a38523745840d4973a029b09920adde6d375. Results here are aggregated only. Synthetic names, numbers and combinations are invented for this test.

## Candidate test on Apple Silicon

Run `python compare.py batch --exe /absolute/path/to/medscale` to process all 10,000 notes in order with explicit line limits. The harness requires a successful policy receipt for every item. The release CLI returned the same aggregate results in both individual and batch modes.

The local debug CLI containing the three Rust files from PR #598 (db1a5b095d030c0e9682c5b33027fc2c5f8de758, executable SHA-256 d20258304f3d61083f868a5f6fe58ed5e7038357b107480d9c4cabc396e7aae7) returned 10,000 verified receipts. The candidate left names in 1,000 cases, all lacking name labels. No tested date, mobile or national ID digits remained and all 40,000 selected values were retained. See candidate-batch.json.

The scanner is intentionally limited to explicit field contexts. It does not resolve general Arabic narrative names. These are development results on disclosed examples. Do not use these tools on patient records or interpret a valid receipt as proof that every identifier was removed.
