# MedScale Website — Feature Coverage Matrix

Maps verified engineering surfaces in `D:\MedScale` (`v0.1.0-beta.1` checkpoint `31bc1308`) to website demonstrations, visual captures, and source-of-truth proof checks.

---

## 1. Homepage Sections (`A`–`L`) Coverage

| Section | Title / Domain | Interactive Component | Real Proof / Screenshot Used |
|---|---|---|---|
| **A** | Hero — *A new scale of health intelligence.* | Above-the-fold Download CTA + Explore CTA + GitHub link + framed Desktop view | `home-dark.webp` / `home-light.webp` + `SoftwareApplication` JSON-LD |
| **B** | The MedScale Ecosystem | `AuthorityLattice` accessible SVG data-flow architecture | `11` Rust crates, `7` surfaces, `1` local authority boundary |
| **C** | Interactive Product Exploration | `WorkspaceShowcase` (`12` selectable views, Dark/Light switch, WAI-ARIA Tabs) | `home`, `patients`, `documents`, `privacy`, `models`, `medagent`, `skills`, `worker`, `research`, `evidence`, `analytics`, `audit` WebPs |
| **D** | Local Intelligence Lifecycle | `ModelLifecycleDemo` (3 hardware tiers + 6-stage lifecycle) | `2,266` catalog models, `1,473` executed catalog, `1,477` unique checkpoints / `1,482` receipts, `1 GiB` signed Pack cap (`262` measured + `83` estimated over-bound = `345`) |
| **E** | Privacy by Architecture | `PrivacyArchitectureDemo` (25 policy engine overview: HIPAA, Saudi PDPL RTL, GDPR) | `privacy-dark.webp`, `privacy-light.webp`, RTL FSI/PDI, k-anonymity/prosecutor risk |
| **F** | Document Intelligence | `DocumentPipelineDemo` (5 modality specs & explicit boundaries) | Verified CLI flags (`multimodal process`, `dicom deidentify`, `audio import`, `interop run`) |
| **G** | Evidence & Research | `EvidenceExample` (Present / Conflict / Retracted interactive cases) + Research captures | `evidence-dark.webp`, `evidence-light.webp`, `research-dark.webp` |
| **H** | MedAgent Governance | `MedAgentGovernanceFlow` (4-column horizontal step rail + `UNKNOWN` fail-closed gate) | `PENDING`, `EVIDENCE_BOUND`, `AWAITING_CONSENT` (HMAC ConsentReceipt), `UNKNOWN -> STOPPED` |
| **I** | Developers, CLI, API & SDKs | `DeveloperWorkbench` (`7` interactive language/surface tabs + clipboard copy) | `52` CLI commands, `medscale serve`, `16` MCP tools, Python, TS, Go, Web ONNX Kit, Flutter |
| **J** | Engineering Benchmarks | `BenchmarkCharts` (pure HTML/CSS bars from `BENCHMARKS.md` & `EXTERNAL_GATES.md`) | `35.999 ms` CLI cold start, `11.69 MB` loopback service RAM, `1.367 ms` HTTP rules API, `4,937.2 docs/sec` batch, LibriSpeech `5.58%` WER (100 clips), FLEURS `ar_eg` `28.90%` WER (100 clips) |
| **K** | Download & Immediate First Run | Single `.band` conversion block linking to `/download/` | All `13` immutable `v0.1.0-beta.1` artifacts listed in summary |
| **L** | Open Governance & Community | Contribution paths, security reporting, Beta & non-clinical disclosure | Apache-2.0, `1,462+` passing Rust tests, `103` specs, open external gates |

---

## 2. Ecosystem Surface Verification

| Surface | Repository Source | Website Surface(s) | Automated Proof Check |
|---|---|---|---|
| Desktop App (`26` primary views across `7` areas) | `apps/desktop-tauri/src/routes.ts` | `/`, `/product/`, `/product/desktop/` | `screenshots verified (32 WebP assets)` |
| Catalog (`2,266` entries, `35` languages, `5` families) | `third_party/medscale-model-catalog-v3/models.jsonl` | `/models/`, `/ar/models/`, `/` | `check-proof.mjs` + `catalog.test.ts` |
| Compatibility & Execution (`1,473` + `262` + `83` + `28` + `1,482` Wave G receipts) | `compatibility.rs` & `wave_g_multifamily_execution_receipts.json` | `/models/`, `/product/intelligence/`, `/benchmarks/` | `check-proof.mjs` |
| Arabic Model Status (`13` catalog rows none runnable locally; rule PDPL + RTL + Whisper `ar_eg` runnable) | `models.jsonl` & `EXTERNAL_GATES.md` | `/ar/models/`, `/ar/privacy/`, `/ar/` | `catalog.test.ts` |
| Clinical Skills (`74` `SKILL.md` skills: `5` packs of `48` + `26` standalone) | `integrations/medscale-skills/` | `/product/intelligence/`, `/product/` | `check-proof.mjs` |
| CLI (`52` top-level `enum Commands` variants) | `crates/medscale-cli/src/main.rs` | `/developers/cli/`, `/developers/`, `/` | `capabilities-data.ts` |
| MCP (`16` tools: `11` no-ConsentReceipt / `5` HMAC ConsentReceipt) & Loopback API (`11` routes) | `crates/medscale-clinical/src/agent_eval_v4.rs` & `crates/medscale-cli/src/serve.rs` | `/developers/api-mcp/`, `/developers/` | `capabilities-data.ts` |
| SDKs & Kits (Python, TS, Go, Web, Swift, Kotlin, Flutter, RN) | `integrations/*` | `/developers/sdks/`, `/developers/` | `capabilities-data.ts` |
| Release Artifacts (`13` immutable binaries, SHA-256, SBOM, Notices via `detectPlatform` + `assetArch`) | `web/src/lib/release-manifest.json` & `release.ts` | `/download/`, `/ar/download/`, `/security/`, `/changelog/` | `release.test.ts`, `verify-release.mjs`, `check.mjs` |
