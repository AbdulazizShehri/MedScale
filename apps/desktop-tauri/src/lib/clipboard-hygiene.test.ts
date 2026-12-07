import { afterEach, describe, it } from "node:test";
import assert from "node:assert/strict";
import {
  clearCopiedSecretIfTracked,
  hasTrackedClipboardSecret,
  markSecretCopied,
  resetClipboardTrackerForTests,
} from "./clipboard-hygiene.ts";

const originalDescriptor = Object.getOwnPropertyDescriptor(globalThis, "navigator");

function mockClipboard(impl: { writeText?: (value: string) => Promise<void> } | null): void {
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: impl === null ? {} : { clipboard: impl },
  });
}

afterEach(() => {
  resetClipboardTrackerForTests();
  if (originalDescriptor) {
    Object.defineProperty(globalThis, "navigator", originalDescriptor);
  } else {
    delete (globalThis as { navigator?: unknown }).navigator;
  }
});

describe("clipboard-hygiene", () => {
  it("never overwrites unrelated clipboard contents when no secret was tracked", async () => {
    let calls = 0;
    mockClipboard({
      writeText: async () => {
        calls += 1;
      },
    });
    assert.equal(hasTrackedClipboardSecret(), false);
    const cleared = await clearCopiedSecretIfTracked();
    assert.equal(cleared, false);
    assert.equal(calls, 0);
  });

  it("clears a tracked secret exactly once on lock or dismissal", async () => {
    const written: string[] = [];
    mockClipboard({
      writeText: async (text: string) => {
        written.push(text);
      },
    });
    markSecretCopied(60_000);
    assert.equal(hasTrackedClipboardSecret(), true);

    assert.equal(await clearCopiedSecretIfTracked(), true);
    assert.deepEqual(written, [""]);
    assert.equal(hasTrackedClipboardSecret(), false);

    assert.equal(await clearCopiedSecretIfTracked(), false);
    assert.deepEqual(written, [""]);
  });

  it("auto-clears a tracked secret after the bounded TTL expires", async () => {
    const written: string[] = [];
    mockClipboard({
      writeText: async (text: string) => {
        written.push(text);
      },
    });
    markSecretCopied(30);
    await new Promise((resolve) => setTimeout(resolve, 90));
    assert.deepEqual(written, [""]);
    assert.equal(hasTrackedClipboardSecret(), false);
  });

  it("re-arming resets the timer without double-clearing", async () => {
    const written: string[] = [];
    mockClipboard({
      writeText: async (text: string) => {
        written.push(text);
      },
    });
    markSecretCopied(35);
    await new Promise((resolve) => setTimeout(resolve, 15));
    markSecretCopied(45);
    await new Promise((resolve) => setTimeout(resolve, 28));
    // Prior timer must have been cancelled; second timer hasn't fired yet.
    assert.deepEqual(written, []);
    assert.equal(hasTrackedClipboardSecret(), true);

    await new Promise((resolve) => setTimeout(resolve, 40));
    assert.deepEqual(written, [""]);
    assert.equal(hasTrackedClipboardSecret(), false);
  });

  it("fails safely if clipboard API is missing or rejects", async () => {
    mockClipboard(null);
    markSecretCopied(60_000);
    assert.equal(await clearCopiedSecretIfTracked(), true);
    assert.equal(hasTrackedClipboardSecret(), false);

    mockClipboard({
      writeText: async () => {
        throw new Error("permission denied");
      },
    });
    markSecretCopied(60_000);
    await clearCopiedSecretIfTracked();
    assert.equal(hasTrackedClipboardSecret(), false);
  });

  it("falls back to bounded default TTL on invalid inputs and clears on pagehide", async () => {
    const written: string[] = [];
    const listeners = new Map<string, () => void>();
    const origAdd = globalThis.addEventListener;
    Object.defineProperty(globalThis, "addEventListener", {
      configurable: true,
      value: (type: string, fn: () => void) => { listeners.set(type, fn); },
    });
    try {
      mockClipboard({
        writeText: async (text: string) => { written.push(text); },
      });
      for (const badTtl of [0, -10, Number.NaN, Number.POSITIVE_INFINITY]) {
        markSecretCopied(badTtl);
        assert.equal(hasTrackedClipboardSecret(), true);
      }
      // Re-arm with invalid TTL would use 90s default, then fire registered pagehide listener.
      const pagehide = listeners.get("pagehide");
      assert.ok(pagehide, "pagehide listener registered when secret is marked");
      pagehide();
      await new Promise((resolve) => setTimeout(resolve, 10));
      assert.deepEqual(written, [""]);
      assert.equal(hasTrackedClipboardSecret(), false);
    } finally {
      Object.defineProperty(globalThis, "addEventListener", {
        configurable: true,
        value: origAdd,
      });
    }
  });
});
