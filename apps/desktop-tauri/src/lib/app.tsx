import { createContext, useContext } from "react";
import type { RouteId } from "../routes";
import type { Locale, WebViewInPrivateInfo } from "./i18n";

export type WorkspaceInfo = {
  kind: "synthetic" | "encrypted";
  label: string;
  vault_id: string;
  subjects: number;
  sources: number;
};

export type WorkspaceStatus = {
  open: boolean;
  workspace: WorkspaceInfo | null;
  encrypted_vault_exists: boolean;
  /** Spec 108 step 5: a set-aside sample copy is stored on this device. */
  set_aside_exists?: boolean;
  /** The sample workspace is on this device from an earlier open. */
  sample_workspace_exists?: boolean;
  /** Theme, density and locale saved by Core, since the release WebView keeps no storage. */
  ui_prefs?: { theme?: string | null; density?: string | null; locale?: string | null } | null;
  /** Live runtime WebView privacy state verified on Windows via COM. */
  webview_inprivate?: WebViewInPrivateInfo | null;
  version: string;
  local_only: boolean;
  real_phi_authorized: boolean;
  egress?: string;
  network_default_deny: boolean;
};

export type Theme = "dark" | "light";
export type Density = "standard" | "compact";

export type Nav = { route: RouteId; subject?: string };

export type AppCtx = {
  ws: WorkspaceStatus | null;
  refreshWorkspace: () => Promise<void>;
  /** The vault was closed some other way than Lock: go to the unlock screen. */
  vaultClosed: () => Promise<void>;
  nav: Nav;
  navigate: (route: RouteId, subject?: string) => void;
  project: string | null;
  setProject: (id: string | null) => void;
  theme: Theme;
  setTheme: (t: Theme) => void;
  density: Density;
  setDensity: (d: Density) => void;
  locale: Locale;
  setLocale: (l: Locale) => void;
  lock: () => Promise<void>;
  openPalette: () => void;
  sidebarCollapsed: boolean;
  toggleSidebar: () => void;
  inspectorOpen: boolean;
  setInspectorOpen: (open: boolean) => void;
  hasInspector: boolean;
  setHasInspector: (has: boolean) => void;
};

export const App = createContext<AppCtx | null>(null);

export function useApp(): AppCtx {
  const ctx = useContext(App);
  if (!ctx) throw new Error("MedScale app context missing");
  return ctx;
}

/** Persist only non-identifying viewer display preferences (theme and density).
 *  Project selection belongs in workspace-scoped React memory, never here. */
export function readPref(key: string): string | null {
  try { return window.localStorage.getItem(`medscale.${key}`); } catch { return null; }
}
export function writePref(key: string, value: string | null) {
  try {
    if (value === null) window.localStorage.removeItem(`medscale.${key}`);
    else window.localStorage.setItem(`medscale.${key}`, value);
  } catch { /* storage unavailable: preference stays in memory */ }
}
