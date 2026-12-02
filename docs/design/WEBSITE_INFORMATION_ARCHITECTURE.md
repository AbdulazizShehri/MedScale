# MedScale Website — Information Architecture

**Host Targets:** Static export (`output: "export"`, `trailingSlash: true`) compatible with both `https://medscale.si` (`NEXT_PUBLIC_SITE_BASE_PATH=""`) and `https://abdulazizshehri.github.io/MedScale` (`NEXT_PUBLIC_SITE_BASE_PATH="/MedScale"`).  
**Total Prerendered Routes:** `28` primary index routes (`23` English + `5` Arabic RTL) + `404.html`, `sitemap.xml`, `robots.txt` (`31` total verified output artifacts).

---

## 1. Global Header Navigation

Desktop header displays `7` focused top-level items (collapsing into an accessible drawer at `<= 1080px`), matching `web/src/lib/site.ts`:

1. **Product ▾** (Platform Overview `/product/`, MedScale Desktop `/product/desktop/`, Local Intelligence `/product/intelligence/`, MedAgent `/product/medagent/`, Document Intelligence `/product/documents/`, Interoperability `/product/interoperability/`)
2. **Solutions** (`/solutions/`)
3. **Models** (`/models/`)
4. **Research** (`/research/`)
5. **Developers ▾** (Developer Hub `/developers/`, CLI Reference `/developers/cli/`, Local API & MCP `/developers/api-mcp/`, SDKs & Cross-Platform `/developers/sdks/`, Benchmarks `/benchmarks/`)
6. **Privacy** (`/privacy/`)
7. **Resources ▾** (Documentation `/docs/`, Changelog & Releases `/changelog/`, Security & Trust `/security/`, FAQ `/faq/`, About MedScale `/about/`, Community `/community/`)

**Utility Controls:** Language Switcher (`العربية` / `EN`, `prefetch={false}`), quiet `GitHub` repo link, and high-emphasis primary CTA **`Download MedScale`** (`/download/` or `/ar/download/`).

---

## 2. Complete Route Tree

### English Routes (`/`) — `23` Routes
| Route | Role | Key Audience |
|---|---|---|
| `/` | Complete 12-section Clinical Intelligence OS product story (`A–L`) | All visitors |
| `/product/` | Ecosystem overview + interactive `CapabilityExplorer` | Evaluators, clinicians, teams |
| `/product/desktop/` | Native 26-view Tauri + Rust Desktop workspace & shortcuts | End users, informatics leads |
| `/product/intelligence/` | 7 runtime families, 2,266 catalog rows, 74 Clinical Skills, Worker | AI researchers, clinicians |
| `/product/medagent/` | Evidence-bound task execution, HMAC `ConsentReceipt`, fail-closed `UNKNOWN` | Safety leads, developers |
| `/product/documents/` | Multimodal clinical intake (PDF, Office, DICOM, Whisper, ECG, FHIR) | Clinical informatics, data engineers |
| `/product/interoperability/` | FHIR R4/R5, HL7v2, C-CDA, local terminology packs & loss-aware exports | Integration & EHR architects |
| `/solutions/` | 7 dedicated workflows (AI Research, Data Science, NLP, Privacy, Synthetic QA, Academia, Local AI) | Domain decision-makers |
| `/models/` | Live searchable/filterable 2,266-model catalog (`models-index.json`) & compatibility matrix | ML engineers, researchers |
| `/research/` | Research OS Canvas, SQL analytics, R staging & reproducibility | Biomedical scientists |
| `/developers/` | Developer quickstart + live multi-surface `DeveloperWorkbench` | Developers |
| `/developers/cli/` | 52 top-level CLI commands, offline scripts & JSON exit contracts (`0–3`) | CLI/DevOps engineers |
| `/developers/api-mcp/` | `medscale serve` loopback API (`11` routes) & `medscale mcp` (`16` tools: `11` no-receipt / `5` HMAC ConsentReceipt) | Agent builders, integrators |
| `/developers/sdks/` | Python, TypeScript, Go, Web ONNX Kit, Swift, Kotlin, Flutter, React Native kits | Application developers |
| `/privacy/` | SQLCipher, OS keychain, default-denied network, 25 policy presets, PDPL/RTL, risk metrics | Privacy officers, engineers |
| `/benchmarks/` | Measured Rust vs Python CLI/HTTP service, ORT vs `tract-onnx`, and Whisper ASR metrics | Performance engineers |
| `/changelog/` | `v0.1.0-beta.1` immutable release highlights & `EXTERNAL_GATES.md` statuses | Returning users |
| `/security/` | Supply-chain SBOMs, SHA-256 verification, release gate rules & reporting | Security reviewers |
| `/faq/` | Practical, licensing, clinical boundary & platform-signing Q&A (`FAQPage` JSON-LD) | All visitors |
| `/about/` | Mission, principles (*The work is the interface*), Apache-2.0 governance | Institutional evaluators |
| `/docs/` | Comprehensive index mapping every guide, CLI, SDK & qualification doc | Builders & researchers |
| `/community/` | Contributing, Clinical Skills authoring, GitHub Discussions & Sponsors | Contributors |
| `/download/` | OS/Arch-detected installer selector, 13 verified artifacts, SHA-256 & signing guide | Ready-to-install visitors |

### Arabic RTL Routes (`/ar/`) — `5` Routes
| Route | Mirror Scope |
|---|---|
| `/ar/` | Bilingual Arabic RTL homepage with Architecture, Local Intelligence, Saudi PDPL, Documents, Evidence, MedAgent, Benchmarks & `SoftwareApplication` JSON-LD |
| `/ar/product/` | Full ecosystem overview & Document Intelligence in Arabic |
| `/ar/privacy/` | Architecture, 25 presets incl. Saudi PDPL, RTL FSI/PDI isolation & risk analysis |
| `/ar/models/` | Localized model catalog explorer & exact 13-row Arabic neural pack status disclosure |
| `/ar/download/` | Localized OS-detected download center bound directly to verified `release.ts` manifest |

### Error & Crawl Endpoints
- `/404.html` (`global-not-found.tsx` with skip link, header, single `<h1>`, recovery paths, footer)
- `/sitemap.xml` (`28` canonical indexable routes with `alternates.languages` annotations on the 5 bilingual EN/AR pairs)
- `/robots.txt`
