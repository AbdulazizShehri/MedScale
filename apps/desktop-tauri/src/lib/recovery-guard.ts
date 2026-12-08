import { useEffect } from "react";

/** Guards shown recovery codes against accidental reload, context-menu exposure,
 *  or window close until the user explicitly confirms they saved them (#457). */
export function useRecoverySecretGuard(active: boolean): void {
  useEffect(() => {
    if (!active) return;
    const block = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (
        e.key === "F5"
        || (mod && k === "r")
        || e.key === "F12"
        || (mod && e.shiftKey && (k === "i" || k === "j" || k === "c"))
        || (mod && k === "u")
        || (mod && k === "s")
        || (mod && k === "p")
      ) {
        e.preventDefault();
      }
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
  }, [active]);
}
