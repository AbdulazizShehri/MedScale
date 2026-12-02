import Link from "next/link";
import { ArrowRight } from "@/components/Icons";
import { Shot } from "@/components/Shot";
import { docs, pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/product/interoperability/",
  "Healthcare Interoperability",
  "FHIR R4 bundles, HL7v2, C-CDA, OMOP CDM, DICOM PS3.15, UCUM unit normalization, and lossless vs loss-aware export disclosures.",
  "en",
);

const INTEROP_MATRIX = [
  { standard: "FHIR R4 JSON", scope: "Patient, Condition, MedicationRequest, Observation intake + loss-aware export & $de-identify", honesty: "Narrow support matrix documented per field; warns explicitly on omitted fields" },
  { standard: "HL7 v2.x", scope: "Pipe-delimited ADT, ORU, MDM, ORM decoding into structured segments & OBX-5 / NTE-3 text", honesty: "Deterministic local parser; no ambient MLLP socket daemon" },
  { standard: "C-CDA / CCD XML", scope: "Extracts section narrative keyed by LOINC codes plus structured clinical entries", honesty: "Read/extract + de-identify transforms on local files" },
  { standard: "DICOM Part 10 / SR", scope: "Header tag scrubbing per PS3.15, HMAC UID replacement & overlay pixel blackouts", honesty: "De-identification scrubber, not a diagnostic imaging workstation" },
  { standard: "UCUM Clinical Units", scope: "Compositional unit parser and analyte-aware laboratory value comparison", honesty: "Flags incomparable units clearly instead of guessing conversions" },
  { standard: "OMOP CDM & X12", scope: "Interoperability pipeline transforms and privacy scrubbing", honesty: "Local batch transforms via medscale interop" },
] as const;

export default function ProductInteropPage() {
  return (
    <main id="main">
      <section className="page-hero">
        <div className="shell">
          <div className="crumbs">
            <Link href="/">Home</Link>
            <span aria-hidden="true">/</span>
            <Link href="/product/">Product</Link>
            <span aria-hidden="true">/</span>
            <span>Interoperability</span>
          </div>
          <span className="eyebrow">FHIR R4 · HL7v2 · C-CDA · DICOM · UCUM</span>
          <h1 className="display display-sub">Interoperability that discloses every loss.</h1>
          <p className="lede" style={{ marginBlockStart: "14px" }}>
            Standard healthcare interchange tools often drop unmapped fields silently. MedScale audits every export
            with an explicit loss-assessment disclosure and SHA-256 purpose record.
          </p>
          <div className="actions">
            <Link href="/download/" className="btn btn-primary">
              Download CLI & Desktop <ArrowRight />
            </Link>
            <a href={docs.cli} target="_blank" rel="noopener noreferrer" className="btn btn-secondary">
              FHIR & CLI Reference
            </a>
          </div>
        </div>
      </section>

      <section className="sec theme-paper">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Verified Format Matrix</span>
              <h2 className="h2">Supported healthcare schemas and explicit scope honesty.</h2>
            </div>
            <p className="lede">Inspect exact support boundaries before building clinical research pipelines.</p>
          </div>
          <div className="table-wrap">
            <table className="spec-table">
              <thead>
                <tr>
                  <th>Standard</th>
                  <th>Verified Local Capabilities</th>
                  <th>Explicit Non-Claim / Boundary</th>
                </tr>
              </thead>
              <tbody>
                {INTEROP_MATRIX.map((row) => (
                  <tr key={row.standard}>
                    <td><strong className="mono" data-ltr="true" style={{ color: "var(--ink)" }}>{row.standard}</strong></td>
                    <td>{row.scope}</td>
                    <td>{row.honesty}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      <section className="sec">
        <div className="shell">
          <div className="section-head split">
            <div>
              <span className="eyebrow">Desktop Exports & Audit</span>
              <h2 className="h2">Field fidelity and cryptographic disclosure logs.</h2>
            </div>
            <p className="lede">Every FHIR export writes an immutable entry to Audit Trail before leaving the vault.</p>
          </div>
          <div className="grid-2">
            <Shot shotKey="exportsDark" lightKey="exportsLight" label="Exports · Loss-aware FHIR field fidelity table" />
            <Shot shotKey="auditDark" label="Audit Trail · Purpose-stamped export disclosure ledger" />
          </div>
        </div>
      </section>
    </main>
  );
}
