import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { ModelLifecycleDemo } from "@/components/ModelLifecycleDemo";
import { CLINICAL_SKILL_GROUPS } from "@/lib/capabilities-data";
import { PROOF } from "@/lib/proof";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/product/intelligence/",
  "Local Intelligence & Clinical Skills",
  "Run 7 local model runtime families, inspect 2,266 catalog entries, orchestrate 74 Clinical Skills, and supervise local worker tasks offline.",
  "en",
);

export default function ProductIntelligencePage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/product/">Product</Link>
            <span aria-hidden="true">/</span>
            <span>Local Intelligence</span>
          </div>
          <span className="eyebrow">Models, Runtimes, Skills Studio & Clinical Worker</span>
          <h1 className="display display-sub">Local intelligence built for transparency.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Combine {PROOF.catalogExecuted.toLocaleString()} executed catalog models and {PROOF.uniqueExecutedCheckpoints.toLocaleString()} total verified checkpoints across {PROOF.runtimeFamilies} local runtime families — paired with {PROOF.clinicalSkills} portable Clinical Skills and a supervised Python Worker bridge.
          </p>
          <div className="actions">
            <Link href="/models/" className="btn btn-primary">
              Explore {PROOF.catalogModels.toLocaleString()} Catalog Models <ArrowRight />
            </Link>
            <a href={docs.skills} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              Clinical Skills Docs
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Six-Stage Local Lifecycle</span>
              <h2 className="h2">Hardware recommendations without opaque weights or silent downloads.</h2>
            </div>
            <p className="lede">Switch machine profiles below to see runtime selection and Pack size bounds.</p>
          </div>
          <ModelLifecycleDemo locale="en" />
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Clinical Skills Studio & Supervised Worker</span>
              <h2 className="h2">{PROOF.clinicalSkills} modular SKILL.md workflows and offline Worker execution.</h2>
            </div>
            <p className="lede">
              Works identically inside MedScale Desktop, the CLI, Claude Code, OpenAI Codex, and OpenCode — zero cloud
              inference required once cached locally.
            </p>
          </div>

          <div className="grid-2" style={{ marginBlockEnd: "28px" }}>
            <Shot shotKey="skillsDark" lightKey="skillsLight" label="Clinical Skills Studio" />
            <Shot shotKey="workerDark" lightKey="workerLight" label="Clinical Worker · Supervised local stdio bridge" />
          </div>

          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Skill Pack Domain</th>
                  <th>Skills</th>
                  <th>Included Workflows</th>
                </tr>
              </thead>
              <tbody>
                {CLINICAL_SKILL_GROUPS.map((g) => (
                  <tr key={g.pack}>
                    <td><strong style={{ color: "var(--ink)" }}>{g.pack}</strong></td>
                    <td className="mono accent-blue" data-ltr="true">{g.count}</td>
                    <td className="mono" style={{ fontSize: "0.82rem" }} data-ltr="true">{g.highlights}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </main>
  );
}
