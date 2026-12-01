-- Install MedScale de-identification functions for PostgreSQL PL/Python.
--
-- Contract:
--   medscale_deidentify(text) -> text
--   medscale_deidentify_batch(text[]) -> SETOF text
--
-- Prerequisite: MedScale must be installed in the Python environment used by
-- PostgreSQL's plpython3u extension. Creating the extension normally requires
-- a PostgreSQL superuser. Re-running this migration replaces both functions.

BEGIN;

CREATE EXTENSION IF NOT EXISTS plpython3u;

CREATE OR REPLACE FUNCTION medscale_deidentify(input_text text)
RETURNS text
LANGUAGE plpython3u
STRICT
VOLATILE
PARALLEL UNSAFE
AS $medscale$
from medscale_clinical.integrations.postgres_plpython import deidentify_text

return deidentify_text(input_text, GD)
$medscale$;

CREATE OR REPLACE FUNCTION medscale_deidentify_batch(input_texts text[])
RETURNS SETOF text
LANGUAGE plpython3u
STRICT
VOLATILE
PARALLEL UNSAFE
AS $medscale$
from medscale_clinical.integrations.postgres_plpython import deidentify_batch

return deidentify_batch(input_texts, GD)
$medscale$;

COMMIT;
