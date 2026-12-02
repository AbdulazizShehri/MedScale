import {
  deriveMedScaleCatalogIdentity,
  formatCatalogProvenance,
  normalizeExecutionStatus,
} from "./model-identity.ts";

export type ExpectationKind =
  | "executed_tested"
  | "expected_runnable"
  | "expected_safetensors"
  | "expected_zeroshot"
  | "measured_over_bound"
  | "estimated_over_bound"
  | "known_unsupported"
  | "no_onnx_artifact"
  | "unsupported_task"
  | "untested";

export interface CatalogModelRecord {
  id: string;
  medscale_catalog_id: string;
  display_name: string;
  source_repo_id: string;
  source_publisher: string;
  source_revision: string | null;
  license: string;
  architecture: string;
  model_family: string;
  task: string;
  parameter_count: number | null;
  format: string[];
  runtime_compatibility: string;
  execution_status: string;
  provenance: string;
  family: string;
  arch: string;
  formats: string[];
  languages: string[];
  paramsM: number | null;
  diskMbTenths: number | null;
  status: 0 | 1; // 1 = Discoverable (Apache-2.0 / MIT), 0 = RightsPending
  exp: ExpectationKind;
  runtime: string;
  f1Permille: number | null;
}

export interface CatalogSummary {
  totalModels: number;
  discoverableCount: number;
  rightsPendingCount: number;
  languagesCount: number;
  familiesCount: number;
  executedCatalogCount: number;
  measuredOverBoundCount: number;
  defectiveExportCount: number;
  catalogSnapshotCommit: string;
  byFamily: [string, number][];
  byTask: [string, number][];
  byExpectation: [string, number][];
  byRuntime: [string, number][];
  byFormat: [string, number][];
  byArch: [string, number][];
  byLanguage: [string, number][];
  featured: CatalogModelRecord[];
}

export type CompactModelTuple = [
  string, // 0: source_repo_id
  number, // 1: famIdx
  number, // 2: taskIdx
  number, // 3: archIdx
  number, // 4: formatSetIdx
  number, // 5: langSetIdx
  number | null, // 6: paramsM
  number | null, // 7: diskMbTenths
  0 | 1, // 8: status
  number, // 9: expIdx
  number, // 10: runtimeIdx
  number | null, // 11: f1Permille
  number, // 12: licenseIdx
  string | null, // 13: source_revision
  number | null, // 14: parameter_count
];

export interface CompactCatalogIndex {
  families: string[];
  tasks: string[];
  archs: string[];
  formats: string[];
  langs: string[];
  runtimes: string[];
  expectations: ExpectationKind[];
  licenses: string[];
  formatSets: number[][];
  langSets: number[][];
  rows: CompactModelTuple[];
}

export interface CatalogFilter {
  query?: string;
  family?: string;
  language?: string;
  format?: string;
  expectation?: string;
  runtime?: string;
  onlyRunnable?: boolean;
  sortBy?: "relevance" | "params_asc" | "params_desc" | "f1_desc" | "name_asc";
}

export function hydrateCatalogRows(index: CompactCatalogIndex): CatalogModelRecord[] {
  const fmtSets = index.formatSets.map((set) => set.map((i) => index.formats[i]));
  const lngSets = index.langSets.map((set) => set.map((i) => index.langs[i]));
  return index.rows.map((t) => {
    const sourceRepoId = t[0];
    const identity = deriveMedScaleCatalogIdentity(sourceRepoId);
    const family = index.families[t[1]];
    const task = index.tasks[t[2]];
    const arch = index.archs[t[3]];
    const formats = fmtSets[t[4]] ?? [];
    const languages = lngSets[t[5]] ?? [];
    const paramsM = t[6];
    const status = t[8];
    const exp = index.expectations[t[9]];
    const runtime = index.runtimes[t[10]];
    const license = index.licenses?.[t[12]] ?? (status === 1 ? "apache-2.0" : "other");
    const sourceRevision = t[13] ?? null;
    const parameterCount = t[14] ?? (paramsM !== null ? Math.round(paramsM * 1e6) : null);

    return {
      id: sourceRepoId,
      medscale_catalog_id: identity.medscale_catalog_id,
      display_name: identity.display_name,
      source_repo_id: identity.source_repo_id,
      source_publisher: identity.source_publisher,
      source_revision: sourceRevision,
      license,
      architecture: arch,
      model_family: family,
      task,
      parameter_count: parameterCount,
      format: formats,
      runtime_compatibility: runtime,
      execution_status: normalizeExecutionStatus(exp, status),
      provenance: formatCatalogProvenance(identity.source_repo_id, identity.source_publisher, license, "en"),
      family,
      arch,
      formats,
      languages,
      paramsM,
      diskMbTenths: t[7],
      status,
      exp,
      runtime,
      f1Permille: t[11],
    };
  });
}

export function isRunnableExpectation(exp: ExpectationKind): boolean {
  return (
    exp === "executed_tested" ||
    exp === "expected_runnable" ||
    exp === "expected_safetensors" ||
    exp === "expected_zeroshot"
  );
}

const EXP_RANK: Record<ExpectationKind, number> = {
  executed_tested: 0,
  expected_runnable: 1,
  expected_safetensors: 1,
  expected_zeroshot: 1,
  measured_over_bound: 2,
  estimated_over_bound: 2,
  known_unsupported: 3,
  no_onnx_artifact: 3,
  unsupported_task: 3,
  untested: 3,
};

export function filterCatalogRows(rows: CatalogModelRecord[], filter: CatalogFilter): CatalogModelRecord[] {
  const q = (filter.query || "").trim().toLowerCase();
  const filtered = rows.filter((m) => {
    if (filter.family && filter.family !== "all" && m.family !== filter.family) return false;
    if (filter.language && filter.language !== "all" && !m.languages.includes(filter.language)) return false;
    if (filter.format && filter.format !== "all" && !m.formats.includes(filter.format)) return false;
    if (filter.expectation && filter.expectation !== "all" && m.exp !== filter.expectation) return false;
    if (filter.runtime && filter.runtime !== "all" && m.runtime !== filter.runtime) return false;
    if (filter.onlyRunnable && !isRunnableExpectation(m.exp)) return false;
    if (q) {
      const hay = `${m.display_name} ${m.medscale_catalog_id} ${m.source_repo_id} ${m.source_publisher} ${m.license} ${m.family} ${m.arch} ${m.task} ${m.runtime} ${m.runtime_compatibility} ${m.execution_status} ${m.formats.join(" ")} ${m.languages.join(" ")}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

  const sortBy = filter.sortBy || "relevance";
  const byDisplay = (a: CatalogModelRecord, b: CatalogModelRecord) =>
    a.display_name.localeCompare(b.display_name, undefined, { numeric: true, sensitivity: "base" }) ||
    a.source_repo_id.localeCompare(b.source_repo_id);

  return [...filtered].sort((a, b) => {
    if (sortBy === "params_asc") return (a.paramsM ?? 1e9) - (b.paramsM ?? 1e9) || byDisplay(a, b);
    if (sortBy === "params_desc") return (b.paramsM ?? -1) - (a.paramsM ?? -1) || byDisplay(a, b);
    if (sortBy === "f1_desc") return (b.f1Permille ?? -1) - (a.f1Permille ?? -1) || byDisplay(a, b);
    if (sortBy === "name_asc") return byDisplay(a, b);
    const rd = EXP_RANK[a.exp] - EXP_RANK[b.exp];
    if (rd !== 0) return rd;
    return (b.f1Permille ?? -1) - (a.f1Permille ?? -1) || byDisplay(a, b);
  });
}

export function paginateRows<T>(rows: T[], page: number, pageSize = 50): { items: T[]; page: number; totalPages: number } {
  const totalPages = Math.max(1, Math.ceil(rows.length / pageSize));
  const safePage = Math.min(Math.max(1, page), totalPages);
  const start = (safePage - 1) * pageSize;
  return { items: rows.slice(start, start + pageSize), page: safePage, totalPages };
}

export function formatParams(paramsM: number | null): string {
  if (paramsM === null) return "—";
  if (paramsM >= 1000) return `${(paramsM / 1000).toFixed(1)}B`;
  return `${Math.round(paramsM)}M`;
}

export function formatDiskTenths(tenths: number | null): string {
  if (tenths === null) return "—";
  const mb = tenths / 10;
  if (mb >= 1024) return `${(mb / 1024).toFixed(2)} GB`;
  return `${mb.toFixed(0)} MB`;
}
