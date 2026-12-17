#!/usr/bin/env bash
set -euo pipefail

MEDSCALE_BIN="${MEDSCALE_BIN:-medscale}"

echo "=== CLI Version ==="
"${MEDSCALE_BIN}" --version

echo "=== Runtime Status (JSON) ==="
"${MEDSCALE_BIN}" status --json

echo "=== Capabilities Parity (JSON) ==="
"${MEDSCALE_BIN}" capabilities --json

echo "=== Catalog Alias Resolution (medscale/ner-anatomy-pubmed-v2-109m) ==="
"${MEDSCALE_BIN}" packs card --model medscale/ner-anatomy-pubmed-v2-109m --json

echo "PASS: MedScale CLI onboarding tour completed."
