import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { MedAgentGovernanceFlow } from "@/components/MedAgentGovernanceFlow";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/product/medagent/",
  "MedAgent Governance",
  "How MedAgent binds every agent proposal to local evidence, enforces injection & DAG verification, requires HMAC ConsentReceipts, and stops cleanly on UNKNOWN.",
  "en",
);

export default function ProductMedAgentPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/product/">Product</Link>
            <span aria-hidden="true">/</span>
            <span>MedAgent</span>
          </div>
          <span className="eyebrow eyebrow-caution">Evidence-Bound Agency · Zero Silent Retries</span>
          <h1 className="display display-sub">Agents governed like infrastructure.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            MedAgent never executes ambient state changes behind your back. Proposals pass prompt-injection scanning,
            graph validation, evidence citation checks, and cryptographic human consent before mutating state.
          </p>
          <div className="actions">
            <Link href="/developers/api-mcp/" className="btn btn-primary">
              Inspect 16 MCP Tools & ConsentReceipts <ArrowRight />
            </Link>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Execution Lifecycle</span>
              <h2 className="h2">Step through consent and fail-closed UNKNOWN safety.</h2>
            </div>
            <p className="lede">Every state change emits durable SHA-256 audit receipts inside the vault.</p>
          </div>
          <MedAgentGovernanceFlow />
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Desktop Surfaces</span>
              <h2 className="h2">MedAgent Workbench and Workflows Effect Safety.</h2>
            </div>
            <p className="lede">Review proposed calls side by side with the Fail-closed effect lifecycle graph.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="medagentDark" lightKey="medagentLight" label="MedAgent Workbench" />
            <Shot shotKey="workflowsDark" label="Workflows Effect Safety & UNKNOWN stop" />
          </div>
        </div>
      </section>
    </main>
  );
}
