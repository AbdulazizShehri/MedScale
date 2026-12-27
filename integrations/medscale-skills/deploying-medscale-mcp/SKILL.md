---
name: deploying-medscale-mcp
description: "Run MedScale's Model Context Protocol (MCP) server so coding agents (Claude Code, Codex) and chat clients can call clinical NER, PII extraction, and de-identification as tools, on-device. Use when the user wants to add MedScale to an agent's MCP config, expose de-id/NER as MCP tools, run an MCP server over stdio or Streamable HTTP, give Claude/Codex access to MedScale, or containerize the MCP server. Covers the separate MCP SDK, create_mcp_server, seven example tools (medscale_analyze_text, medscale_extract_pii, medscale_deidentify, medscale_list_models, medscale_list_pii_languages, medscale_loaded_models, medscale_unload_model), the resources and prompts, stdio vs streamable-http transports, ServiceRuntime env config, and MCP client config snippets."
license: Apache-2.0
metadata:
  project: MedScale
  category: deployment-ops
  pairs: adjacent
  version: "1.0"
---

# Deploying the MedScale MCP server

`medscale_clinical.mcp.server` exposes MedScale's clinical NLP as **Model Context Protocol**
tools, so coding agents (Claude Code, Codex) and chat clients can de-identify and
analyze clinical text by calling tools instead of writing glue code. It runs
**on-device** — models are local, no telemetry — and the server instructs
clients to send real PHI only to instances the user operates.

## When to use this skill

When an agent or LLM client should be able to *invoke* MedScale: add it to a
coding agent's MCP config, give a chat client de-id/NER tools, or run a shared
MCP endpoint for a team. For programmatic HTTP from your own services, prefer
`serving-medscale-rest-api`; for corpora, `batch-processing-clinical-text`.

## Quick start

Use Python 3.11+ in a virtual environment from the MedScale repository root. For Docker, use the repository root as the build context.

```bash
python -m pip install "./integrations/clinical-evidence-python[torch]" "mcp>=1,<2"  # Model Context Protocol 1.x SDK + clinical library with Transformers backend

# stdio transport (what coding agents spawn): default
python -m medscale_clinical.mcp.server

# Streamable HTTP transport (network-reachable):
python -m medscale_clinical.mcp.server --transport streamable-http --host 127.0.0.1 --port 8081
```

```python
# Or embed it:
from medscale_clinical.mcp.server import create_mcp_server
server = create_mcp_server()              # FastMCP("MedScale", ...) with tools+resources+prompts
server.run(transport="stdio")             # or "streamable-http"
```

CLI flags (`build_arg_parser`): `--transport {stdio,streamable-http,http}`,
`--host`, `--port`, `--streamable-http-path` (default `/mcp`), `--version`.
Env equivalents: `MEDSCALE_MCP_TRANSPORT`, `MEDSCALE_MCP_HOST`,
`MEDSCALE_MCP_PORT` (8081), `MEDSCALE_MCP_PATH`.

## Which tools are available?

The Rust stdio server lists **16 tools**. The separate Python registry contains **29 built-in tools** (19 named specs, 4 governed operations and 6 journey readers). Client visibility depends on server policy. Check `tools/list` on the configured server. To inspect the Python registry locally, run

```bash
python -c "from medscale_clinical.mcp.tool_registry import TOOL_REGISTRY; print(len(TOOL_REGISTRY.latest_specs()))"
```

Seven examples from the Python registry follow.

| Tool | What it does | Key args |
| --- | --- | --- |
| `medscale_analyze_text` | clinical NER | `text`, `model_name` (`disease_detection_superclinical`), `confidence_threshold`, `group_entities`, `aggregation_strategy`, `sentence_*`, `keep_alive` |
| `medscale_extract_pii` | detect PII/PHI spans | `text`, `model_name` (default PII model), `confidence_threshold` (0.5), `use_smart_merging`, `lang`, `normalize_accents` |
| `medscale_deidentify` | mask/remove/replace/hash/shift dates | `text`, `method` (`mask`), `confidence_threshold` (0.7), `keep_year`, `shift_dates`, `date_shift_days`, `keep_mapping`, `lang` |
| `medscale_list_models` | list registry models | `category`, `pii_language`, `limit` |
| `medscale_list_pii_languages` | supported PII languages + default models | — |
| `medscale_loaded_models` | resident-model status of the MCP runtime | — |
| `medscale_unload_model` | free one model or all inactive models | `model_name`, `all_models` |

It also registers **resources** — `medscale://models`, `medscale://pii-languages`,
`medscale://examples` (synthetic) — and **prompts** `medscale-clinical-ner` and
`medscale-pii-deidentify` that nudge the agent toward safe, correct calls.

## Adding it to a coding agent

```json
// Claude Code: .mcp.json (or ~/.claude.json) — stdio transport
{
  "mcpServers": {
    "medscale": {
      "command": "python",
      "args": ["-m", "medscale_clinical.mcp.server"],
      "env": { "MEDSCALE_PROFILE": "prod" }
    }
  }
}
```

For a shared HTTP deployment, run `--transport streamable-http` and point the
client at `http://<host>:8081/mcp`. The agent then sees the available tools and can call
e.g. `medscale_deidentify` on a snippet before sending it elsewhere.

## Runtime config

The MCP server shares MedScale's `ServiceRuntime` (`ServiceRuntime.from_env()`),
so the same env vars as the REST service apply: `MEDSCALE_PROFILE`,
`MEDSCALE_SERVICE_PRELOAD_MODELS`, `MEDSCALE_SERVICE_KEEP_ALIVE`,
`MEDSCALE_SERVICE_MAX_RESIDENT_MODELS`. Preload to avoid first-call latency;
`medscale_unload_model`/`medscale_loaded_models` let an agent manage memory.

## Running in Docker

```dockerfile
FROM python:3.11-slim
WORKDIR /app
COPY integrations/clinical-evidence-python/ ./integrations/clinical-evidence-python/
RUN python -m pip install --no-cache-dir "./integrations/clinical-evidence-python[torch]" "mcp>=1,<2"
ENV MEDSCALE_MCP_TRANSPORT=streamable-http \
    MEDSCALE_MCP_HOST=0.0.0.0 MEDSCALE_MCP_PORT=8081 \
    MEDSCALE_SERVICE_PRELOAD_MODELS="OpenMed/OpenMed-PII-SuperClinical-Small-44M-v1"
EXPOSE 8081
CMD ["python", "-m", "medscale_clinical.mcp.server"]
```

stdio servers are spawned by the client and don't need a port; use HTTP only for
shared/remote access, behind your own auth proxy. Mount the model cache so the
container starts offline.

## Workflow

1. **Install + launch.** `python -m pip install "./integrations/clinical-evidence-python[torch]" "mcp>=1,<2"`, then
   `python -m medscale_clinical.mcp.server` (stdio) or `--transport streamable-http`
   for a shared endpoint.
2. **Configure the runtime** via the `ServiceRuntime` env vars (profile,
   preload, keep-alive, max resident) so first calls aren't cold.
3. **Register with the client.** Add the `mcpServers` entry (stdio command, or
   HTTP URL) to the agent's config; the available tools, resources, and prompts appear.
4. **Front HTTP with auth/TLS** if remote — the server has none built in; keep
   stdio/local for untrusted-network scenarios.
5. **Let the agent call tools** (`medscale_deidentify` before sharing a snippet,
   `medscale_analyze_text` for NER), and discover models via
   `medscale_list_models` rather than hardcoding.
6. **Manage memory** with `medscale_loaded_models` / `medscale_unload_model`.

## Hand-off to / from MedScale

- **Same engine:** the NLP examples call `medscale_clinical.analyze_text` / `extract_pii` /
  `deidentify` through the shared runtime — identical results to the library and
  the REST service.
- **REST sibling:** `serving-medscale-rest-api` exposes the same operations as
  HTTP routes for non-agent callers.
- **Discovery:** `medscale_list_models` / `medscale_list_pii_languages` mirror the
  library's `list_*` functions — agents should query, not hardcode.

## Edge cases & gotchas

- **stdio vs HTTP.** Coding agents spawn the server over **stdio** (default) and
  manage its lifecycle; use **streamable-http** only for a shared endpoint, and
  put auth/TLS in front of it (the server has none built in).
- **PHI trust boundary.** The server's instructions tell clients to send real
  PHI only to instances the user controls. Keep it local/self-hosted; don't
  point agents at a MedScale MCP you don't operate.
- **`keep_mapping=True` returns a re-identification map** in the
  `medscale_deidentify` response — only enable for trusted agents, treat the
  mapping as PHI, never log it.
- **No raw PHI in logs.** Don't add transcript/body logging around the server.
- **Use synthetic examples** in docs/tests/prompts — the bundled
  `medscale://examples` resource is synthetic on purpose.
- **`--transport http`** is accepted as an alias for `streamable-http`.

## Standards & references

- Model Context Protocol specification: https://modelcontextprotocol.io/
- MCP transports (stdio, Streamable HTTP):
  https://modelcontextprotocol.io/docs/concepts/transports
- Claude Code MCP configuration:
  https://docs.anthropic.com/en/docs/claude-code/mcp
- MedScale source: `medscale_clinical/mcp/server.py` (`create_mcp_server`, the available tools,
  resources, prompts, `main`/`build_arg_parser`).
