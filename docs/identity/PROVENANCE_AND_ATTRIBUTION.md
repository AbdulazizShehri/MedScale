# Provenance and Third-Party Attribution Ledger

**Last Updated:** 2026-11-30  
**First-Party License:** Apache License, Version 2.0 ([`LICENSE`](../../LICENSE))  
**Full Package & Notice Inventory:** [`THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md) · [`docs/legal/NOTICE_INVENTORY.md`](../legal/NOTICE_INVENTORY.md)

---

## 1. Authoritative Upstream Pins & Historical Origin

| Source | Revision / Tag | License | How Preserved in MedScale |
|---|---|---|---|
| `https://github.com/maziyarpanahi/openmed` | `v4.0.0` (`5b79cae5df6bc22b0fcdc799be480ee4ffc23c57`) | Apache-2.0 | Adapted source integrations under `integrations/{clinical-evidence-python,medscale-sdk-ts,medscale-sdk-go,medscale-kit-web,medscale-cross-platform,medscale-skills,medscale-enterprise}/` plus clean-room native Rust ports under `crates/medscale-{contracts,pack,clinical,fhir,storage,core,cli}/`; per-file `# Modified/Adapted from maziyarpanahi/openmed...` and `third_party/*/LICENSE\|NOTICE` preserved verbatim |
| `https://github.com/openmed-labs/openmed-agent` | `v1.0.3` (`ded6e57b5b93cb6dc849c8639662b381179697c7`) | Apache-2.0 (`README.md` + `LICENSE`) | Provenance-pinned agent governance spec; open offline agent governance modules reside in `openmed/agent/` within `5b79cae5` |
| Historical v3 Python snapshot | `3e2323288ec551157c0b943b331f399ef1434649` | Apache-2.0 | Recorded in [`integrations/clinical-evidence-python/UPSTREAM.md`](../../integrations/clinical-evidence-python/UPSTREAM.md) |
| Pinned read-only Model Catalog | `ea920f36fadd7b45935247d639f0ffa1ef493b23` (`models.jsonl`) | Metadata Apache-2.0; weights governed per model card | Byte-identical `2,266`-entry catalog (`3,057,702` bytes, `sha256:805e79f7db5514cf308c6deffa67d72c4ce9a59bf4e54487d2783eecbb1e34ab`) at [`third_party/medscale-model-catalog-v3/models.jsonl`](../../third_party/medscale-model-catalog-v3/models.jsonl) preserving `OpenMed/...` `repo_id` lookup strings alongside deterministic `medscale_catalog_id` aliases (`medscale/...`) and `display_name` labels; MedScale does not claim authorship of upstream third-party model weights |

One-time historical source import scripts (`scripts/vendor_openmed_*.py`) and transitional `docs/openmed/` notes were retired during repository identity consolidation once every eligible capability was integrated, natively tested across CI platforms, and audited under `scripts/audit_medscale_identity.py --strict`.

---

## 2. Clean-Room & Algorithmic Attribution

- **DICOM Part 10 PS3.15 (`crates/medscale-pack/src/dicom_v4.rs`):** Pure-Rust NEMA DICOM Part 10 Explicit/Implicit VR Little Endian implementation, HMAC `2.25.<u128>` UID remap, SR text scrubbing, Safe Private creator block retention (`(gggg,0010-00ff)` -> `(gggg,ee00-eeff)`), and pixel blackout (`(0028,0301)` `BurnedInAnnotation`). Zero GPL or proprietary DICOM dependencies linked.
- **53 Deterministic Identifier Validators (`crates/medscale-pack/src/identifier_validators.rs`):** Clean-room Rust implementations of statutory public checksum grammars (ISO 7064 Mod 11-2 ORCID, ISO 3779 VIN, Luhn IMEI/Saudi ID/Iqama/Personnummer/UAE ID, Verhoeff Aadhaar/My Number, Mod-97 NIR/IBAN, Mod-11 Fodselsnummer/HKID/RUT/CUIT, CMS MBI, etc.).
- **Compositional UCUM, TNM, HGVS/PGx & TIMEX3 (`crates/medscale-fhir/src/units/ucum_v4.rs`, `crates/medscale-clinical/src/clinical_nlp_v4.rs`):** Clean-room deterministic parsers without proprietary SNOMED CT, CPT, or full UMLS releases.
- **Bundled Permissive Assets:** `medspaCy ConText` (`Apache-2.0`), `hijridate` 2.6.0 (`MIT`, Mohammed Alshehri), `py-nepali` 1.2.0 (`MIT`), `ARX` / `DataProfiler` (`Apache-2.0`), `Presidio` patterns (`MIT`), `KServe V2` (`Apache-2.0`), `ICU 57.1` grapheme break rules (`ICU`), `baijiaxing` surnames (`CC0-1.0`), `Slint` (`LicenseRef-Slint-Royalty-free-2.0`), and `Inter` + `JetBrains Mono` typography (`OFL-1.1`).

---

## 3. Quarantined Components (`BLOCKED_EXTERNAL_RIGHTS`)

1. **`openmed-labs/synthvision` & `openmed-labs/welna`:** Excluded (`license: null` on upstream metadata).
2. **Copyleft / Proprietary Libraries:** `extract-msg` (`GPL-3.0`, refused by `refuse_outlook_msg_gpl3`), `sdcMicro` (`GPL-2.0-or-later`), `MedCAT` (`Elastic-License-2.0`), `Aksharamukha` (`AGPL-3.0`), and `com.google.mlkit` (Proprietary).
3. **DUA Corpora & Restricted Terminologies:** `i2b2`, `n2c2`, `SHAC`, `MADE`, `THYME`, `MedNLI`, `MIMIC-III/IV`, `SHIELD`, `RadGraph`, `BioRED`, `CBLUE`, `MasakhaNER`, `SNOMED CT`, `CPT`, `UMLS`, and full `LOINC` releases remain refused offline (`validate_dua_dataset_path`, `check_restricted_terminology_bundle`, `ground_clinical_term_offline`).
