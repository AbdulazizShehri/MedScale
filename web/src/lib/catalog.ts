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
  family: string;
  task: string;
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
  string, // 0: repo_id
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
];

export interface CompactCatalogIndex {
  families: string[];
  tasks: string[];
  archs: string[];
  formats: string[];
  langs: string[];
  runtimes: string[];
  expectations: ExpectationKind[];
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
  return index.rows.map((t) => ({
    id: t[0],
    family: index.families[t[1]],
    task: index.tasks[t[2]],
    arch: index.archs[t[3]],
    formats: fmtSets[t[4]] ?? [],
    languages: lngSets[t[5]] ?? [],
    paramsM: t[6],
    diskMbTenths: t[7],
    status: t[8],
    exp: index.expectations[t[9]],
    runtime: index.runtimes[t[10]],
    f1Permille: t[11],
  }));
}

export function isRunnableExpectation(exp: ExpectationKind): boolean {
  return (
    exp === "executed_tested" ||
    exp === "expected_runnable" ||
    exp === "expected_safetensors" ||
    exp === "expected_zeroshot"
  );
}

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
      const hay = `${m.id} ${m.family} ${m.arch} ${m.task} ${m.formats.join(" ")} ${m.languages.join(" ")}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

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
  const sortBy = filter.sortBy || "relevance";

  return [...filtered].sort((a, b) => {
    if (sortBy === "params_asc") return (a.paramsM ?? 1e9) - (b.paramsM ?? 1e9) || a.id.localeCompare(b.id);
    if (sortBy === "params_desc") return (b.paramsM ?? -1) - (a.paramsM ?? -1) || a.id.localeCompare(b.id);
    if (sortBy === "f1_desc") return (b.f1Permille ?? -1) - (a.f1Permille ?? -1) || a.id.localeCompare(b.id);
    if (sortBy === "name_asc") return a.id.localeCompare(b.id);
    const rd = EXP_RANK[a.exp] - EXP_RANK[b.exp];
    if (rd !== 0) return rd;
    return (b.f1Permille ?? -1) - (a.f1Permille ?? -1) || a.id.localeCompare(b.id);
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
