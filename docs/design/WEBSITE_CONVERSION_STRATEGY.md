# MedScale Website — Conversion & Adoption Strategy

**Primary Goal:** Help visitors understand what MedScale does in `< 5` seconds and convert qualified evaluators into verified installer downloads (`v0.1.0-beta.1`), CLI/SDK trials, or GitHub contributors — without exaggerated hype or friction.

---

## 1. Conversion Funnels by Visitor Intent

### Track 1: First-Time Desktop Evaluator (Clinician, Student, Researcher, Analyst)
- **Entry (`/` Hero):** Immediate clarity — *"A new scale of health intelligence. Free, open-source clinical workspace & local AI app for Windows, macOS, and Linux."*
- **Primary Action:** **"Download MedScale"** directly routes to OS/architecture-matched installer on `/download/` (or triggers platform card inline).
- **Objection Handling Before Click:**
  - *Cost/Login:* Stated immediately — free, Apache-2.0, zero account required.
  - *Data Safety:* Interactive Privacy studio preview + clear offline posture (`0` remote uploads by default).
  - *Unsigned Binary Friction:* Honest, proactive walkthrough for Windows SmartScreen (`More info -> Run anyway`) and macOS ad-hoc Gatekeeper approval (`Open Anyway`) alongside copyable SHA-256 checksums — turning beta warning screens from abandonment triggers into transparency signals.

### Track 2: ML / Biomedical Data Scientist
- **Entry (`/`, `/models/`, `/research/`):** Interactive `ModelExplorer` showing exact verified runtimes (`1,473` executed catalog rows + `1,477` checkpoints across `7` runtime families), hardware bounds (`1 GiB` signed Pack cap), and Research OS (DuckDB/Polars/Arrow/R).
- **Action:** Copyable single-line CLI command in the inspector (`medscale packs card --repo-id <id> --json`) or download Desktop to browse locally.

### Track 3: Software & AI Systems Engineer
- **Entry (`/developers/`, `/developers/cli/`, `/developers/api-mcp/`, `/developers/sdks/`):** Real multi-tab `DeveloperWorkbench` (CLI, HTTP JSON, MCP tool config, Python, TypeScript, Go) plus objective Rust benchmark comparisons (`35.999 ms` CLI cold start vs `8,724.916 ms` Python, `11.69 MB` RAM).
- **Action:** Direct GitHub source navigation, CLI tarball install with checksums, or MCP server integration into Claude Code / Codex / OpenCode.

### Track 4: Arabic-Speaking & Regional PDPL Evaluators
- **Entry (`/ar/`, `/ar/privacy/`, `/ar/models/`, `/ar/download/`):** Native Arabic RTL storefront highlighting Saudi PDPL redaction policy presets, Gregorian date shifting, RTL FSI/PDI bidi safety, Arabic speech recognition (`FLEURS ar_eg`), and truthful disclosure of current neural model Pack limits.

---

## 2. Structural Download Conversion Mechanics

1. **Zero Dead Ends:** Every product, solution, developer, privacy, and documentation page ends with a restrained contextual band pointing cleanly toward `/download/` or the relevant SDK/CLI quickstart.
2. **Preserve Release Gate Integrity:** `release.ts` fails closed if a release tag or platform fails checksum/signature metadata checks — the UI never invents a fallback binary or hides platform caveats.
3. **Lightweight First-Run Bridge:** On `/download/`, post-click guidance shows the 3 immediate actions inside MedScale (`Explore the bundled Synthetic Workspace`, `Open Command Palette Ctrl/Cmd+K`, `Configure local model cache`) so evaluators succeed in their first two minutes.
