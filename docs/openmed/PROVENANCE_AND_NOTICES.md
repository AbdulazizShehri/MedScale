# OpenMed & Third-Party Provenance and Notices

**Last Updated:** 2026-11-29  
**First-Party License:** Apache License, Version 2.0 ([`LICENSE`](../../LICENSE))

---

## 1. Authoritative Upstream Pins

| Source | Commit / Tag | License | How Consumed in MedScale |
|---|---|---|---|
| `https://github.com/maziyarpanahi/openmed` | `v4.0.0` (`5b79cae5df6bc22b0fcdc799be480ee4ffc23c57`) | Apache-2.0 | Authorized source transplant into `integrations/clinical-evidence-python/`, `integrations/medscale-sdk-ts/`, `integrations/medscale-sdk-go/`, `integrations/medscale-kit-web/`, `integrations/medscale-cross-platform/`, `integrations/medscale-enterprise/`, `integrations/medscale-skills/`, plus clean-room native Rust ports in `crates/medscale-{contracts,pack,clinical,fhir,storage,core,cli}` |
| `https://github.com/openmed-labs/openmed-agent` | `v1.0.3` (`ded6e57b5b93cb6dc849c8639662b381179697c7`) | Apache-2.0 | Provenance-pinned agent governance spec (open offline modules reside in `openmed/agent/` within `5b79cae5`) ported into `medscale-clinical`, Core `MedAgent`, CLI `med-agent`, and Desktop UI |
| `third_party/medscale-model-catalog-v3/models.jsonl` | `ea920f36fadd7b45935247d639f0ffa1ef493b23` | Catalog metadata Apache-2.0; per-weight licenses governed upstream | Byte-identical `2,266`-entry catalog snapshot (`3,057,702` bytes, `sha256:805e79f7db5514cf308c6deffa67d72c4ce9a59bf4e54487d2783eecbb1e34ab`) preserving `OpenMed/...` `repo_id` lookup strings |

---

## 2. Clean-Room & Algorithmic Provenance Beyond `THIRD_PARTY_NOTICES.md`

- **DICOM Part 10 PS3.15 (`crates/medscale-pack/src/dicom_v4.rs`):** Written in clean-room safe Rust implementing public NEMA DICOM Part 10 Explicit/Implicit VR Little Endian encoding, UID remapping (`2.25.<u128>`), SR text scrubbing, Safe Private creator block retention (`(gggg,0010-00ff)` -> `(gggg,ee00-eeff)`), and pixel blackout (`(0028,0301)` `BurnedInAnnotation` update). No external GPL/proprietary DICOM toolkit is linked.
- **53 Deterministic Identifier Validators (`crates/medscale-pack/src/identifier_validators.rs`):** Clean-room Rust implementations of public statutory national/clinical checksum specifications (ISO 7064 Mod 11-2 ORCID, ISO 3779 VIN, Luhn IMEI/SA ID/Personnummer/UAE ID, Verhoeff Aadhaar/My Number, Mod-97 NIR/IBAN, Mod-11 Fodselsnummer/HKID/RUT/CUIT, CPIC/CMS MBI grammar, etc.).
- **Compositional UCUM, TNM, HGVS/PGx & TIMEX3 (`crates/medscale-fhir/src/units/ucum_v4.rs`, `crates/medscale-clinical/src/clinical_nlp_v4.rs`):** Clean-room deterministic parsers referencing public UCUM, AJCC 8th-ed structural patterns, HGVS nomenclature syntax, and CPIC public allele naming conventions without bundling proprietary SNOMED CT, CPT, or full UMLS releases.
- **Permissive Calendar & NLP Assets:** MIT `hijridate` (`hijri_umm_al_qura.json`), MIT `py-nepali` (`bikram_sambat.json`), Apache-2.0 `medspaCy ConText` rules (`context_rules.yaml.json`), Apache-2.0 `ARX` / `DataProfiler` risk models, MIT `Presidio` patterns, Apache-2.0 `KServe V2`, ICU 57.1 grapheme rules, CC0-1.0 `baijiaxing`, and SIL OFL 1.1 `Inter` + `JetBrains Mono` typography — all preserved verbatim in root [`THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md) and [`docs/legal/NOTICE_INVENTORY.md`](../legal/NOTICE_INVENTORY.md).

---

## 3. Quarantined Components (`BLOCKED_EXTERNAL_RIGHTS`)

1. **`openmed-labs/synthvision` & `openmed-labs/welna`:** Excluded because upstream GitHub repository metadata carries `license: null` (no explicit open-source grant).
2. **Copyleft / Non-OSI Libraries:** `extract-msg` (`GPL-3.0`), `sdcMicro` (`GPL-2.0-or-later`), `MedCAT` (`Elastic-License-2.0`), `Aksharamukha` (`AGPL-3.0`), and `com.google.mlkit` (Proprietary).
3. **DUA Corpora & Restricted Terminologies:** `i2b2`, `n2c2`, `SHAC`, `MADE`, `THYME`, `MedNLI`, `MIMIC-III/IV`, `SHIELD`, `RadGraph`, `BioRED`, `CBLUE`, `MasakhaNER`, `SNOMED CT`, `CPT`, `UMLS`, and full `LOINC` releases remain excluded and refused offline (`validate_dua_dataset_path`, `check_restricted_terminology_bundle`, `ground_clinical_term_offline`).
