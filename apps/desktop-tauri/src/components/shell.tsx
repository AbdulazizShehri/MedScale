import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { areas, routes, searchRoutes, type Route, type RouteId } from "../routes";
import { useApp } from "../lib/app";
import { areaLabel, inPrivateGlyphKind, inPrivateStatusText, routeDescription, routeLabel, t, type Locale } from "../lib/i18n";
import { DEFAULT_CLOSED, navGroupOpen } from "../lib/nav-groups";
import { Logo, Mark } from "./brand";
import { Glyph, Icon, type IconName } from "./ui";

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);
export const MOD = isMac ? "⌘" : "Ctrl";

const AREA_ENTRY: Record<string, RouteId> = {
  Home: "Home",
  Clinical: "Patients",
  Intelligence: "Models",
  Research: "Projects",
  Operations: "Workflows",
  Governance: "Privacy",
  Utility: "Settings",
};

export function Sidebar() {
  const { ws, nav, navigate, openPalette, lock, vaultClosed, sidebarCollapsed, toggleSidebar, locale } = useApp();
  const open = !!ws?.open;
  const counts: Partial<Record<RouteId, number>> = open && ws?.workspace ? { Patients: ws.workspace.subjects, Documents: ws.workspace.sources } : {};
  const main = routes.filter((r) => r.area !== "Utility");
  const foot = routes.filter((r) => r.area === "Utility");
  const activeArea = routes.find((r) => r.id === nav.route)?.area;
  const [closed, setClosed] = useState<ReadonlySet<string>>(DEFAULT_CLOSED);

  function toggleGroup(area: string, isOpen: boolean) {
    setClosed((current) => {
      const next = new Set(current);
      if (isOpen) next.add(area); else next.delete(area);
      return next;
    });
  }

  return (
    <aside className={`sb ${sidebarCollapsed ? "sb-collapsed" : ""}`} aria-label={t(locale, "primaryNav")}>
      <div className="sb-brand">
        {sidebarCollapsed ? <Mark height={18} className="sb-word" title="MedScale" /> : <Logo height={18} className="sb-word" />}
        {!sidebarCollapsed && (
          <button type="button" className="ibtn" aria-label={t(locale, "collapseSidebar")} title={`${t(locale, "collapseSidebar")} (${MOD} B)`} onClick={toggleSidebar}>
            <Icon name="panelLeft" size={15} />
          </button>
        )}
      </div>

      <button
        type="button"
        className="sb-ws sb-ws-btn"
        aria-label={ws?.workspace ? `${ws.workspace.label}, ${t(locale, "openSettingsNamed")}` : t(locale, "openWorkspaceSettings")}
        title={ws?.workspace ? `${ws.workspace.label} (${ws.workspace.vault_id})` : t(locale, "openWorkspaceSettings")}
        onClick={() => navigate("Settings")}
      >
        <span className={`mg ${ws?.workspace?.kind === "synthetic" ? "syn" : ""}`} style={{ width: 18, height: 18, borderStyle: open ? "solid" : "dashed" }}>
          <span><Icon name="workspace" size={12} /></span>
        </span>
        <span className="sb-ws-meta">
          <span className="sb-ws-name trunc">{ws?.workspace?.label ?? t(locale, "noWorkspaceOpen")}</span>
          <span className="mono trunc sb-ws-sub">
            {ws?.workspace ? (ws.workspace.kind === "encrypted" ? t(locale, "encryptedVaultOpen") : t(locale, "sampleFixturesOpen")) : t(locale, "unlockVaultToBegin")}
          </span>
        </span>
      </button>

      <button type="button" className="sb-search sb-search-btn" aria-label={t(locale, "searchOrRun")} title={`${t(locale, "searchOrRun")} (${MOD} K)`} onClick={openPalette}>
        <Icon name="search" size={16} />
        <span className="sb-search-label">{t(locale, "searchOrRun")}</span>
        <span className="kbd">{MOD} K</span>
      </button>

      <nav className="sb-nav" aria-label={t(locale, "workspaceSections")}>
        {areas.filter((a) => a !== "Utility").map((area) => {
          // The group holding the current page always stays open, so the page stays findable.
          const isOpen = sidebarCollapsed || area === "Home" || area === activeArea || navGroupOpen(area, closed);
          return (
            <div key={area}>
              {area !== "Home" && (
                <button
                  type="button"
                  className="sb-group"
                  aria-expanded={isOpen}
                  aria-disabled={area === activeArea}
                  title={area === activeArea ? "Stays open while you are on a page in this group" : undefined}
                  onClick={() => { if (area !== activeArea) toggleGroup(area, isOpen); }}
                >
                  <svg width="10" height="10" viewBox="0 0 10 10" data-open={isOpen ? "true" : undefined} aria-hidden="true"><path d={isOpen ? "M1 3h8L5 8Z" : "M3 1v8l5-4Z"} fill="currentColor" /></svg>
                  {areaLabel(area, locale)}
                </button>
              )}
              {isOpen && main.filter((r) => r.area === area).map((r) => (
                <NavItem key={r.id} route={r} locale={locale} active={nav.route === r.id} count={counts[r.id]} collapsed={sidebarCollapsed} onClick={() => navigate(r.id)} />
              ))}
            </div>
          );
        })}
      </nav>

      <div className="sb-foot">
        <button type="button" className="rt sb-rt-btn" aria-label={`${t(locale, "localRuntime")}, ${open ? (ws?.network_default_deny ? t(locale, "noDefaultEgress") : t(locale, "egressOpen")) : t(locale, "idleStatus")}, version ${ws?.version ?? ""}`} title={t(locale, "runtimeDetailsTitle")} onClick={() => navigate("About")}>
          <Glyph kind={open ? "available" : "unavailable"} />
          <span className="sb-rt-meta">
            <span className="sb-rt-title">{t(locale, "localRuntime")}<span className="sr-only">. </span></span>
            <span className="sb-rt-sub">
              {open ? `${ws?.network_default_deny ? t(locale, "noDefaultEgress") : t(locale, "egressOpen")} · v${ws?.version}` : t(locale, "idleNoVault")}
            </span>
          </span>
        </button>
        {foot.map((r) => <NavItem key={r.id} route={r} locale={locale} active={nav.route === r.id} collapsed={sidebarCollapsed} onClick={() => navigate(r.id)} />)}
        {open ? (
          <button type="button" className="nav" aria-label={t(locale, "lockWorkspace")} onClick={() => void lock()} title={`${t(locale, "lockWorkspace")} (${MOD} Shift L)`}>
            <Icon name="privacy" />
            <span>{t(locale, "lockWorkspace")}</span>
          </button>
        ) : (
          <button
            type="button"
            className="nav"
            onClick={() => (ws?.encrypted_vault_exists ? void vaultClosed() : navigate("Home"))}
          >
            <Icon name="privacy" />
            <span>{ws?.encrypted_vault_exists ? t(locale, "unlockWorkspace") : t(locale, "openWorkspace")}</span>
          </button>
        )}
      </div>
    </aside>
  );
}

function NavItem({ route, locale, active, count, collapsed, onClick }: { route: Route; locale: Locale; active: boolean; count?: number; collapsed: boolean; onClick: () => void }) {
  const label = routeLabel(route.id, route.label, locale);
  const ariaLabel = count !== undefined ? `${label}, ${count} ${count === 1 ? "item" : "items"}` : collapsed ? label : undefined;
  return (
    <button type="button" className={`nav ${active ? "on" : ""}`} aria-current={active ? "page" : undefined} aria-label={ariaLabel} title={collapsed ? label : undefined} onClick={onClick}>
      <Icon name={route.icon as IconName} />
      <span>{label}</span>
      {count !== undefined && <span className="nav-n">{count}</span>}
    </button>
  );
}

export function Header({ crumbs }: { crumbs: string[] }) {
  const { ws, nav, navigate, sidebarCollapsed, toggleSidebar, hasInspector, inspectorOpen, setInspectorOpen, locale, setLocale } = useApp();

  function onCrumbClick(label: string, index: number) {
    if (index === crumbs.length - 1) return;
    if (nav.subject && label === "Patients") { navigate("Patients"); return; }
    const target = AREA_ENTRY[label];
    if (target) navigate(target);
  }

  return (
    <header className="hd">
      {sidebarCollapsed && (
        <button type="button" className="ibtn" aria-label={t(locale, "expandSidebar")} title={`${t(locale, "expandSidebar")} (${MOD} B)`} onClick={toggleSidebar}>
          <Icon name="panelLeft" size={16} />
        </button>
      )}
      <nav className="crumb" aria-label="Breadcrumb">
        {crumbs.map((c, i) => {
          const isLast = i === crumbs.length - 1;
          const clickable = !isLast && (Boolean(AREA_ENTRY[c]) || (Boolean(nav.subject) && c === "Patients"));
          const display = c === "Help & Feedback" ? routeLabel("Help", c, locale) : areaLabel(c, locale) !== c ? areaLabel(c, locale) : routeLabel(c, c, locale);
          return (
            <span key={`${c}-${i}`} style={{ display: "contents" }}>
              {i > 0 && <span className="sep" aria-hidden="true">/</span>}
              {isLast ? <b>{display}</b> : clickable ? <button type="button" className="crumb-btn" onClick={() => onCrumbClick(c, i)}>{display}</button> : <span>{display}</span>}
            </span>
          );
        })}
      </nav>
      <span className="hd-spacer" />
      <button
        type="button"
        className="hd-lang-btn"
        aria-label={t(locale, "switchLanguageAria")}
        onClick={() => setLocale(locale === "en" ? "ar" : "en")}
      >
        {locale === "en" ? t(locale, "localeSwitchToAr") : t(locale, "localeSwitchToEn")}
      </button>
      {hasInspector && (
        <button
          type="button"
          className="btn btn-s hd-ins-btn"
          aria-expanded={inspectorOpen}
          aria-label={inspectorOpen ? t(locale, "closeInspector") : t(locale, "openInspector")}
          onClick={() => setInspectorOpen(!inspectorOpen)}
        >
          <Icon name="panelRight" size={14} />
          <span>{t(locale, "inspector")}</span>
        </button>
      )}
      <span className="synth vault" title={inPrivateStatusText(locale, ws?.webview_inprivate)}>
        <Glyph kind={inPrivateGlyphKind(ws?.webview_inprivate)} />
        {inPrivateStatusText(locale, ws?.webview_inprivate)}
      </span>
      {ws?.workspace?.kind === "synthetic" && <span className="synth"><span className="g g-synthetic" />{t(locale, "syntheticWorkspaceChip")}</span>}
      {ws?.workspace?.kind === "encrypted" && <span className="synth vault"><Glyph kind="available" />{t(locale, "encryptedVaultChip")}</span>}
    </header>
  );
}

type Cmd = { id: string; group: "Routes" | "Actions"; label: string; area?: string; hint?: string; icon: IconName; run: () => void };

export function Palette({ onClose }: { onClose: () => void }) {
  const { navigate, theme, setTheme, density, setDensity, locale, setLocale, lock, ws, sidebarCollapsed, toggleSidebar } = useApp();
  const [query, setQuery] = useState("");
  const [sel, setSel] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const previouslyFocused = document.activeElement;
    input.current?.focus();
    return () => {
      if (previouslyFocused instanceof HTMLElement && previouslyFocused.isConnected) {
        previouslyFocused.focus();
      }
    };
  }, []);

  const commands = useMemo<Cmd[]>(() => {
    const open = !!ws?.open;
    const go = (r: Route): Cmd => ({
      id: `go-${r.id}`,
      group: "Routes",
      label: routeLabel(r.id, r.label, locale),
      area: areaLabel(r.area, locale),
      hint: routeDescription(r.id, r.description, locale),
      icon: r.icon as IconName,
      run: () => navigate(r.id),
    });
    const actions: Cmd[] = [
      { id: "theme", group: "Actions", label: `Switch to ${theme === "dark" ? "light" : "dark"} theme`, hint: t(locale, "appearance"), icon: "settings", run: () => setTheme(theme === "dark" ? "light" : "dark") },
      { id: "density", group: "Actions", label: `Use ${density === "standard" ? "compact" : "standard"} density`, hint: t(locale, "appearance"), icon: "settings", run: () => setDensity(density === "standard" ? "compact" : "standard") },
      { id: "locale", group: "Actions", label: locale === "en" ? "Switch language to العربية (Arabic RTL)" : "تبديل اللغة إلى English", hint: t(locale, "languageLabel"), icon: "settings", run: () => setLocale(locale === "en" ? "ar" : "en") },
      { id: "sidebar", group: "Actions", label: sidebarCollapsed ? t(locale, "expandSidebar") : t(locale, "collapseSidebar"), hint: `${MOD} B`, icon: "panelLeft", run: toggleSidebar },
    ];
    if (open) actions.push({ id: "lock", group: "Actions", label: t(locale, "lockWorkspace"), hint: `${MOD} Shift L`, icon: "privacy", run: () => void lock() });
    const q = query.trim().toLowerCase();
    const availableRoutes = open ? routes : routes.filter((r) => r.scope === "none");
    const routeHits = (q
      ? availableRoutes.filter((r) => {
          const enMatch = searchRoutes(query).some((m) => m.id === r.id);
          if (enMatch) return true;
          const arText = `${routeLabel(r.id, r.label, "ar")} ${areaLabel(r.area, "ar")} ${routeDescription(r.id, r.description, "ar")}`.toLowerCase();
          return q.split(/\s+/).filter(Boolean).every((term) => arText.includes(term));
        })
      : availableRoutes).map(go);
    const actionHits = actions.filter((a) => !q || a.label.toLowerCase().includes(q) || (a.hint ?? "").toLowerCase().includes(q));
    return [...routeHits, ...actionHits].slice(0, 40);
  }, [query, navigate, theme, setTheme, density, setDensity, locale, setLocale, ws, lock, sidebarCollapsed, toggleSidebar]);

  const choose = (c: Cmd | undefined) => { if (!c) return; c.run(); onClose(); };

  function onKey(e: KeyboardEvent<HTMLDivElement>) {
    if (e.key === "Escape") { e.preventDefault(); onClose(); }
    else if (e.key === "ArrowDown") { e.preventDefault(); setSel((i) => Math.min(i + 1, Math.max(0, commands.length - 1))); }
    else if (e.key === "ArrowUp") { e.preventDefault(); setSel((i) => Math.max(i - 1, 0)); }
    else if (e.key === "Home") { e.preventDefault(); setSel(0); }
    else if (e.key === "End") { e.preventDefault(); setSel(Math.max(0, commands.length - 1)); }
    else if (e.key === "Enter") { e.preventDefault(); choose(commands[sel]); }
    else if (e.key === "Tab") { e.preventDefault(); input.current?.focus(); }
  }

  useEffect(() => { box.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" }); }, [sel]);

  const routeItems = commands.filter((c) => c.group === "Routes");
  const actionItems = commands.filter((c) => c.group === "Actions");

  const renderItem = (c: Cmd, idx: number) => (
    <button
      key={c.id}
      id={`pal-${c.id}`}
      type="button"
      role="option"
      aria-selected={idx === sel}
      className={`menu-i ${idx === sel ? "on" : ""}`}
      onMouseEnter={() => setSel(idx)}
      onClick={() => choose(c)}
    >
      <Icon name={c.icon} size={15} />
      <span style={{ color: "var(--ink-1)" }}>{c.label}</span>
      {c.area && c.area !== "Home" && <span className="palette-area">{c.area}</span>}
      {c.hint && <small className="trunc">{c.hint}</small>}
    </button>
  );

  return (
    <div className="scrim" onMouseDown={(e) => { if (e.target === e.currentTarget) onClose(); }}>
      <div ref={box} className="overlay palette no-anim" role="dialog" aria-modal="true" aria-label="Search or run" onKeyDown={onKey}>
        <div className="palette-in">
          <Icon name="search" size={16} />
          <input
            ref={input}
            type="text"
            value={query}
            maxLength={128}
            placeholder={t(locale, "palettePlaceholder")}
            aria-label={locale === "ar" ? t(locale, "palettePlaceholder") : "Search or run"}
            role="combobox"
            aria-expanded={true}
            aria-autocomplete="list"
            aria-controls="palette-list"
            aria-activedescendant={commands[sel] ? `pal-${commands[sel].id}` : undefined}
            onChange={(e) => { setQuery(e.target.value); setSel(0); }}
          />
          <span className="kbd">Esc</span>
        </div>
        <div id="palette-list" className="palette-list" role="listbox">
          {commands.length === 0 && <p className="t-sm i3" style={{ padding: "12px 10px" }}>{t(locale, "noMatch")}</p>}
          {routeItems.length > 0 && (
            <>
              <div className="palette-group"><span>{t(locale, "routesGroup")}</span><span className="mono tnum">{routeItems.length}</span></div>
              {routeItems.map((c, i) => renderItem(c, i))}
            </>
          )}
          {actionItems.length > 0 && (
            <>
              <div className="palette-group"><span>{t(locale, "actionsGroup")}</span><span className="mono tnum">{actionItems.length}</span></div>
              {actionItems.map((c, i) => renderItem(c, routeItems.length + i))}
            </>
          )}
        </div>
        <div className="palette-foot">
          <span>{t(locale, "moveHint")}</span>
          <span>{t(locale, "openHint")}</span>
          <span aria-live="polite" className="sr-only">{commands.length} {commands.length === 1 ? "result" : "results"}</span>
          <span style={{ marginInlineStart: "auto" }}>{t(locale, "localOnlyLabel")} · {commands.length}</span>
        </div>
      </div>
    </div>
  );
}
