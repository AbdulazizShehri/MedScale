export type Locale = "en" | "ar";

export type WebViewInPrivateInfo = {
  configured: boolean;
  active: boolean;
  status: string;
  backend: string;
  verified_by_runtime_probe: boolean;
  qualified: boolean;
};

export function isRtl(locale: Locale): boolean {
  return locale === "ar";
}

export function dirForLocale(locale: Locale): "ltr" | "rtl" {
  return locale === "ar" ? "rtl" : "ltr";
}

export function inPrivateGlyphKind(info?: WebViewInPrivateInfo | null): "available" | "pending" | "limited" {
  if (!info || info.status === "pending") return "pending";
  if (info.active && info.verified_by_runtime_probe !== false) return "available";
  return "limited";
}

export function inPrivateStatusText(locale: Locale, info?: WebViewInPrivateInfo | null): string {
  if (!info || info.status === "pending") {
    return locale === "ar" ? "جارٍ التحقق من وضع InPrivate…" : "Verifying WebView InPrivate…";
  }
  if (info.active && info.verified_by_runtime_probe === false) {
    return locale === "ar"
      ? "تمت تهيئة الجلسة المؤقتة (دون فحص وقت التشغيل)"
      : "Ephemeral WebView configured (runtime probe unsupported)";
  }
  if (info.active) {
    return locale === "ar" ? "وضع التصفح الخاص InPrivate نشط" : "InPrivate active";
  }
  if (!info.configured) {
    return locale === "ar" ? "وضع اختبار WebDriver (InPrivate معطّل)" : "WebDriver test mode (InPrivate off)";
  }
  return locale === "ar" ? "تعذّر التحقق من وضع InPrivate" : "WebView InPrivate unverified";
}

const AREA_AR: Record<string, string> = {
  Home: "الرئيسية",
  Clinical: "السريري",
  Intelligence: "الذكاء",
  Research: "الأبحاث",
  Operations: "العمليات",
  Governance: "الحوكمة",
  Utility: "الأدوات",
};

const ROUTE_AR: Record<string, { label: string; description: string }> = {
  Home: { label: "الرئيسية", description: "نظرة عامة على مساحة العمل وقائمة المراجعة" },
  Patients: { label: "المرضى", description: "الحالات المعتمدة داخل هذه الخزنة" },
  Documents: { label: "المستندات", description: "المصادر المستوردة والاستخراج" },
  Insights: { label: "المؤشرات", description: "تغطية الفوج من الإسقاطات الموثوقة" },
  Evidence: { label: "الأدلة", description: "مدونة الأدلة المحلية المؤرخة بالإصدارات" },
  Projects: { label: "المشاريع", description: "المشاريع والتجارب والمراجع" },
  Data: { label: "البيانات", description: "المصادر الخاضعة للحوكمة واللقطات" },
  Browse: { label: "التصفح", description: "جلب محكوم ضمن قائمة السماح" },
  Analytics: { label: "التحليلات", description: "استعلامات قراءة فقط على اللقطات" },
  Knowledge: { label: "المعرفة", description: "البحث المفهرس ولوحات العمل" },
  "Research OS": { label: "نظام الأبحاث", description: "مستويات المركز والحوسبة والحزم والاتحاد" },
  Models: { label: "النماذج", description: "حزم النماذج المقبولة وبيئة التشغيل" },
  MedAgent: { label: "الوكيل الطبي", description: "تشغيل الوكلاء المرتبط بالأدلة" },
  "Model Fleet": { label: "أسطول النماذج", description: "مسارات مستقلة ومقارنات" },
  Workflows: { label: "سير العمل", description: "إجراءات مضبوطة تبدأ بالمراجعة" },
  Tasks: { label: "المهام", description: "مهام مراجعة مرتبطة ببصمات البيانات" },
  Messages: { label: "الرسائل", description: "معاينات رسائل مرتبطة بالإجراءات" },
  Collaboration: { label: "التعاون", description: "الغرف والمناقشات والمهام" },
  Audio: { label: "الصوتيات", description: "تتبّع الصوت والتفريغ المحلي" },
  Privacy: { label: "الخصوصية", description: "تصنيفات البيانات وقرارات الخروج" },
  "Audit Trail": { label: "سجل التدقيق", description: "سجل الإفصاحات والعمليات" },
  Exports: { label: "التصدير", description: "وضع تبادل FHIR R4 الواعي بالفقد" },
  Integrations: { label: "التكاملات", description: "حالة التكامل عبر الوسيط المحلي" },
  Help: { label: "المساعدة والملاحظات", description: "الإبلاغ عن خلل أو التحقق من التحديثات" },
  Settings: { label: "الإعدادات", description: "المظهر واللغة والخصوصية والتأهيل" },
  About: { label: "حول MedScale", description: "الإصدار وبيئة التشغيل والتراخيص" },
};

export function areaLabel(area: string, locale: Locale): string {
  return locale === "ar" ? (AREA_AR[area] ?? area) : area;
}

export function routeLabel(id: string, fallback: string, locale: Locale): string {
  return locale === "ar" ? (ROUTE_AR[id]?.label ?? fallback) : fallback;
}

export function routeDescription(id: string, fallback: string, locale: Locale): string {
  return locale === "ar" ? (ROUTE_AR[id]?.description ?? fallback) : fallback;
}

const EN = {
  // Shell & navigation
  primaryNav: "Primary navigation",
  workspaceSections: "Workspace sections",
  skipToMain: "Skip to main content",
  collapseSidebar: "Collapse sidebar",
  expandSidebar: "Expand sidebar",
  searchOrRun: "Search or run",
  noWorkspaceOpen: "No workspace open",
  openWorkspaceSettings: "No workspace open, open settings",
  openSettingsNamed: "open workspace settings",
  encryptedVaultOpen: "encrypted vault open",
  sampleFixturesOpen: "sample fixtures open",
  unlockVaultToBegin: "unlock a vault to begin",
  localRuntime: "Local runtime",
  runtimeDetailsTitle: "Runtime and version details",
  noDefaultEgress: "No default egress",
  egressOpen: "Egress open",
  idleStatus: "idle",
  idleNoVault: "Idle · no vault loaded",
  lockWorkspace: "Lock workspace",
  inspector: "Inspector",
  openInspector: "Open inspector panel",
  closeInspector: "Close inspector panel",
  syntheticWorkspaceChip: "Synthetic workspace",
  encryptedVaultChip: "Encrypted vault",
  lockingBanner: "Locking workspace… A large vault can take a moment. Keep MedScale open.",
  lockFailedPrefix: "The workspace is still open: it could not be locked.",
  routesGroup: "Routes",
  actionsGroup: "Actions",
  palettePlaceholder: "Go to a route or run a command",
  noMatch: "No match. Search covers desktop routes and app commands only.",
  moveHint: "↑↓ move",
  openHint: "Enter open",
  localOnlyLabel: "Local only",
  localeSwitchToAr: "العربية",
  localeSwitchToEn: "English",
  switchLanguageAria: "Switch interface language between English and Arabic",

  // Gate (Welcome & Access)
  returningTitleLine1: "Return to your",
  returningTitleLine2: "sample workspace",
  welcomeTitleLine1: "Your local AI",
  welcomeTitleLine2: "workspace",
  taglineWord1: "Evidence.",
  taglineWord2: "Privacy.",
  taglineWord3: "Scale.",
  welcomeReturningHint: "Pick up with the same two fictional subjects. There is nothing to sign in to.",
  welcomeFirstHint: "Start with two fictional subjects. No sign-in, payment, or patient data needed.",
  welcomeLocalHint: "Your workspace stays on this computer unless you choose to export it or connect something.",
  trySampleBtn: "Try MedScale with sample data",
  openingSampleBtn: "Opening sample workspace…",
  unlockEncryptedBtn: "Unlock your encrypted workspace",
  createEncryptedBtn: "Create an encrypted workspace",
  preparingSample: "Preparing the two fictional sample subjects locally. This takes a few seconds on first open.",
  tryAgain: "Try again",
  setAsideBtn: "Set the sample workspace aside…",
  deleteSetAsideBtn: "Delete set-aside sample…",
  betaSyntheticFoot: "Beta · synthetic data only · runs on this device",
  noNetworkFoot: "No network access unless you allow it",
  networkUnknownFoot: "Network status unknown",
  backToWelcome: "Back to Welcome",
  unlockTitle: "Unlock workspace",
  createTitle: "Create encrypted vault",
  unlockCompactSub: "Enter your passphrase to open this workspace on this device.",
  unlockFullSub: "Your passphrase decrypts this vault on this device. It is not an account and it is never sent anywhere.",
  passphrase: "Passphrase",
  recoveryCode: "Recovery code",
  hide: "Hide",
  show: "Show",
  usePassphrase: "Use my passphrase",
  useRecoveryCode: "Use a recovery code",
  confirmPassphrase: "Confirm passphrase",
  workingBtn: "Working…",
  unlockSubmitBtn: "Unlock workspace",
  createSubmitBtn: "Create vault",
  unlockExistingVault: "Unlock existing vault",
  restoreBackupBtn: "Restore from a backup…",
  exploreSampleInstead: "Explore sample data instead",
  openSyntheticBtn: "Open synthetic workspace",
  sampleNoPassphrase: "sample data · no passphrase",
  noAccountsFoot: "No sign-in · no accounts · no cloud",
  realPhiNotAuth: "Real patient data is not authorized",
  whatUnlockingDoes: "What unlocking does",

  // Settings & About
  settingsTitle: "Settings",
  settingsSub: "Read-only facts are shown as status. Anything you can change is a control.",
  appearance: "Appearance",
  workspace: "Workspace",
  crashRecovery: "Crash recovery",
  privacyAndNetwork: "Privacy & network",
  qualification: "Qualification",
  keyboard: "Keyboard",
  themeLabel: "Theme",
  themeDetail: "Saved on this device. Also available from the command palette.",
  dark: "Dark",
  light: "Light",
  densityLabel: "Density",
  densityDetail: "Compact tightens rows, padding and gaps. Type size does not change.",
  standard: "Standard",
  compact: "Compact",
  languageLabel: "Language",
  languageDetail: "Switches the interface language and layout direction (LTR / RTL).",
  englishOption: "English",
  arabicOption: "العربية",
  webviewPrivacyLabel: "WebView privacy",
  webviewPrivacyDetail: "Normal builds run the UI window in InPrivate mode with zero disk browsing state.",
  reduceMotionLabel: "Reduce motion",
  followsSystem: "Follows system",
  lockNow: "Lock now",
  unlockWorkspace: "Unlock workspace",
  openWorkspace: "Open workspace",

  // Models, Audio, Governance & Clinical UX
  anyLanguage: "Any language",
  langEnglish: "English",
  langArabic: "Arabic",
  langMultilingual: "Multilingual",
  localModelStorage: "Local model & speech storage",
  sweepOrphansBtn: "Clean orphaned partials",
  noOrphansText: "No orphaned partial downloads.",
  liveHardwarePreflight: "Auto-detected hardware",
  interopSectionTitle: "Healthcare interchange pipeline",
  mcpPolicySectionTitle: "MCP endpoint & tool policy",
  qualDistributionTitle: "Catalog qualification tiers",
  qualCataloged: "Cataloged",
  qualDownloadable: "Downloadable opt-in",
  qualRuntimeCompatible: "Runtime-compatible",
  qualInferenceTested: "Inference-tested",
  qualEntityF1Benchmarked: "Entity-F1 benchmarked",
  qualClinicallyEvaluated: "Clinically evaluated",
  localPacksTitle: "Local model packs storage",
  sweepPackPartialsBtn: "Sweep pack partials",
  removePackBtn: "Remove pack",
  confirmRemovePackTitle: "Remove local pack?",
  confirmRemovePackBody: "Removes the pack from the active Core session and deletes its local pack folder when stored under the app data folder. You can re-download or re-admit it later.",
  noLocalPacks: "No standalone local pack folders stored outside the workspace fixture.",
} as const;

export type I18nKey = keyof typeof EN;

const AR: Record<I18nKey, string> = {
  // Shell & navigation
  primaryNav: "التنقل الرئيسي",
  workspaceSections: "أقسام مساحة العمل",
  skipToMain: "التخطي إلى المحتوى الرئيسي",
  collapseSidebar: "طيّ الشريط الجانبي",
  expandSidebar: "توسيع الشريط الجانبي",
  searchOrRun: "بحث أو تنفيذ",
  noWorkspaceOpen: "لا توجد مساحة عمل مفتوحة",
  openWorkspaceSettings: "لا توجد مساحة عمل مفتوحة، افتح الإعدادات",
  openSettingsNamed: "افتح إعدادات مساحة العمل",
  encryptedVaultOpen: "خزنة مشفرة مفتوحة",
  sampleFixturesOpen: "بيانات عينة تجريبية مفتوحة",
  unlockVaultToBegin: "افتح خزنة للبدء",
  localRuntime: "التشغيل المحلي",
  runtimeDetailsTitle: "تفاصيل بيئة التشغيل والإصدار",
  noDefaultEgress: "لا خروج شبكي افتراضي",
  egressOpen: "خروج شبكي مفعّل",
  idleStatus: "خامل",
  idleNoVault: "خامل · لا توجد خزنة محمّلة",
  lockWorkspace: "قفل مساحة العمل",
  inspector: "الفاحص",
  openInspector: "فتح لوحة الفاحص",
  closeInspector: "إغلاق لوحة الفاحص",
  syntheticWorkspaceChip: "مساحة عمل تجريبية",
  encryptedVaultChip: "خزنة مشفرة",
  lockingBanner: "جارٍ قفل مساحة العمل… قد تستغرق الخزنة الكبيرة لحظات. أبقِ MedScale مفتوحًا.",
  lockFailedPrefix: "لا تزال مساحة العمل مفتوحة: تعذّر قفلها.",
  routesGroup: "الصفحات",
  actionsGroup: "الإجراءات",
  palettePlaceholder: "انتقل إلى صفحة أو نفّذ أمرًا",
  noMatch: "لا توجد نتائج مطابقة. يشمل البحث صفحات التطبيق وأوامره فقط.",
  moveHint: "↑↓ تنقل",
  openHint: "Enter فتح",
  localOnlyLabel: "محلي فقط",
  localeSwitchToAr: "العربية",
  localeSwitchToEn: "English",
  switchLanguageAria: "تبديل لغة الواجهة بين الإنجليزية والعربية",

  // Gate (Welcome & Access)
  returningTitleLine1: "العودة إلى",
  returningTitleLine2: "مساحة العينة",
  welcomeTitleLine1: "بيئة ذكاء اصطناعي",
  welcomeTitleLine2: "محلية بالكامل",
  taglineWord1: "دليل.",
  taglineWord2: "خصوصية.",
  taglineWord3: "نطاق.",
  welcomeReturningHint: "واصل العمل على الحالتين التجريبيتين نفسيهما. لا يلزم تسجيل الدخول.",
  welcomeFirstHint: "ابدأ بحالتين افتراضيتين. دون حساب أو دفع أو بيانات مرضى حقيقية.",
  welcomeLocalHint: "تبقى مساحة عملك على هذا الجهاز ما لم تختر التصدير أو الربط صراحةً.",
  trySampleBtn: "جرّب MedScale ببيانات عينة",
  openingSampleBtn: "جارٍ فتح مساحة العينة…",
  unlockEncryptedBtn: "افتح خزنتك المشفرة",
  createEncryptedBtn: "أنشئ خزنة مشفرة",
  preparingSample: "جارٍ تجهيز حالتي العينة محليًا. قد يستغرق الفتح الأول بضع ثوانٍ.",
  tryAgain: "حاول مرة أخرى",
  setAsideBtn: "انقل مساحة العينة جانبًا…",
  deleteSetAsideBtn: "حذف العينة المنقولة جانبًا…",
  betaSyntheticFoot: "نسخة تجريبية · بيانات مصطنعة فقط · تعمل محليًا",
  noNetworkFoot: "لا اتصال بالشبكة ما لم تسمح به",
  networkUnknownFoot: "حالة الشبكة غير معروفة",
  backToWelcome: "العودة إلى شاشة الترحيب",
  unlockTitle: "فتح مساحة العمل",
  createTitle: "إنشاء خزنة مشفرة",
  unlockCompactSub: "أدخل عبارة المرور لفتح مساحة العمل على هذا الجهاز.",
  unlockFullSub: "تقوم عبارة المرور بفك تشفير الخزنة محليًا على هذا الجهاز، ولا تُرسل إلى أي مكان.",
  passphrase: "عبارة المرور",
  recoveryCode: "رمز الاسترداد",
  hide: "إخفاء",
  show: "إظهار",
  usePassphrase: "استخدام عبارة المرور",
  useRecoveryCode: "استخدام رمز الاسترداد",
  confirmPassphrase: "تأكيد عبارة المرور",
  workingBtn: "جارٍ التنفيذ…",
  unlockSubmitBtn: "فتح مساحة العمل",
  createSubmitBtn: "إنشاء الخزنة",
  unlockExistingVault: "فتح خزنة موجودة",
  restoreBackupBtn: "الاستعادة من نسخة احتياطية…",
  exploreSampleInstead: "استكشاف بيانات العينة بدلًا من ذلك",
  openSyntheticBtn: "فتح مساحة العينة التجريبية",
  sampleNoPassphrase: "بيانات عينة · دون عبارة مرور",
  noAccountsFoot: "دون تسجيل دخول · دون حسابات · دون سحابة",
  realPhiNotAuth: "بيانات المرضى الحقيقية غير مصرّح بها",
  whatUnlockingDoes: "كيف يعمل فتح الخزنة",

  // Settings & About
  settingsTitle: "الإعدادات",
  settingsSub: "الحقائق غير القابلة للتعديل تُعرض كحالة، وكل ما يمكنك تغييره أداة تحكم.",
  appearance: "المظهر واللغة",
  workspace: "مساحة العمل",
  crashRecovery: "الاسترداد بعد الأعطال",
  privacyAndNetwork: "الخصوصية والشبكة",
  qualification: "التأهيل والاعتماد",
  keyboard: "اختصارات لوحة المفاتيح",
  themeLabel: "السمة",
  themeDetail: "يُحفظ محليًا على هذا الجهاز، ومتاح أيضًا من لوحة الأوامر.",
  dark: "داكن",
  light: "فاتح",
  densityLabel: "الكثافة",
  densityDetail: "الوضع المضغوط يقلّل المسافات والهوامش دون تغيير حجم الخط.",
  standard: "قياسي",
  compact: "مضغوط",
  languageLabel: "اللغة والاتجاه",
  languageDetail: "يبدّل لغة الواجهة واتجاه التخطيط (من اليسار أو اليمين).",
  englishOption: "English",
  arabicOption: "العربية",
  webviewPrivacyLabel: "خصوصية نافذة العرض",
  webviewPrivacyDetail: "تعمل الإصدارات العادية بوضع InPrivate دون تخزين حالة تصفح على القرص.",
  reduceMotionLabel: "تقليل الحركة",
  followsSystem: "يتبع النظام",
  lockNow: "قفل الآن",

  // Models, Audio, Governance & Clinical UX
  anyLanguage: "كل اللغات",
  langEnglish: "الإنجليزية",
  langArabic: "العربية",
  langMultilingual: "متعدد اللغات",
  localModelStorage: "تخزين النماذج والصوت المحلي",
  sweepOrphansBtn: "تنظيف التنزيلات المتوقفة",
  noOrphansText: "لا توجد تنزيلات جزئية متبقية.",
  liveHardwarePreflight: "العتاد المكتشف تلقائيًا",
  interopSectionTitle: "بوابة تبادل البيانات الصحية",
  mcpPolicySectionTitle: "سياسة نقاط MCP والأدوات",
  qualDistributionTitle: "مستويات تأهيل الفهرس",
  qualCataloged: "مفهرس",
  qualDownloadable: "قابل للتنزيل بموافقة",
  qualRuntimeCompatible: "متوافق مع التشغيل",
  qualInferenceTested: "مختبر للاستدلال",
  qualEntityF1Benchmarked: "مُقاس على F1 للكيانات",
  qualClinicallyEvaluated: "مقيّم سريريًا",
  localPacksTitle: "تخزين حزم النماذج المحلية",
  sweepPackPartialsBtn: "تنظيف التنزيلات المتوقفة للحزم",
  removePackBtn: "إزالة الحزمة",
  confirmRemovePackTitle: "إزالة الحزمة المحلية؟",
  confirmRemovePackBody: "تُزال الحزمة من الجلسة النشطة للنواة وتُحذف مجلدتها المحلية عند حفظها داخل بيانات التطبيق. يمكنك إعادة تنزيلها أو اعتمادها لاحقًا.",
  noLocalPacks: "لا توجد مجلدات حزم محلية مستقلة محفوظة حاليًا.",
  unlockWorkspace: "فتح قفل مساحة العمل",
  openWorkspace: "فتح مساحة العمل",
};

/** Extracts up to two uppercase initial characters, stripping Unicode combining
 *  marks (such as Arabic harakat) before tokenizing words. */
export function patientInitials(name: string): string {
  const parts = name
    .replace(/\p{M}/gu, "")
    .replace(/[^\p{L}\s]/gu, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean);
  return (parts.length ? parts.slice(0, 2).map((p) => Array.from(p)[0] ?? "") : ["?"]).join("").toUpperCase();
}

export const I18N_KEYS = Object.keys(EN) as readonly I18nKey[];

export function t(locale: Locale, key: I18nKey): string {
  return locale === "ar" ? AR[key] : EN[key];
}

export function allLocaleKeysMatch(): boolean {
  const enKeys = Object.keys(EN).sort();
  const arKeys = Object.keys(AR).sort();
  return enKeys.length === arKeys.length && enKeys.every((k, i) => k === arKeys[i]);
}
