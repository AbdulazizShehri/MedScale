/**
 * Checked against repository sources on every build by scripts/check-proof.mjs.
 */
export const PROOF = {
  /** third_party/medscale-model-catalog-v3/models.jsonl */
  catalogModels: 2266,
  catalogLanguages: 35,
  catalogFamilies: 5,
  /** Permissive license claims (Apache-2.0 / MIT) vs rights-pending in models.jsonl */
  catalogDiscoverable: 2259,
  catalogRightsPending: 7,
  /** crates/medscale-pack/src/compatibility.rs */
  catalogExecuted: 1473,
  catalogOverBound: 262,
  catalogDefective: 28,
  /** evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json */
  executionReceipts: 1482,
  uniqueExecutedCheckpoints: 1477,
  runtimeFamilies: 7,
  clinicallyValidated: 0,
  /** integrations/medscale-skills SKILL.md count */
  clinicalSkills: 74,
  /** src/lib/release.ts DOWNLOADS entries */
  releaseDeliverables: 13,
  /** Directories in specs/ */
  specs: 103,
  /** Floor (not exact count): non-ignored #[test] / #[tokio::test] functions in crates/ and apps/desktop-tauri */
  rustTestsFloor: 1300,
} as const;
