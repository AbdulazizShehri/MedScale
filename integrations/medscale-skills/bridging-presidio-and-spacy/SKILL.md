---
name: bridging-presidio-and-spacy
description: "Combine MedScale clinical NLP with Microsoft Presidio, spaCy, or LangChain through MedScale's built-in interop adapter registry (medscale.interop). Covers the lazy adapter registry (available_adapters, get_adapter, adapter_spec), the presidio/spacy/langchain pip extras, and the verified callables — Presidio to_canonical/from_canonical/merge_with_medscale, the spaCy medscale_deid pipeline factory, and the LangChain create_redaction_runnable. Use when the user wants to add Presidio recognizers, embed MedScale PII detection in a spaCy pipeline, or use MedScale de-identification as a LangChain runnable. Pairs adjacent to the MedScale PII skills."
license: Apache-2.0
metadata:
  project: MedScale
  category: fhir-interop
  pairs: adjacent
  version: "1.0"
---

# Bridging Presidio, spaCy & LangChain

MedScale interoperates with the dominant PII/NLP ecosystems through a single,
**lazy** adapter registry: `medscale.interop`. Adapters live behind explicit
imports, so importing `medscale` never drags in Presidio, spaCy, or LangChain —
each is an optional extra you install only when you need that bridge.

## When to use

Reach for a bridge when:

- you already run **Microsoft Presidio** and want MedScale's clinical PII recall
  on top (or to feed MedScale spans back into Presidio's anonymizer);
- you have a **spaCy** pipeline and want MedScale PII spans on the `Doc`;
- you build **LangChain** chains and want to redact PHI *before* text reaches an
  LLM (the on-device guardrail in front of a cloud model);
- you need MedScale's de-identification reachable from an existing framework
  instead of rewriting the pipeline around `medscale.deidentify`.

## The lazy adapter registry (verified)

```python
import medscale.interop as interop

interop.available_adapters()
# ('cda', 'hl7v2', 'langchain', 'presidio', 'spacy')

spec = interop.adapter_spec("presidio")
# AdapterSpec(name='presidio', module='medscale.interop.presidio',
#             extra='presidio', description='Presidio RecognizerResult adapter')

mod = interop.get_adapter("presidio")        # imports medscale.interop.presidio
# Attribute access also works lazily:
medscale.interop.presidio                      # same module, imported on first touch
```

`available_adapters()` and `adapter_spec()` never import the adapter module, so
they are safe to call for discovery even without the extra installed.
`get_adapter(name)` (and attribute access) triggers the import — and the
adapter's own optional dependency.

Install only the extra you need:

```bash
pip install "medscale[presidio]"     # Presidio RecognizerResult adapter
pip install "medscale[spacy]"        # spaCy medscale_deid component
pip install "medscale[langchain]"    # LangChain redaction runnable
# cda and hl7v2 adapters ship in core (no extra) — see their own skills
```

## Presidio bridge (verified callables)

Module `medscale.interop.presidio` converts between Presidio
`RecognizerResult`s and MedScale canonical `PIIEntity`s, and merges both
detectors through MedScale's semantic-unit merger.

```python
from medscale.interop.presidio import (
    to_canonical,        # RecognizerResult(s) -> [PIIEntity]
    from_canonical,      # [PIIEntity] -> [RecognizerResult]  (needs presidio extra)
    merge_with_medscale,  # combine MedScale + Presidio spans, resolve overlaps
    PresidioAdapterConfig,
)
import medscale

text = "Dr. Smith called patient at 617-555-0123 on 2024-03-02."

# Presidio gives you RecognizerResults; MedScale gives PIIEntities.
medscale_spans = medscale.extract_pii(text).entities
presidio_results = analyzer.analyze(text=text, language="en")   # your Presidio analyzer

merged = merge_with_medscale(
    medscale_spans, presidio_results, text=text,
    config=PresidioAdapterConfig(preserve_presidio_labels=True),
)
# -> de-duplicated [PIIEntity]; overlaps resolved by score, length, MedScale-origin
```

Why merge instead of union: `merge_with_medscale` runs both detectors' spans
through `merge_entities_with_semantic_units`, so overlapping/adjacent detections
collapse into one correct span (e.g. `PHONE` from Presidio vs a partial MedScale
hit) rather than producing double redactions. Label mapping is built in
(Presidio `PHONE_NUMBER` ↔ MedScale `PHONE`, `US_SSN` ↔ `SSN`, etc.).

To push MedScale spans into Presidio's **anonymizer**, convert back:

```python
results = from_canonical(medscale_spans)        # [RecognizerResult]
anonymized = anonymizer.anonymize(text=text, analyzer_results=results)
```

## spaCy bridge (verified factory)

Module `medscale.interop.spacy_component` registers a spaCy pipeline factory
named **`medscale_deid`**. Add it to a pipeline and MedScale PII spans land on the
`Doc`.

```python
import spacy
import medscale.interop.spacy_component   # registers the @Language.factory

nlp = spacy.blank("en")
nlp.add_pipe("medscale_deid", config={
    "confidence_threshold": 0.5,
    "lang": "en",
    "target": "medscale_pii",     # doc.spans key
    "merge_ents": False,         # set True to also write doc.ents
    "alignment_mode": "expand",  # char->token alignment: strict|contract|expand
})

doc = nlp("Patient John Doe, MRN 12345, seen today.")
for span in doc.spans["medscale_pii"]:
    print(span.label_, span.text)
# raw char-offset spans also available on doc._.medscale_pii
```

`merge_ents=True` writes the spans into `doc.ents`, resolving overlaps with
spaCy's `filter_spans`. Use `MedScaleDeidComponent` / `MedScaleDeidConfig`
directly if you construct the component outside `add_pipe`.

## LangChain bridge (verified runnable)

Module `medscale.interop.langchain` exposes a `Runnable`-shaped redactor you drop
*in front of* an LLM step so PHI never leaves the device.

```python
from medscale.interop.langchain import (
    create_redaction_runnable, LangChainRedactionConfig,
)

redactor = create_redaction_runnable(
    config=LangChainRedactionConfig(method="mask", policy="hipaa_safe_harbor"),
    input_key="text",        # redact this key in a dict payload (optional)
    output_key="text",
)

chain = redactor | prompt | llm          # redact -> prompt -> model
chain.invoke({"text": "John Doe, MRN 12345, has type 2 diabetes."})
```

The transform redacts strings, LangChain `Document`s (`page_content`), lists,
tuples, and mapping payloads. Use `create_redaction_transform(...)` for the
dependency-light object (no `langchain-core` needed) and `.as_runnable()` when
you want the `RunnableLambda`. `LangChainRedactionConfig` forwards the full
`medscale.deidentify` surface (`method`, `policy`, `confidence_threshold`,
`keep_year`, `consistent`, `lang`, ...).

## Hand-off to / from MedScale

- **Into MedScale:** Presidio `RecognizerResult`s and (implicitly) spaCy text
  become MedScale `PIIEntity`s via the adapters; from there use the normal
  MedScale de-id/audit/policy skills.
- **Out of MedScale:** `from_canonical` → Presidio anonymizer; the spaCy
  component → downstream spaCy components; the LangChain runnable → any chain.
- The canonical object everywhere is `medscale.core.pii.PIIEntity`
  (`text`, `label`, `confidence`, `start`, `end`, `entity_type`, `metadata`).

## Edge cases & gotchas

- **Discovery is free; import is not.** Call `available_adapters()` /
  `adapter_spec()` to probe without installing the extra. Touching the module
  (`get_adapter`/attribute access) raises a clear `ImportError` telling you the
  extra to install if it is missing.
- **Offsets must match the same text.** `merge_with_medscale` and the spaCy
  alignment both assume all spans index the *same* string. De-identify or
  normalise once, up front; do not mix offsets from pre- and post-normalised
  text.
- **`alignment_mode="expand"`** (spaCy default here) snaps char spans out to
  token boundaries; use `"strict"` if you need exact char alignment and accept
  dropped spans that do not align.
- **LangChain redaction is a guardrail, not a guarantee.** Gate de-id quality
  with `medscale.eval` leakage gates (`evaluating-with-leakage-gates`) before
  trusting it in front of a cloud LLM.
- **Local-first holds across bridges.** MedScale inference stays on-device; only
  *your* downstream LLM/cloud step (if any) leaves the machine — which is
  exactly why you redact first.

## Standards & references

- Microsoft Presidio: https://microsoft.github.io/presidio/
- Presidio RecognizerResult: https://microsoft.github.io/presidio/api/analyzer_python/#presidio_analyzer.RecognizerResult
- spaCy custom pipeline components: https://spacy.io/usage/processing-pipelines#custom-components
- spaCy `Language.factory`: https://spacy.io/api/language#factory
- LangChain Runnable interface: https://python.langchain.com/docs/concepts/runnables/
