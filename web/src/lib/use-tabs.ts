import type { KeyboardEvent } from "react";

/**
 * Shared WAI-ARIA Tabs keyboard navigation handler with RTL inversion support.
 * Moves focus and active selection across roving-tabIndex tab buttons.
 */
export function handleTabKeyDown<T extends string>(
  e: KeyboardEvent<HTMLButtonElement>,
  ids: readonly T[],
  currentId: T,
  onSelect: (nextId: T) => void,
  idPrefix: string,
  orientation: "horizontal" | "vertical" | "both" = "horizontal",
) {
  const len = ids.length;
  if (len === 0) return;
  const idx = ids.indexOf(currentId);
  if (idx < 0) return;

  const isRtl = Boolean(e.currentTarget.closest("[dir='rtl']"));
  let nextIdx = -1;

  if (e.key === "Home") {
    nextIdx = 0;
  } else if (e.key === "End") {
    nextIdx = len - 1;
  } else if (orientation !== "vertical" && (e.key === "ArrowRight" || e.key === "ArrowLeft")) {
    const forward = isRtl ? e.key === "ArrowLeft" : e.key === "ArrowRight";
    nextIdx = forward ? (idx + 1) % len : (idx - 1 + len) % len;
  } else if (orientation !== "horizontal" && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
    const forward = e.key === "ArrowDown";
    nextIdx = forward ? (idx + 1) % len : (idx - 1 + len) % len;
  }

  if (nextIdx >= 0) {
    e.preventDefault();
    const nextId = ids[nextIdx];
    onSelect(nextId);
    const btn = document.getElementById(`tab-${idPrefix}-${nextId}`);
    btn?.focus();
  }
}
