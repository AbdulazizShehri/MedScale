import assert from "node:assert/strict";
import test from "node:test";
import { allLocaleKeysMatch, areaLabel, dirForLocale, I18N_KEYS, inPrivateStatusText, isRtl, patientInitials, routeLabel, t } from "./i18n.ts";

test("English and Arabic translation tables maintain exact 1:1 key parity and non-empty values", () => {
  assert.equal(allLocaleKeysMatch(), true);
  for (const key of I18N_KEYS) {
    assert.ok(t("en", key).trim().length > 0, `empty en key: ${key}`);
    assert.ok(t("ar", key).trim().length > 0, `empty ar key: ${key}`);
  }
});

test("RTL helpers map Arabic cleanly and English remains unchanged", () => {
  assert.equal(isRtl("en"), false);
  assert.equal(isRtl("ar"), true);
  assert.equal(dirForLocale("en"), "ltr");
  assert.equal(dirForLocale("ar"), "rtl");
  assert.equal(routeLabel("Patients", "Patients", "en"), "Patients");
  assert.equal(routeLabel("Patients", "Patients", "ar"), "المرضى");
  assert.equal(areaLabel("Clinical", "ar"), "السريري");
  assert.equal(patientInitials("Ada Lovelace"), "AL");
  assert.equal(patientInitials("مُحَمَّد علي"), "مع");
  assert.equal(patientInitials("—"), "?");
});

test("InPrivate status formatter exposes InPrivate token on verified runtime", () => {
  const activeEn = inPrivateStatusText("en", {
    configured: true,
    active: true,
    status: "active",
    backend: "webview2_inprivate",
    verified_by_runtime_probe: true,
    qualified: true,
  });
  assert.match(activeEn, /InPrivate/);
  const activeAr = inPrivateStatusText("ar", {
    configured: true,
    active: true,
    status: "active",
    backend: "webview2_inprivate",
    verified_by_runtime_probe: true,
    qualified: true,
  });
  assert.match(activeAr, /InPrivate/);
  assert.doesNotMatch(
    inPrivateStatusText("en", {
      configured: true,
      active: false,
      status: "probe_failed",
      backend: "webview2_inprivate",
      verified_by_runtime_probe: false,
      qualified: false,
    }),
    /^InPrivate active$/,
  );
  const unprobedEn = inPrivateStatusText("en", {
    configured: true,
    active: true,
    status: "active",
    backend: "ephemeral_webview",
    verified_by_runtime_probe: false,
    qualified: false,
  });
  assert.doesNotMatch(unprobedEn, /^InPrivate active$/);
  assert.match(unprobedEn, /probe unsupported/i);
  const webdriverEn = inPrivateStatusText("en", {
    configured: false,
    active: false,
    status: "inactive",
    backend: "webview2_inprivate",
    verified_by_runtime_probe: true,
    qualified: false,
  });
  assert.match(webdriverEn, /InPrivate (?:active|off|disabled)/);
});
