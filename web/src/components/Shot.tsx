"use client";

import { useState } from "react";
import { asset, shots, type ShotKey } from "@/lib/site";
import { MoonIcon, SunIcon } from "./Icons";

export function Shot({
  shotKey,
  lightKey,
  label,
  eager = false,
  defaultSurface = "dark",
  locale = "en",
  toggleLabels,
}: {
  shotKey: ShotKey;
  lightKey?: ShotKey;
  label?: string;
  eager?: boolean;
  defaultSurface?: "dark" | "light";
  locale?: "en" | "ar";
  toggleLabels?: { prefix: string; dark: string; light: string };
}) {
  const [surface, setSurface] = useState<"dark" | "light">(
    defaultSurface === "light" && lightKey ? "light" : "dark",
  );
  const activeKey = surface === "light" && lightKey ? lightKey : shotKey;
  const s = shots[activeKey];
  const captionPrefix = toggleLabels?.prefix ?? (locale === "ar" ? "لقطة حقيقية" : "Real screenshot");
  const darkLabel = toggleLabels?.dark ?? (locale === "ar" ? "داكن" : "Dark");
  const lightLabel = toggleLabels?.light ?? (locale === "ar" ? "فاتح" : "Light");

  return (
    <figure className="frame">
      <div className="frame-media">
        <img
          src={asset(s.src)}
          alt={locale === "ar" ? s.altAr : s.alt}
          width={s.width}
          height={s.height}
          loading={eager ? "eager" : "lazy"}
          decoding={eager ? "sync" : "async"}
          fetchPriority={eager ? "high" : undefined}
        />
      </div>
      <figcaption className="frame-caption">
        <span>
          <strong>{captionPrefix}</strong>
          {label ? ` · ${label}` : ""}
        </span>
        {lightKey ? (
          <div style={{ display: "inline-flex", gap: "6px" }}>
            <button
              type="button"
              onClick={() => setSurface("dark")}
              aria-pressed={surface === "dark"}
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: "5px",
                padding: "4px 10px",
                borderRadius: "6px",
                border: "1px solid var(--line)",
                backgroundColor: surface === "dark" ? "var(--ink)" : "var(--bg-surface)",
                color: surface === "dark" ? "var(--bg)" : "var(--ink-2)",
                fontSize: "0.76rem",
                fontWeight: 600,
                cursor: "pointer",
              }}
            >
              <MoonIcon size={12} />
              <span>{darkLabel}</span>
            </button>
            <button
              type="button"
              onClick={() => setSurface("light")}
              aria-pressed={surface === "light"}
              style={{
                display: "inline-flex",
                alignItems: "center",
                gap: "5px",
                padding: "4px 10px",
                borderRadius: "6px",
                border: "1px solid var(--line)",
                backgroundColor: surface === "light" ? "var(--ink)" : "var(--bg-surface)",
                color: surface === "light" ? "var(--bg)" : "var(--ink-2)",
                fontSize: "0.76rem",
                fontWeight: 600,
                cursor: "pointer",
              }}
            >
              <SunIcon size={12} />
              <span>{lightLabel}</span>
            </button>
          </div>
        ) : null}
      </figcaption>
    </figure>
  );
}
