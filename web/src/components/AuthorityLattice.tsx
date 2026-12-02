export function AuthorityLattice({ locale = "en" }: { locale?: "en" | "ar" }) {
  const isAr = locale === "ar";
  return (
    <figure
      className="surface-card"
      style={{ padding: "20px 24px", backgroundColor: "var(--bg-surface)" }}
      aria-label={isAr ? "مخطط بنية ميدسكيل المحلية" : "MedScale local authority architecture diagram"}
    >
      <svg
        viewBox="0 0 920 290"
        width={920}
        height={290}
        role="img"
        aria-labelledby="lattice-title"
        style={{ width: "100%", height: "auto", display: "block", direction: "ltr" }}
      >
        <title id="lattice-title">
          {isAr
            ? "تدفق البيانات من التطبيقات والأدوات عبر نواة Rust الموحدة إلى التخزين المشفر والنماذج المحلية"
            : "Unified Rust Core mediating Desktop, CLI, MCP, API and SDK calls over encrypted storage and local runtimes"}
        </title>

        {/* Left Clients */}
        <g stroke="var(--line-strong)" fill="var(--bg-elevated)" strokeWidth="1.2">
          <rect x="18" y="24" width="210" height="46" rx="8" />
          <rect x="18" y="88" width="210" height="46" rx="8" />
          <rect x="18" y="152" width="210" height="46" rx="8" />
          <rect x="18" y="216" width="210" height="46" rx="8" />
        </g>
        <g fill="var(--ink)" fontFamily="var(--font-sans)" fontSize="13" fontWeight="600" textAnchor="middle">
          <text x="123" y="51">{isAr ? "سطح المكتب (26 شاشة)" : "Desktop Workspace (26 views)"}</text>
          <text x="123" y="115">{isAr ? "أداة CLI (52 أمراً)" : "medscale CLI (52 commands)"}</text>
          <text x="123" y="179">{isAr ? "خادم MCP (16 أداة)" : "MCP Server (16 governed tools)"}</text>
          <text x="123" y="243">{isAr ? "واجهة HTTP و SDKs" : "Loopback HTTP & SDKs"}</text>
        </g>

        {/* Arrows In */}
        <g stroke="var(--blue)" strokeWidth="1.6" fill="none">
          <path d="M228 47 C290 47, 290 145, 344 145" />
          <path d="M228 111 C290 111, 290 145, 344 145" />
          <path d="M228 175 C290 175, 290 145, 344 145" />
          <path d="M228 239 C290 239, 290 145, 344 145" />
        </g>

        {/* Center Core Authority */}
        <rect x="344" y="34" width="232" height="222" rx="12" fill="var(--bg)" stroke="var(--blue)" strokeWidth="1.8" />
        <text x="460" y="72" textAnchor="middle" fill="var(--blue)" fontFamily="var(--font-mono)" fontSize="12" fontWeight="600">
          RUST CORE AUTHORITY
        </text>
        <text x="460" y="106" textAnchor="middle" fill="var(--ink)" fontFamily="var(--font-display)" fontSize="17" fontWeight="700">
          {isAr ? "نواة موحدة · 11 وحدة" : "11 Crates · 1 Boundary"}
        </text>
        <g fill="var(--ink-2)" fontFamily="var(--font-sans)" fontSize="12.5" textAnchor="middle">
          <text x="460" y="142">{isAr ? "الأدلة قبل التنفيذ دائماً" : "Evidence verified before state shifts"}</text>
          <text x="460" y="168">{isAr ? "منع الشبكة افتراضياً (Default-Deny)" : "Default-deny network broker"}</text>
          <text x="460" y="194">{isAr ? "توقيع HMAC لموافقات المستخدم" : "HMAC ConsentReceipt for writes"}</text>
          <text x="460" y="220" fill="var(--orange)">{isAr ? "توقف آمن عند حالة UNKNOWN" : "Fail-closed stop on UNKNOWN"}</text>
        </g>

        {/* Arrows Out */}
        <g stroke="var(--line-strong)" strokeWidth="1.6" fill="none">
          <path d="M576 145 C620 145, 620 55, 672 55" />
          <path d="M576 145 C620 145, 620 145, 672 145" />
          <path d="M576 145 C620 145, 620 235, 672 235" />
        </g>

        {/* Right Engines */}
        <g stroke="var(--line-strong)" fill="var(--bg-elevated)" strokeWidth="1.2">
          <rect x="672" y="22" width="230" height="66" rx="8" />
          <rect x="672" y="112" width="230" height="66" rx="8" />
          <rect x="672" y="202" width="230" height="66" rx="8" />
        </g>
        <g fontFamily="var(--font-sans)" textAnchor="middle">
          <text x="787" y="48" fill="var(--blue)" fontSize="12.5" fontWeight="600">
            {isAr ? "التخزين المشفر وسجل التدقيق" : "SQLCipher Vault & Audit Ledger"}
          </text>
          <text x="787" y="70" fill="var(--ink-2)" fontSize="11.5">
            {isAr ? "مفاتيح النظام · بصمات موثقة" : "AES-GCM + Argon2id + OS keyring"}
          </text>

          <text x="787" y="138" fill="var(--blue)" fontSize="12.5" fontWeight="600">
            {isAr ? "محركات الاستدلال والنماذج" : "7 Executed Model Runtimes"}
          </text>
          <text x="787" y="160" fill="var(--ink-2)" fontSize="11.5">
            {isAr ? "ONNX · Candle · MLX · 74 مهارة" : "tract · Candle · MLX · GLiNER · Whisper"}
          </text>

          <text x="787" y="228" fill="var(--orange)" fontSize="12.5" fontWeight="600">
            {isAr ? "مخرجات وتصدير بموافقة صريحة" : "Gated Exports & Review Outbox"}
          </text>
          <text x="787" y="250" fill="var(--ink-2)" fontSize="11.5">
            {isAr ? "حزم FHIR R4 و DICOM دون صمت" : "Loss-aware FHIR R4 · DICOM PS3.15"}
          </text>
        </g>
      </svg>
      <figcaption className="body" style={{ fontSize: "0.82rem", color: "var(--ink-3)", marginBlockStart: "8px" }}>
        {isAr
          ? "رسم معماري مبسط: واجهات المستخدم والأدوات لا تتصل بالشبكة أو القرص مباشرة بل عبر بوابة Rust Core."
          : "Every surface — Desktop, CLI, MCP, and APIs — routes through one Rust Core boundary enforcing encryption, egress policy, and explicit consent receipts."}
      </figcaption>
    </figure>
  );
}
