import { invoke } from "@tauri-apps/api/core";
import { dispatchIdleLockedIfNeeded } from "./idle-lock";
import { useCallback, useEffect, useRef, useState } from "react";
import { visibleCommandState, type CommandLoadable, type KeyedLoadable } from "./command-state";
import { createSingleFlightGate } from "./action-gate";
import { parseSeedReason, type SeedReason } from "./seed-failure";

/** Error classes rendered by the interface (board 25). Mirrors host.rs. */
export type ErrorKind =
  | "unavailable" | "denied" | "blocked" | "missing" | "conflict" | "stale"
  | "invalid" | "corrupt" | "unsupported" | "cancelled" | "internal" | "disconnected";

/** `reason` is present only for allowlisted stable codes (Spec 108 step 2). */
export type CmdError = { kind: ErrorKind; message: string; reason?: SeedReason };

const KINDS: ReadonlySet<string> = new Set([
  "unavailable", "denied", "blocked", "missing", "conflict", "stale",
  "invalid", "corrupt", "unsupported", "cancelled", "internal", "disconnected",
]);

/** Normalizes anything thrown by `invoke` into a typed CmdError. A command
 *  that is not registered or not granted surfaces as "denied", never as data. */
export function toCmdError(raw: unknown): CmdError {
  if (raw && typeof raw === "object" && "kind" in raw && "message" in raw) {
    const { kind, message, reason } = raw as { kind: unknown; message: unknown; reason?: unknown };
    if (typeof kind === "string" && KINDS.has(kind) && typeof message === "string") {
      const parsed = parseSeedReason(reason);
      return parsed
        ? { kind: kind as ErrorKind, message: message.slice(0, 400), reason: parsed }
        : { kind: kind as ErrorKind, message: message.slice(0, 400) };
    }
  }
  const text = typeof raw === "string" ? raw : raw instanceof Error ? raw.message : "";
  if (/not allowed|not found|denied|forbidden/i.test(text)) {
    return { kind: "denied", message: "Denied: this window may not call that command" };
  }
  if (/__TAURI|invoke|window\./.test(text) || !text) {
    return { kind: "disconnected", message: "Local runtime disconnected" };
  }
  return { kind: "internal", message: "Internal: unexpected desktop failure" };
}

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (raw) {
    const err = toCmdError(raw);
    dispatchIdleLockedIfNeeded(err);
    throw err;
  }
}

export type Loadable<T> = CommandLoadable<T, CmdError>;

/** Runs a read command and keeps the last good value while reloading, so the
 *  layout never jumps. Errors stay errors; they never become empty success. */
export function useCommand<T>(command: string | null, args?: Record<string, unknown>) {
  const key = command ? `${command}:${JSON.stringify(args ?? {})}` : null;
  const [snapshot, setSnapshot] = useState<KeyedLoadable<T, CmdError>>({
    key: null, value: { status: "loading" },
  });
  const seq = useRef(0);

  const load = useCallback(async () => {
    if (!command) return;
    const mine = ++seq.current;
    try {
      const data = await call<T>(command, args);
      if (mine === seq.current) setSnapshot({ key, value: { status: "ready", data } });
    } catch (error) {
      if (mine === seq.current) setSnapshot({ key, value: { status: "error", error: error as CmdError } });
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);

  useEffect(() => {
    if (!command) {
      ++seq.current;
      return;
    }
    // Preserve an existing result only for the same exact request key. A
    // different project/command must never display the previous query's data.
    setSnapshot((prev) => prev.key === key && prev.value.status === "ready"
      ? prev
      : { key, value: { status: "loading" } });
    void load();
    // Ignore replies from a previous project or an unmounted view.
    return () => { ++seq.current; };
  }, [load, command, key]);

  // The guard also applies during render, before effects have a chance to
  // invalidate the previous snapshot after a project/command switch.
  return { state: visibleCommandState(key, snapshot), reload: load };
}

/** Wraps a mutating command with pending state and a typed outcome. */
export function useAction() {
  const [pending, setPending] = useState<string | null>(null);
  const gate = useRef(createSingleFlightGate());
  const run = useCallback(async <T,>(label: string, command: string, args?: Record<string, unknown>): Promise<{ ok: true; data: T } | { ok: false; error: CmdError }> => {
    // React state is asynchronous. Refuse a second mutation synchronously,
    // rather than clearing pending while a previous Core action is still live.
    if (!gate.current.tryEnter()) {
      return { ok: false, error: { kind: "blocked", message: "Another action is still running" } };
    }
    setPending(label);
    try {
      const data = await call<T>(command, args);
      return { ok: true, data };
    } catch (error) {
      return { ok: false, error: error as CmdError };
    } finally {
      gate.current.leave();
      setPending(null);
    }
  }, []);
  return { pending, run };
}
