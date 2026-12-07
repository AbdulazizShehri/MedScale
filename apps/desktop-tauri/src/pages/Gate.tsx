import { useEffect, useMemo, useRef, useState, type FormEvent, type ReactNode } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { useApp } from "../lib/app";
import { isReturningToSample } from "../lib/first-launch";
import { inPrivateStatusText, t } from "../lib/i18n";
import { call, useAction, type CmdError } from "../lib/ipc";
import { ACTIVITY_EVENTS, AUTO_LOCK_MINUTES, shouldAutoLock } from "../lib/auto-lock";
import { clearCopiedSecretIfTracked, markSecretCopied } from "../lib/clipboard-hygiene";
import { Logo } from "../components/brand";
import { MOD } from "../components/shell";
import { Glyph, useToast } from "../components/ui";
import { DELETE_SET_ASIDE_DIALOG, MOVE_SESSION_ASIDE_DIALOG, RECOVERED_SEED_NOTICE, SET_ASIDE_DIALOG, SET_ASIDE_EXISTS_NOTICE, recoveredInterruptedSeed, vaultOpenNotice, seedFailureGuidance, setAsideOffered } from "../lib/seed-failure";
import { ConfirmPanel } from "../components/confirm";

/** Spec 108 step 2: one announced alert per failure. With a known reason the
 * plain guidance replaces Core's raw message, which can name internal paths.
 * Next steps are always explicit: nothing here retries, resets or deletes by itself. */
const RESTORE_BACKUP_DIALOG = {
  title: "Restore this backup?",
  confirm: "Restore backup",
  body: "becomes this device's vault. It opens with the passphrase and recovery codes it had when it was backed up. The current vault, if there is one, is moved beside it and kept, not deleted.",
};

function FailureAlert({ error, glyph = "failed", children }: { error: CmdError; glyph?: "failed" | "denied"; children?: ReactNode }) {
  const g = seedFailureGuidance(error.reason);
  return (
    <div className="recovery" role="alert" data-reason={error.reason}>
      <Glyph kind={glyph} />
      <div className="recovery-body">
        {g ? <><p className="recovery-title">{g.title}</p><p className="recovery-detail">{g.detail}</p></> : <p className="recovery-detail">{error.message}</p>}
        {children && <div className="recovery-actions">{children}</div>}
      </div>
    </div>
  );
}

/** Deterministic mathematical height field rendered as fine topographic dots and
 *  harmonic crest highlights (algorithmic-art informed, zero animation, purely
 *  decorative on Welcome and hidden below 1000px). */
function Topology() {
  const { dots, contours } = useMemo(() => {
    const cols = 38, rows = 20;
    const z = (u: number, v: number) =>
      Math.exp(-(((u - 0.6) ** 2) / 0.022 + ((v - 0.42) ** 2) / 0.05)) +
      0.62 * Math.exp(-(((u - 0.28) ** 2) / 0.03 + ((v - 0.72) ** 2) / 0.035)) +
      0.38 * Math.exp(-(((u - 0.86) ** 2) / 0.018 + ((v - 0.78) ** 2) / 0.03)) +
      0.07 * Math.sin(u * 13 + v * 6);
    const P = (u: number, v: number) => {
      const d = 0.38 + 0.62 * v, h = z(u, v);
      return { x: 450 + (u - 0.5) * 1180 * d, y: 170 + v * 520 - h * 150 * d, d, h };
    };
    const pts: Array<{ x: number; y: number; r: number; o: number; crest: boolean }> = [];
    const lines: string[] = [];
    for (let j = 0; j < rows; j++) {
      const seg: string[] = [];
      for (let i = 0; i < cols; i++) {
        const u = i / (cols - 1), v = j / (rows - 1), p = P(u, v);
        const crest = p.h > 0.72;
        pts.push({
          x: p.x,
          y: p.y,
          r: 0.55 + 1.15 * p.d,
          o: Math.min(0.95, 0.12 + 0.52 * v + 0.36 * Math.min(1, p.h)),
          crest,
        });
        if (j % 5 === 2 && i % 2 === 0) seg.push(`${i === 0 ? "M" : "L"}${p.x.toFixed(1)} ${p.y.toFixed(1)}`);
      }
      if (seg.length > 2) lines.push(seg.join(" "));
    }
    return { dots: pts, contours: lines };
  }, []);
  return (
    <svg className="gate-topo" viewBox="0 0 900 760" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      {contours.map((d, i) => (
        <path key={`c-${i}`} d={d} fill="none" stroke="currentColor" strokeOpacity={0.09} strokeWidth={0.75} />
      ))}
      {dots.map((d, i) => (
        <circle
          key={i}
          cx={d.x}
          cy={d.y}
          r={d.r}
          fill={d.crest ? "var(--accent)" : "currentColor"}
          fillOpacity={d.crest ? Math.min(0.75, d.o) : d.o}
        />
      ))}
    </svg>
  );
}

export function Welcome({ onContinue }: { onContinue: () => void }) {
  const { ws, refreshWorkspace, locale, setLocale } = useApp();
  const { pending, run } = useAction();
  const [error, setError] = useState<CmdError | null>(null);

  const toast = useToast();
  const [confirming, setConfirming] = useState<null | "set-aside" | "delete">(null);
  const returning = isReturningToSample(ws);
  const openingSample = pending === "synthetic";

  async function openSynthetic() {
    const r = await run<unknown>("synthetic", "workspace_open_synthetic");
    if (!r.ok) { setError(r.error); return; }
    if (recoveredInterruptedSeed(r.data)) toast({ kind: "completed", ...RECOVERED_SEED_NOTICE });
    await refreshWorkspace();
  }
  async function setAside() {
    const r = await run<unknown>("set-aside", "workspace_set_aside_synthetic");
    setConfirming(null);
    if (!r.ok) { setError(r.error); return; }
    setError(null);
    toast({ kind: "completed", title: "Sample workspace set aside", detail: "A new sample is being created." });
    try {
      await openSynthetic();
    } finally {
      await refreshWorkspace();
    }
  }
  async function deleteSetAside() {
    const r = await run<unknown>("delete-set-aside", "workspace_delete_set_aside_synthetic");
    setConfirming(null);
    if (!r.ok) { setError(r.error); return; }
    setError(null);
    toast({ kind: "completed", title: "Set-aside sample deleted" });
    await refreshWorkspace();
  }

  return (
    <main className="gate">
      <Topology />
      <div className="gate-welcome-layout">
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12 }}>
          <Logo height={28} />
          <button
            type="button"
            className="hd-lang-btn"
            aria-label={t(locale, "switchLanguageAria")}
            onClick={() => setLocale(locale === "en" ? "ar" : "en")}
          >
            {locale === "en" ? t(locale, "localeSwitchToAr") : t(locale, "localeSwitchToEn")}
          </button>
        </div>
        <div className="stack" style={{ gap: 24 }}>
          <h1 className="gate-welcome-title">
            {returning
              ? <>{t(locale, "returningTitleLine1")}<br />{t(locale, "returningTitleLine2")}</>
              : <>{t(locale, "welcomeTitleLine1")}<br />{t(locale, "welcomeTitleLine2")}</>}
          </h1>
          <div className="gate-welcome-tag">
            <span>{t(locale, "taglineWord1")}</span><span>{t(locale, "taglineWord2")}</span><span>{t(locale, "taglineWord3")}</span>
          </div>
          <p className="gate-welcome-hint">{returning ? t(locale, "welcomeReturningHint") : t(locale, "welcomeFirstHint")}</p>
          <p className="gate-welcome-hint">{t(locale, "welcomeLocalHint")}</p>
          <div className="gate-welcome-actions">
            <button type="button" className="btn btn-p lg" onClick={openSynthetic} disabled={!!pending} autoFocus>
              {openingSample ? <Glyph kind="running" /> : <span className="g g-synthetic" />}
              {openingSample ? t(locale, "openingSampleBtn") : t(locale, "trySampleBtn")}
            </button>
            <button type="button" className="btn btn-s lg" onClick={onContinue} disabled={!!pending}>
              {ws?.encrypted_vault_exists ? t(locale, "unlockEncryptedBtn") : t(locale, "createEncryptedBtn")}
            </button>
          </div>
          {openingSample && <p className="t-sm i3" role="status">{t(locale, "preparingSample")}</p>}
          {error && (
            <FailureAlert error={error}>
              {seedFailureGuidance(error.reason)?.category === "retry" && <button type="button" className="btn btn-s" onClick={openSynthetic} disabled={!!pending}>{t(locale, "tryAgain")}</button>}
              {setAsideOffered(error.reason) && (
                <button type="button" className="btn btn-s" aria-expanded={confirming === "set-aside"} onClick={() => setConfirming("set-aside")} disabled={!!pending}>
                  {t(locale, "setAsideBtn")}
                </button>
              )}
            </FailureAlert>
          )}
          {(ws?.set_aside_exists || error?.reason === "set_aside_slot_occupied") && (
            <p className="t-sm i2" style={{ marginTop: 10, whiteSpace: "normal" }}>
              {SET_ASIDE_EXISTS_NOTICE}{" "}
              <button type="button" className="btn btn-g" aria-expanded={confirming === "delete"} onClick={() => setConfirming("delete")} disabled={!!pending}>{t(locale, "deleteSetAsideBtn")}</button>
            </p>
          )}
          {confirming === "set-aside" && (
            <ConfirmPanel title={SET_ASIDE_DIALOG.title} confirmLabel={SET_ASIDE_DIALOG.confirm} busy={!!pending}
              onConfirm={setAside} onCancel={() => setConfirming(null)}>{SET_ASIDE_DIALOG.body}</ConfirmPanel>
          )}
          {confirming === "delete" && (
            <ConfirmPanel title={DELETE_SET_ASIDE_DIALOG.title} confirmLabel={DELETE_SET_ASIDE_DIALOG.confirm} busy={!!pending} destructive
              onConfirm={deleteSetAside} onCancel={() => setConfirming(null)}>{DELETE_SET_ASIDE_DIALOG.body}</ConfirmPanel>
          )}
        </div>
        <div className="gate-welcome-foot">
          <span className="st weak"><Glyph kind="available" />{t(locale, "betaSyntheticFoot")}<span className="sr-only">. </span></span>
          <span className="st weak"><Glyph kind={ws?.webview_inprivate?.active ? "available" : !ws?.webview_inprivate || ws.webview_inprivate.status === "pending" ? "pending" : "limited"} />{inPrivateStatusText(locale, ws?.webview_inprivate)}<span className="sr-only">. </span></span>
          <span>{ws?.network_default_deny ? t(locale, "noNetworkFoot") : t(locale, "networkUnknownFoot")}<span className="sr-only">. </span></span>
          <span className="mono">v{ws?.version}</span>
        </div>
      </div>
    </main>
  );
}

export function Access({ onBack, onRecoveryCodes }: { onBack: () => void; onRecoveryCodes: (shown: boolean) => void }) {
  const { ws, refreshWorkspace, locale, setLocale } = useApp();
  const exists = !!ws?.encrypted_vault_exists;
  const [mode, setMode] = useState<"unlock" | "create">(exists ? "unlock" : "create");
  const [pass, setPass] = useState("");
  const [confirm, setConfirm] = useState("");
  const [show, setShow] = useState(false);
  const [useCode, setUseCode] = useState(false);
  const [error, setError] = useState<CmdError | null>(null);
  const [codes, setCodes] = useState<string[] | null>(null);
  const [copy, setCopy] = useState<"idle" | "copied" | "failed">("idle");
  const [createFailed, setCreateFailed] = useState(false);
  const [codesHidden, setCodesHidden] = useState(false);
  // Core can fail after sealing the vault, and then the only way forward is to unlock it.
  useEffect(() => {
    if (exists && createFailed) setMode("unlock");
  }, [exists, createFailed]);
  const codesActiveRef = useRef(false);
  codesActiveRef.current = !!codes;
  async function copyCodes() {
    try {
      await navigator.clipboard.writeText((codes ?? []).join("\n"));
      markSecretCopied();
      // If recovery codes were dismissed/locked while writeText was pending, scrub immediately.
      if (!codesActiveRef.current) {
        void clearCopiedSecretIfTracked();
        return;
      }
      setCopy("copied");
    } catch {
      if (codesActiveRef.current) setCopy("failed");
    }
  }
  const { pending, run } = useAction();
  const holdingCodes = !!codes || pending === "create";
  // A reload would restart the app with the vault open and the codes gone.
  useEffect(() => {
    if (!holdingCodes) return;
    const block = (e: KeyboardEvent) => {
      if (e.key === "F5" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r")) e.preventDefault();
    };
    const noMenu = (e: MouseEvent) => e.preventDefault();
    const warnUnload = (e: BeforeUnloadEvent) => {
      e.preventDefault();
      e.returnValue = "";
    };
    window.addEventListener("keydown", block, true);
    window.addEventListener("contextmenu", noMenu, true);
    window.addEventListener("beforeunload", warnUnload);
    return () => {
      window.removeEventListener("keydown", block, true);
      window.removeEventListener("contextmenu", noMenu, true);
      window.removeEventListener("beforeunload", warnUnload);
    };
  }, [holdingCodes]);
  // The new vault is open while its codes are on screen, so this screen locks
  // like the rest of the app: after the idle limit, or on Ctrl+Shift+L.
  useEffect(() => {
    if (!codes) return;
    let last = Date.now();
    let closing = false;
    const hideAndLock = async () => {
      if (closing) return;
      closing = true;
      setCodes(null);
      setCopy("idle");
      setCodesHidden(true);
      setMode("unlock");
      void clearCopiedSecretIfTracked();
      try { await call("workspace_lock"); } catch { /* the refreshed status shows what is open */ }
      onRecoveryCodes(false);
      await refreshWorkspace();
    };
    const seen = () => { last = Date.now(); };
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "l") { e.preventDefault(); void hideAndLock(); }
    };
    ACTIVITY_EVENTS.forEach((name) => window.addEventListener(name, seen, { passive: true }));
    window.addEventListener("keydown", onKey);
    const timer = window.setInterval(() => { if (shouldAutoLock(last, Date.now())) void hideAndLock(); }, 15_000);
    return () => {
      ACTIVITY_EVENTS.forEach((name) => window.removeEventListener(name, seen));
      window.removeEventListener("keydown", onKey);
      window.clearInterval(timer);
    };
  }, [codes, onRecoveryCodes, refreshWorkspace]);
  // Clear secrets from React state and any tracked clipboard copy if this screen unmounts.
  useEffect(() => () => { setPass(""); setConfirm(""); setCodes(null); void clearCopiedSecretIfTracked(); }, []);
  const compact = exists && mode === "unlock" && !codes;

  const confirmMismatch = mode === "create" && confirm.length > 0 && pass !== confirm;

  async function submit(e: FormEvent) {
    e.preventDefault();
    setError(null);
    if (mode === "create" && pass !== confirm) { setError({ kind: "invalid", message: "Invalid: passphrases do not match" }); return; }
    if (mode === "unlock") {
      const r = useCode
        ? await run<unknown>("unlock", "workspace_unlock_with_recovery_code", { code: pass })
        : await run<unknown>("unlock", "workspace_unlock", { passphrase: pass });
      if (r.ok) {
        setPass("");
        const notice = vaultOpenNotice(r.data);
        if (notice) toast(notice);
        await refreshWorkspace();
      } else {
        if (r.error.reason !== "work_session_check_failed") setPass("");
        setError(r.error);
      }
    } else {
      onRecoveryCodes(true);
      const r = await run<{ recovery_codes: string[] }>("create", "workspace_create_encrypted", { passphrase: pass });
      setPass("");
      setConfirm("");
      if (r.ok) { setCodes(r.data.recovery_codes); } else {
        setError(r.error);
        setCreateFailed(r.error.kind !== "conflict");
        onRecoveryCodes(false);
        await refreshWorkspace();
      }
    }
  }

  const toast = useToast();
  const [moveAside, setMoveAside] = useState(false);
  async function moveSessionAside() {
    setError(null);
    const r = await run<unknown>("unlock", "workspace_unlock_moving_session_aside", useCode ? { code: pass } : { passphrase: pass });
    setMoveAside(false);
    setPass("");
    if (!r.ok) { setError(r.error); return; }
    const notice = vaultOpenNotice(r.data);
    if (notice) toast(notice);
    await refreshWorkspace();
  }
  const [restoreFrom, setRestoreFrom] = useState<string | null>(null);
  async function chooseBackup() {
    setError(null);
    try {
      const selected = await open({ multiple: false, directory: true, title: "Choose a MedScale-backup folder" });
      if (typeof selected === "string") setRestoreFrom(selected);
    } catch {
      toast({ kind: "blocked", title: "Cannot open folder chooser", detail: "Try again, or restore from the command line with medscale vault restore." });
    }
  }
  async function restoreBackup() {
    if (!restoreFrom) return;
    const r = await run<{ previous_kept_at: string | null }>("restore", "vault_restore", { folder: restoreFrom });
    setRestoreFrom(null);
    if (!r.ok) { setError(r.error); return; }
    toast({ kind: "completed", title: "Backup restored · unlock to open it", detail: r.data.previous_kept_at ? `The vault it replaced was kept at ${r.data.previous_kept_at}` : undefined });
    setMode("unlock");
    await refreshWorkspace();
  }
  async function synthetic() {
    setError(null);
    const r = await run<unknown>("synthetic", "workspace_open_synthetic");
    if (!r.ok) { setError(r.error); return; }
    if (recoveredInterruptedSeed(r.data)) toast({ kind: "completed", ...RECOVERED_SEED_NOTICE });
    await refreshWorkspace();
  }
  const [confirmSample, setConfirmSample] = useState<null | "set-aside" | "delete">(null);
  async function setAsideSample() {
    const r = await run<unknown>("set-aside", "workspace_set_aside_synthetic");
    setConfirmSample(null);
    if (!r.ok) { setError(r.error); return; }
    setError(null);
    toast({ kind: "completed", title: "Sample workspace set aside", detail: "A new sample is being created." });
    try {
      await synthetic();
    } finally {
      await refreshWorkspace();
    }
  }
  async function deleteSetAsideSample() {
    const r = await run<unknown>("delete-set-aside", "workspace_delete_set_aside_synthetic");
    setConfirmSample(null);
    if (!r.ok) { setError(r.error); return; }
    setError(null);
    toast({ kind: "completed", title: "Set-aside sample deleted" });
    await refreshWorkspace();
  }

  const vault = (
    <div>
      <span className="lbl" style={{ display: "block", marginBottom: 6 }}>Vault location</span>
      <div style={{ display: "flex", alignItems: "center", gap: 10, minHeight: 52, padding: "0 12px", border: "1px solid var(--line)", borderRadius: "var(--r-2)", background: "var(--bg-raised)" }}>
        <Glyph kind={exists ? "present" : "absent"} />
        <div style={{ display: "flex", flexDirection: "column", minWidth: 0 }}>
          <span className="mono" style={{ fontSize: 12.5 }}>desktop-encrypted</span>
          <span className="t-sm i3">{exists ? "Stored locally in this app's data folder" : "Not created yet on this device"}</span>
        </div>
      </div>
    </div>
  );
  const explain = (
    <div className="stack" style={{ gap: 0 }}>
      {[
        ["present", "Encrypted on this device", "The vault key is derived locally using Argon2id (64 MiB). Your passphrase and keys never leave this computer."],
        ["unavailable", "No accounts or cloud sign-in", "MedScale has no remote account system. Anyone with the passphrase can unlock this local vault."],
        ["absent", "Recovery codes, not password resets", "If you forget your passphrase, a recovery code issued at creation opens the vault. You can change your passphrase or replace codes anytime in Settings."],
        [
          ws?.real_phi_authorized ? "available" : "limited",
          ws?.real_phi_authorized ? "Real patient data authorized" : "Real patient data is not authorized",
          "Use synthetic or permitted test records until independent review and written real-data authorization are granted.",
        ],
      ].map(([k, t, d]) => (
        <div key={t} style={{ display: "grid", gridTemplateColumns: "20px minmax(0,1fr)", gap: 12, padding: "12px 0", borderBottom: "1px solid var(--line-subtle)" }}>
          <span style={{ marginTop: 5 }}><Glyph kind={k as "present"} /></span>
          <div><div style={{ fontSize: 13, fontWeight: 600 }}>{t}</div><div className="t-sm i2" style={{ lineHeight: "18px", marginTop: 2 }}>{d}</div></div>
        </div>
      ))}
    </div>
  );

  return (
    <main className="gate">
      <div className={compact ? "access access-compact" : "access"}>
        <section>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12 }}>
            {codes || pending === "create" ? <Logo height={18} /> : (
              <button type="button" onClick={onBack} style={{ display: "flex", alignItems: "center", gap: 12, width: "max-content" }} aria-label={t(locale, "backToWelcome")}>
                <Logo height={18} />
              </button>
            )}
            <button
              type="button"
              className="hd-lang-btn"
              aria-label={t(locale, "switchLanguageAria")}
              onClick={() => setLocale(locale === "en" ? "ar" : "en")}
            >
              {locale === "en" ? t(locale, "localeSwitchToAr") : t(locale, "localeSwitchToEn")}
            </button>
          </div>
          <div style={{ flex: 1, display: "flex", alignItems: "center", padding: "32px 0" }}>
            {codes ? (
              <div className="stack" style={{ width: 440, maxWidth: "100%", gap: 18 }}>
                <h1 className="t-h1" style={{ fontSize: 30, lineHeight: "36px", letterSpacing: "-0.025em" }}>Save your recovery codes</h1>
                <p className="t-body i2">Each code opens this vault if you lose your passphrase. These codes are shown once and are not stored anywhere MedScale can display again. Keep them somewhere safe and separate—if you close this window before saving them, unlock with your passphrase and issue a fresh set in Settings.</p>
                <div className="codes" aria-label="Recovery codes">{codes.length ? codes.map((c) => <span key={c}>{c}</span>) : <span className="i3">No recovery codes were issued for this vault.</span>}</div>
                <div className="row-gap" style={{ gap: 8 }}>
                  <button type="button" className="btn btn-s lg" onClick={() => void copyCodes()} disabled={!codes.length}>{copy === "copied" ? "Copied" : "Copy codes"}</button>
                  {copy === "failed" && <span className="t-sm i2" role="status">Couldn&apos;t copy. Select the codes and press {MOD}+C.</span>}
                </div>
                <p className="t-sm i3" style={{ margin: 0 }}>Copied codes can stay in OS clipboard history; writing them down is safer. You can replace these codes anytime in Settings → Passphrase and recovery codes.</p>
                <div><button type="button" className="btn btn-p lg" onClick={() => { void clearCopiedSecretIfTracked(); void refreshWorkspace().finally(() => onRecoveryCodes(false)); }}>I saved them · continue</button></div>
              </div>
            ) : (
              <form onSubmit={submit} className="stack" style={{ width: 420, maxWidth: "100%", gap: 20 }}>
                <div className="stack" style={{ gap: 6 }}>
                  <h1 className="t-h1" style={{ fontSize: 30, lineHeight: "36px", letterSpacing: "-0.025em" }}>{mode === "unlock" ? t(locale, "unlockTitle") : t(locale, "createTitle")}</h1>
                  <p className="t-body i2">{compact ? t(locale, "unlockCompactSub") : t(locale, "unlockFullSub")}</p>
                </div>
                {!compact && vault}
                <div>
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "baseline", marginBottom: 6 }}>
                    <label className="lbl" htmlFor="pp" style={{ marginBottom: 0 }}>{useCode ? t(locale, "recoveryCode") : t(locale, "passphrase")}</label>
                    {!useCode && mode === "create" && (
                      <span className={`mono t-mono-sm ${pass.length >= 8 ? "i2" : "i3"}`}>{pass.length}/8 min</span>
                    )}
                  </div>
                  <div className="field-row">
                    <input id="pp" type={show ? "text" : "password"} value={pass} onChange={(e) => setPass(e.target.value)} autoComplete={useCode ? "off" : mode === "unlock" ? "current-password" : "new-password"} aria-invalid={error?.kind === "invalid" || error?.kind === "denied"} style={{ flex: 1 }} autoFocus />
                    <button type="button" className="btn btn-g" onClick={() => setShow((s) => !s)}>{show ? t(locale, "hide") : t(locale, "show")}</button>
                  </div>
                  <span className="t-sm i3" style={{ display: "block", marginTop: 6 }}>{useCode ? "A code from when this vault was created. It opens the vault and stays valid until you replace the codes in Settings." : "8–256 characters. MedScale can't recover it, so keep it somewhere safe."}</span>
                  {mode === "unlock" && <button type="button" className="link t-sm" style={{ marginTop: 6 }} onClick={() => { setUseCode((c) => !c); setPass(""); setError(null); }}>{useCode ? t(locale, "usePassphrase") : t(locale, "useRecoveryCode")}</button>}
                </div>
                {mode === "create" && (
                  <div>
                    <label className="lbl" htmlFor="pp2">{t(locale, "confirmPassphrase")}</label>
                    <input id="pp2" type={show ? "text" : "password"} value={confirm} onChange={(e) => setConfirm(e.target.value)} autoComplete="new-password" aria-invalid={confirmMismatch} style={{ width: "100%" }} />
                    {confirmMismatch && <span className="t-sm" style={{ display: "block", marginTop: 5, color: "var(--sem-danger)" }} role="alert">Passphrases do not match yet.</span>}
                  </div>
                )}
                {error && (
                  <FailureAlert error={error} glyph={error.kind === "denied" ? "denied" : "failed"}>
                    {seedFailureGuidance(error.reason)?.category === "retry" && (
                      <button type="button" className="btn btn-s" onClick={synthetic} disabled={!!pending}>{t(locale, "tryAgain")}</button>
                    )}
                    {setAsideOffered(error.reason) && (
                      <button type="button" className="btn btn-s" aria-expanded={confirmSample === "set-aside"} onClick={() => setConfirmSample("set-aside")} disabled={!!pending}>
                        {t(locale, "setAsideBtn")}
                      </button>
                    )}
                  </FailureAlert>
                )}
                {(ws?.set_aside_exists || error?.reason === "set_aside_slot_occupied") && (
                  <p className="t-sm i2" style={{ margin: 0, whiteSpace: "normal" }}>
                    {SET_ASIDE_EXISTS_NOTICE}{" "}
                    <button type="button" className="btn btn-g" aria-expanded={confirmSample === "delete"} onClick={() => setConfirmSample("delete")} disabled={!!pending}>{t(locale, "deleteSetAsideBtn")}</button>
                  </p>
                )}
                {confirmSample === "set-aside" && (
                  <ConfirmPanel title={SET_ASIDE_DIALOG.title} confirmLabel={SET_ASIDE_DIALOG.confirm} busy={!!pending}
                    onConfirm={setAsideSample} onCancel={() => setConfirmSample(null)}>{SET_ASIDE_DIALOG.body}</ConfirmPanel>
                )}
                {confirmSample === "delete" && (
                  <ConfirmPanel title={DELETE_SET_ASIDE_DIALOG.title} confirmLabel={DELETE_SET_ASIDE_DIALOG.confirm} busy={!!pending} destructive
                    onConfirm={deleteSetAsideSample} onCancel={() => setConfirmSample(null)}>{DELETE_SET_ASIDE_DIALOG.body}</ConfirmPanel>
                )}
                {codesHidden && <p className="t-sm i2" role="status" style={{ margin: 0 }}>The vault locked and its recovery codes were hidden after {AUTO_LOCK_MINUTES} minutes without activity, or when you locked it. They can&apos;t be shown again: your passphrase opens the vault.</p>}
                {createFailed && exists && <p className="t-sm i2" role="status" style={{ margin: 0 }}>The vault was created, but its recovery codes couldn&apos;t be shown. Your passphrase is now the only way to open it.</p>}
                {error?.reason === "work_session_check_failed" && !moveAside && (
                  <div><button type="button" className="btn btn-g" onClick={() => setMoveAside(true)} disabled={!!pending}>Move that session aside and open…</button></div>
                )}
                {moveAside && (
                  <ConfirmPanel title={MOVE_SESSION_ASIDE_DIALOG.title} confirmLabel={MOVE_SESSION_ASIDE_DIALOG.confirm} busy={!!pending}
                    onConfirm={moveSessionAside} onCancel={() => setMoveAside(false)}>{MOVE_SESSION_ASIDE_DIALOG.body}</ConfirmPanel>
                )}
                {restoreFrom && (
                  <ConfirmPanel title={RESTORE_BACKUP_DIALOG.title} confirmLabel={RESTORE_BACKUP_DIALOG.confirm} busy={!!pending}
                    onConfirm={restoreBackup} onCancel={() => setRestoreFrom(null)}><b className="mono t-mono-sm">{restoreFrom}</b> {RESTORE_BACKUP_DIALOG.body}</ConfirmPanel>
                )}
                <div className="row-gap" style={{ gap: 14 }}>
                  <button type="submit" className="btn btn-p lg" disabled={!!pending || (useCode ? !pass.trim() : pass.length < 8)}>{pending === "unlock" || pending === "create" ? <><Glyph kind="running" />{t(locale, "workingBtn")}</> : mode === "unlock" ? t(locale, "unlockSubmitBtn") : t(locale, "createSubmitBtn")}</button>
                  {exists && !compact && mode === "create" && (
                    <button type="button" className="link t-sm" onClick={() => { setMode("unlock"); setError(null); }}>{t(locale, "unlockExistingVault")}</button>
                  )}
                </div>
                {!restoreFrom && <div><button type="button" className="link t-sm" onClick={() => void chooseBackup()} disabled={!!pending}>{t(locale, "restoreBackupBtn")}</button></div>}
                {compact ? (
                  <>
                    <button type="button" className="link t-sm access-sample" onClick={onBack} disabled={!!pending}>{t(locale, "exploreSampleInstead")}</button>
                    <details className="access-details">
                      <summary>{t(locale, "whatUnlockingDoes")}</summary>
                      <div className="stack" style={{ gap: 16, marginTop: 12 }}>{vault}{explain}<p className="t-sm i3">This build keeps one encrypted vault per device.</p></div>
                    </details>
                  </>
                ) : (
                  <>
                    <div style={{ display: "flex", alignItems: "center", gap: 12 }}><span style={{ flex: 1, height: 1, background: "var(--line)" }} /><span className="t-sm i3">or</span><span style={{ flex: 1, height: 1, background: "var(--line)" }} /></div>
                    <button type="button" className="btn btn-s lg" style={{ justifyContent: "flex-start" }} onClick={synthetic} disabled={!!pending}>
                      {pending === "synthetic" ? <Glyph kind="running" /> : <span className="g g-synthetic" />}{t(locale, "openSyntheticBtn")}
                      <span style={{ marginInlineStart: "auto", fontSize: 11.5, color: "var(--ink-3)", fontWeight: 400 }}>{t(locale, "sampleNoPassphrase")}</span>
                    </button>
                  </>
                )}
              </form>
            )}
          </div>
          <div className="row-gap" style={{ gap: 20, fontSize: 12, color: "var(--ink-3)" }}>
            <span>{t(locale, "noAccountsFoot")}</span>
            <span>{inPrivateStatusText(locale, ws?.webview_inprivate)}</span>
            {compact && !ws?.real_phi_authorized && <span>{t(locale, "realPhiNotAuth")}</span>}
            <span className="mono" style={{ fontSize: 11 }}>v{ws?.version}</span>
          </div>
        </section>
        {!compact && (
          <aside>
            <div className="sec" style={{ margin: 0 }}><span className="sec-t">{t(locale, "whatUnlockingDoes")}</span><span className="sec-rule" /></div>
            {explain}
          </aside>
        )}
      </div>
    </main>
  );
}
