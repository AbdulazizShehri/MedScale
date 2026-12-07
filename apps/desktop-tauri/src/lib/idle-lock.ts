export const IDLE_LOCKED_REASON = "idle_locked";
export const IDLE_LOCKED_EVENT = "medscale:idle-locked";

export function dispatchIdleLockedIfNeeded(err: { kind?: string; reason?: string; message: string }): boolean {
  if (err.reason !== IDLE_LOCKED_REASON || typeof window === "undefined") return false;
  window.dispatchEvent(new CustomEvent<{ message: string }>(IDLE_LOCKED_EVENT, { detail: { message: err.message } }));
  return true;
}
