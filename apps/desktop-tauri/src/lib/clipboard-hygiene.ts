/**
 * Bounded clipboard hygiene for sensitive vault secrets (recovery codes).
 *
 * Tracks ONLY copies explicitly initiated by MedScale secret views so unrelated
 * user clipboard contents are never overwritten, schedules a bounded auto-clear
 * timer, and clears on explicit dismissal, vault lock, or page unload. Note:
 * OS clipboard history managers outside the WebView remain outside app control.
 */
export const DEFAULT_SECRET_CLIPBOARD_TTL_MS = 90_000;

let trackedSecret = false;
let clearTimer: ReturnType<typeof setTimeout> | null = null;
let unloadListenerInstalled = false;

function cancelClearTimer(): void {
  if (clearTimer !== null) {
    globalThis.clearTimeout(clearTimer);
    clearTimer = null;
  }
}

function installClipboardUnloadCleanup(): void {
  if (unloadListenerInstalled || typeof globalThis.addEventListener !== "function") return;
  unloadListenerInstalled = true;
  const onLeave = () => { void clearCopiedSecretIfTracked(); };
  globalThis.addEventListener("pagehide", onLeave);
  globalThis.addEventListener("beforeunload", onLeave);
}

/** True when MedScale currently tracks an active secret copied by the user. */
export function hasTrackedClipboardSecret(): boolean {
  return trackedSecret;
}

/**
 * Record that MedScale wrote a sensitive secret (such as recovery codes) to the
 * clipboard, and arm an automatic clear timer. Calling again resets the timer.
 */
export function markSecretCopied(clearAfterMs: number = DEFAULT_SECRET_CLIPBOARD_TTL_MS): void {
  trackedSecret = true;
  cancelClearTimer();
  installClipboardUnloadCleanup();
  const boundedMs = Number.isFinite(clearAfterMs) && clearAfterMs > 0 ? clearAfterMs : DEFAULT_SECRET_CLIPBOARD_TTL_MS;
  clearTimer = globalThis.setTimeout(() => {
    void clearCopiedSecretIfTracked();
  }, boundedMs);
}

/**
 * Best-effort clear of the clipboard ONLY if MedScale tracked a copied secret.
 * Returns true if a tracked secret was cleared (or attempted), false otherwise.
 */
export async function clearCopiedSecretIfTracked(): Promise<boolean> {
  if (!trackedSecret) return false;
  trackedSecret = false;
  cancelClearTimer();
  try {
    const clipboard = globalThis.navigator?.clipboard;
    if (clipboard && typeof clipboard.writeText === "function") {
      await clipboard.writeText("");
    }
  } catch {
    // Restricted or unfocused WebView clipboard access must never break lock/navigation.
  }
  return true;
}

/** Deterministic reset hook for unit tests only. */
export function resetClipboardTrackerForTests(): void {
  trackedSecret = false;
  cancelClearTimer();
}
