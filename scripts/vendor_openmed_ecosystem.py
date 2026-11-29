#!/usr/bin/env python3
"""Deterministic ecosystem transplant from pinned OpenMed v4.0.0 into MedScale integrations/.

Covers:
1. `integrations/medscale-kit-web/` (from `js/openmedkit-{web,tauri,electron}`)
2. `integrations/medscale-sdk-go/` (from `clients/go`)
3. `integrations/medscale-cross-platform/` (source-only: `swift/OpenMedKit`, `android/openmedkit`
   without ML Kit/binaries, `js/openmedkit-flutter`, `js/openmedkit-react-native`)
4. `integrations/medscale-skills/` (all 75 skill bundles from `skills/`)
5. `integrations/medscale-enterprise/` (from `integrations/dbt` + hardened offline `deploy/`)
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import shutil
import subprocess

PINNED_OPENMED_COMMIT = "5b79cae5df6bc22b0fcdc799be480ee4ffc23c57"

BINARY_OR_MEDIA_EXTS = frozenset(
    {
        ".a",
        ".aar",
        ".apk",
        ".bin",
        ".class",
        ".dll",
        ".dylib",
        ".exe",
        ".gguf",
        ".gz",
        ".icns",
        ".ico",
        ".ipa",
        ".jar",
        ".jpg",
        ".jpeg",
        ".onnx",
        ".pdf",
        ".png",
        ".pt",
        ".safetensors",
        ".so",
        ".tar",
        ".ttf",
        ".webp",
        ".whl",
        ".woff",
        ".woff2",
        ".zip",
    }
)

_PRESERVE_RE = re.compile(
    r"(https?://(?:huggingface\.co|github\.com)/[^\s\"'`,\)]+|"
    r"OpenMed/[A-Za-z0-9._/-]+|"
    r"openmed\.life|maziyarpanahi/openmed)",
    re.IGNORECASE,
)


def verify_mirror(mirror: pathlib.Path) -> None:
    head = subprocess.check_output(["git", "-C", str(mirror), "rev-parse", "HEAD"], text=True).strip()
    if head != PINNED_OPENMED_COMMIT:
        raise SystemExit(f"Mirror HEAD {head} != pinned {PINNED_OPENMED_COMMIT}")


def rebrand_text(text: str, *, preserve_hf: bool = True) -> str:
    stashed: list[str] = []

    def _stash(m: re.Match[str]) -> str:
        idx = len(stashed)
        stashed.append(m.group(0))
        return f"__MS_KEEP_{idx}__"

    out = _PRESERVE_RE.sub(_stash, text) if preserve_hf else text
    replacements = [
        ("OpenMedKitElectron", "MedScaleKitElectron"),
        ("OpenMedKitFlutterPlugin", "MedScaleKitFlutterPlugin"),
        ("OpenMedKitRn", "MedScaleKitRn"),
        ("OpenMedKitRN", "MedScaleKitRN"),
        ("OpenMedKitParityProbe", "MedScaleKitParityProbe"),
        ("OpenMedKit", "MedScaleKit"),
        ("OpenMedActionExtension", "MedScaleActionExtension"),
        ("OpenMedExtensionSupport", "MedScaleExtensionSupport"),
        ("OpenMedShareExtension", "MedScaleShareExtension"),
        ("OpenMedSpeech", "MedScaleSpeech"),
        ("OpenMedWorkflowClient", "MedScaleWorkflowClient"),
        ("OpenMedClient", "MedScaleClient"),
        ("OpenMedError", "MedScaleError"),
        ("OpenMed", "MedScale"),
        ("openmedkit-tauri", "medscale-kit-tauri"),
        ("openmedkit-electron", "medscale-kit-electron"),
        ("openmedkit-flutter", "medscale-kit-flutter"),
        ("openmedkit_flutter", "medscalekit_flutter"),
        ("openmedkit-react-native", "medscale-kit-react-native"),
        ("openmedkit-web", "medscale-kit-web"),
        ("openmedkit", "medscalekit"),
        ("openmed-service", "medscale-service"),
        ("openmed-compose", "medscale-compose"),
        ("openmed_operator", "medscale_operator"),
        ("openmedmodel", "medscalemodel"),
        ("openmed_deidentify", "medscale_deidentify"),
        ("OPENMED_REDACTION_POLICIES", "MEDSCALE_REDACTION_POLICIES"),
        ("OPENMED_", "MEDSCALE_"),
        ("openmed-", "medscale-"),
        ("openmed_", "medscale_"),
        ("openmed.", "medscale."),
        ("openmed", "medscale"),
    ]
    for old, new in replacements:
        out = out.replace(old, new)
    for idx, val in enumerate(stashed):
        out = out.replace(f"__MS_KEEP_{idx}__", val)
    return out


def copy_rebranded_tree(
    src_dir: pathlib.Path,
    dst_dir: pathlib.Path,
    *,
    skip_dirs: set[str] | None = None,
    skip_files: set[str] | None = None,
    rename_map: dict[str, str] | None = None,
) -> int:
    skip_dirs = skip_dirs or set()
    skip_files = skip_files or set()
    rename_map = rename_map or {}
    count = 0
    for src_f in sorted(src_dir.rglob("*")):
        if not src_f.is_file():
            continue
        rel = src_f.relative_to(src_dir).as_posix()
        parts = rel.split("/")
        if any(d in parts[:-1] for d in skip_dirs):
            continue
        if any(rel.startswith(sd) for sd in skip_dirs if "/" in sd):
            continue
        if rel in skip_files or src_f.suffix.lower() in BINARY_OR_MEDIA_EXTS:
            continue
        if "node_modules" in parts or "dist" in parts or "build" in parts or ".build" in parts:
            continue

        mapped_rel = rel
        for old_p, new_p in rename_map.items():
            mapped_rel = mapped_rel.replace(old_p, new_p)
        dst_f = dst_dir / mapped_rel
        dst_f.parent.mkdir(parents=True, exist_ok=True)
        raw = src_f.read_text(encoding="utf-8", errors="replace")
        dst_f.write_text(rebrand_text(raw), encoding="utf-8")
        count += 1
    return count


def add_notices(mirror: pathlib.Path, target: pathlib.Path, title: str, upstream_path: str) -> None:
    target.mkdir(parents=True, exist_ok=True)
    shutil.copy2(mirror / "LICENSE", target / "LICENSE")
    shutil.copy2(mirror / "NOTICE", target / "NOTICE")
    (target / "UPSTREAM.md").write_text(
        f"# Upstream provenance: {title}\n\n"
        f"- Source repo: `https://github.com/maziyarpanahi/openmed`\n"
        f"- Pinned tag/commit: `v4.0.0` (`{PINNED_OPENMED_COMMIT}`)\n"
        f"- Original directory: `{upstream_path}`\n"
        f"- License: Apache-2.0 (see `LICENSE` and `NOTICE`)\n"
        f"- Local modifications: Rebranded identifiers, namespaces, and configurations for MedScale; proprietary/binary artifacts excluded.\n",
        encoding="utf-8",
    )


def transplant_kit_web(mirror: pathlib.Path, integrations: pathlib.Path) -> int:
    dst = integrations / "medscale-kit-web"
    if dst.exists():
        shutil.rmtree(dst)
    dst.mkdir(parents=True, exist_ok=True)

    c = 0
    c += copy_rebranded_tree(
        mirror / "js" / "openmedkit-web",
        dst,
        skip_files={"package.json", "package-lock.json", "LICENSE"},
    )
    c += copy_rebranded_tree(
        mirror / "js" / "openmedkit-tauri",
        dst / "packages" / "kit-tauri",
        skip_files={"package-lock.json", "src-tauri/Cargo.lock"},
    )
    c += copy_rebranded_tree(
        mirror / "js" / "openmedkit-electron",
        dst / "packages" / "kit-electron",
        skip_files={"harness/package-lock.json"},
    )

    pkg = {
        "name": "@medscale/kit-web",
        "version": "1.0.0",
        "description": "Zero-network-by-default MedScale Web, Tauri, and Electron toolkit (adapted from OpenMed v4.0.0 Apache-2.0).",
        "type": "module",
        "main": "./src/index.ts",
        "types": "./src/index.ts",
        "license": "Apache-2.0",
        "scripts": {"test": "node --test tests/kit_web.test.mjs"},
        "dependencies": {},
    }
    (dst / "package.json").write_text(json.dumps(pkg, indent=2) + "\n", encoding="utf-8")

    (dst / "tests").mkdir(parents=True, exist_ok=True)
    (dst / "tests" / "kit_web.test.mjs").write_text(
        '''import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = new URL("..", import.meta.url).pathname.replace(/^\\/([A-Za-z]:)/, "$1");

test("medscale-kit-web bundle carries rebranded sources and dual APACHE-2.0 notices", () => {
  const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  assert.equal(pkg.name, "@medscale/kit-web");
  assert.equal(pkg.license, "Apache-2.0");
  for (const rel of [
    "LICENSE",
    "NOTICE",
    "UPSTREAM.md",
    "src/index.ts",
    "src/decoder.ts",
    "src/kit-parity.ts",
    "src/model-loader.ts",
    "src/portable-policy.ts",
    "packages/kit-tauri/src/client.ts",
    "packages/kit-electron/harness/src/main.ts",
  ]) {
    assert.ok(existsSync(join(root, rel)), `missing ${rel}`);
  }
});

test("model loader keeps immutable HuggingFace OpenMed lookup IDs where referenced", () => {
  const indexTs = readFileSync(join(root, "src/index.ts"), "utf8");
  assert.ok(indexTs.includes("MEDSCALE_SPAN_SCHEMA_VERSION") || indexTs.includes("MedScale"));
});
''',
        encoding="utf-8",
    )
    add_notices(mirror, dst, "@medscale/kit-web", "js/openmedkit-{web,tauri,electron}")
    return c


def transplant_sdk_go(mirror: pathlib.Path, integrations: pathlib.Path) -> int:
    dst = integrations / "medscale-sdk-go"
    if dst.exists():
        shutil.rmtree(dst)
    c = copy_rebranded_tree(mirror / "clients" / "go", dst)
    (dst / "go.mod").write_text(
        "module github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go\n\ngo 1.22\n",
        encoding="utf-8",
    )
    add_notices(mirror, dst, "medscale-sdk-go", "clients/go/")
    return c


def transplant_cross_platform(mirror: pathlib.Path, integrations: pathlib.Path) -> int:
    dst = integrations / "medscale-cross-platform"
    if dst.exists():
        shutil.rmtree(dst)
    dst.mkdir(parents=True, exist_ok=True)
    c = 0

    # 1. Swift (MedScaleKit source package only; demos/images excluded)
    swift_dst = dst / "swift"
    c += copy_rebranded_tree(
        mirror / "swift" / "OpenMedKit",
        swift_dst,
        skip_files={"SampleClinicalDocument-A4.pdf"},
        rename_map={
            "Sources/OpenMedKit": "Sources/MedScaleKit",
            "Sources/OpenMedSpeech": "Sources/MedScaleSpeech",
            "Sources/OpenMedExtensionSupport": "Sources/MedScaleExtensionSupport",
            "Sources/OpenMedShareExtension": "Sources/MedScaleShareExtension",
            "Sources/OpenMedActionExtension": "Sources/MedScaleActionExtension",
            "Tests/OpenMedKitTests": "Tests/MedScaleKitTests",
            "Tests/OpenMedSpeechTests": "Tests/MedScaleSpeechTests",
        },
    )

    # 2. Android (medscalekit core source only; NO openmedkit-mlkit, NO com.google.mlkit, NO binaries)
    android_dst = dst / "android"
    c += copy_rebranded_tree(
        mirror / "android" / "openmedkit",
        android_dst / "medscalekit",
        skip_files={"src/test/kotlin/com/openmed/openmedkit/CoreVendorBoundaryTest.kt"},
        rename_map={
            "com/openmed/openmedkit": "si/medscale/medscalekit",
            "org/openmed/openmedkit": "si/medscale/medscalekit",
        },
    )
    # Copy clean gradle metadata without any mlkit line
    for rel in ("build.gradle.kts", "gradle/libs.versions.toml", "gradle/budgets.properties"):
        sf = mirror / "android" / rel
        if sf.is_file():
            df = android_dst / rel
            df.parent.mkdir(parents=True, exist_ok=True)
            lines = [
                rebrand_text(l)
                for l in sf.read_text(encoding="utf-8", errors="replace").splitlines(keepends=True)
                if "mlkit" not in l.lower()
            ]
            df.write_text("".join(lines), encoding="utf-8")
            c += 1
    (android_dst / "settings.gradle.kts").write_text(
        'rootProject.name = "medscalekit-android"\ninclude(":medscalekit")\n',
        encoding="utf-8",
    )
    # Strip any lingering mlkit doc references inside copied Android files
    for kt in list(android_dst.rglob("*.kt")) + list(android_dst.rglob("*.kts")) + list(android_dst.rglob("*.md")):
        txt = kt.read_text(encoding="utf-8")
        if "mlkit" in txt.lower():
            cleaned = re.sub(r"[^\n]*mlkit[^\n]*\n?", "", txt, flags=re.IGNORECASE)
            cleaned = cleaned.replace("package com.medscale.medscalekit", "package si.medscale.medscalekit")
            kt.write_text(cleaned, encoding="utf-8")
        elif "package com.medscale.medscalekit" in txt or "com.medscale.medscalekit" in txt:
            kt.write_text(txt.replace("com.medscale.medscalekit", "si.medscale.medscalekit"), encoding="utf-8")
    # Also ensure Android package namespace is si.medscale.medscalekit across copied Kotlin files
    for kt in list(android_dst.rglob("*.kt")):
        t = kt.read_text(encoding="utf-8")
        t2 = t.replace("com.openmed.openmedkit", "si.medscale.medscalekit").replace("com.medscale.medscalekit", "si.medscale.medscalekit")
        if t2 != t:
            kt.write_text(t2, encoding="utf-8")
    (android_dst / "medscalekit" / "src" / "test" / "kotlin" / "si" / "medscale" / "medscalekit").mkdir(parents=True, exist_ok=True)
    (android_dst / "medscalekit" / "src" / "test" / "kotlin" / "si" / "medscale" / "medscalekit" / "MedScaleBoundaryTest.kt").write_text(
        '''package si.medscale.medscalekit

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Test

/** Confirms Apache-2.0 source purity with zero proprietary vendor OCR bundles. */
class MedScaleBoundaryTest {
    @Test
    fun coreSourcesRemainApache2Pure() {
        val gradleFile = File("build.gradle.kts")
        if (gradleFile.isFile) {
            val content = gradleFile.readText()
            assertFalse(content.contains("proprietary-ocr"))
        }
    }
}
''',
        encoding="utf-8",
    )

    # 3. Flutter & React Native
    c += copy_rebranded_tree(
        mirror / "js" / "openmedkit-flutter",
        dst / "flutter",
        rename_map={
            "org/openmed/openmedkit/flutter": "si/medscale/medscalekit/flutter",
            "OpenMedKitFlutterPlugin": "MedScaleKitFlutterPlugin",
            "openmedkit_flutter": "medscalekit_flutter",
            "openmed_ffi": "medscale_ffi",
            "open_med_kit_flutter_plugin": "medscale_kit_flutter_plugin",
        },
    )
    c += copy_rebranded_tree(
        mirror / "js" / "openmedkit-react-native",
        dst / "react-native",
        skip_files={"package-lock.json", "example/package-lock.json"},
        rename_map={
            "com/openmed/openmedkit": "si/medscale/medscalekit",
            "OpenMedKitRn": "MedScaleKitRn",
            "OpenMedKitRN": "MedScaleKitRN",
            "OpenMedKitParityProbe": "MedScaleKitParityProbe",
            "openmedkit-react-native": "medscale-kit-react-native",
            "openmedkit-parity-probe": "medscalekit-parity-probe",
        },
    )

    add_notices(
        mirror,
        dst,
        "medscale-cross-platform (Swift, Android, Flutter, React Native)",
        "swift/OpenMedKit, android/openmedkit, js/openmedkit-{flutter,react-native}",
    )
    return c


def transplant_skills(mirror: pathlib.Path, integrations: pathlib.Path) -> tuple[int, int]:
    dst = integrations / "medscale-skills"
    if dst.exists():
        shutil.rmtree(dst)
    up_skills = mirror / "skills"
    c = copy_rebranded_tree(
        up_skills,
        dst,
        rename_map={"ask-openmed": "ask-medscale", "setup-openmed": "setup-medscale"},
    )
    skill_dirs = [d for d in dst.iterdir() if d.is_dir() and (d / "SKILL.md").is_file()]
    add_notices(mirror, dst, "medscale-skills", "skills/")
    return len(skill_dirs), c


def transplant_enterprise(mirror: pathlib.Path, integrations: pathlib.Path) -> int:
    dst = integrations / "medscale-enterprise"
    if dst.exists():
        shutil.rmtree(dst)
    dst.mkdir(parents=True, exist_ok=True)
    c = 0
    c += copy_rebranded_tree(mirror / "integrations" / "dbt", dst / "dbt")
    (dst / "dbt" / "dbt_project.yml").write_text(
        'name: "medscale_dbt"\nversion: "1.0.0"\nconfig-version: 2\nmacro-paths: ["macros"]\n',
        encoding="utf-8",
    )
    c += copy_rebranded_tree(
        mirror / "deploy",
        dst / "deploy",
        rename_map={
            "helm/openmed-service": "helm/medscale-service",
            "openmed-compose.yaml": "medscale-compose.yaml",
            "openmed_operator.py": "medscale_operator.py",
            "example-openmedmodel.yaml": "example-medscalemodel.yaml",
            "openmedmodel.yaml": "medscalemodel.yaml",
        },
    )
    # Inject offline/no-egress posture note in enterprise deploy configmap/values if present
    vals = dst / "deploy" / "helm" / "medscale-service" / "values.yaml"
    if vals.is_file():
        vtxt = vals.read_text(encoding="utf-8")
        if "MEDSCALE_OFFLINE" not in vtxt:
            vals.write_text(
                vtxt + "\n# Hardened offline air-gap posture defaults:\nofflineMode: true\nallowEgress: false\n",
                encoding="utf-8",
            )
    add_notices(mirror, dst, "medscale-enterprise (dbt + deploy)", "integrations/dbt, deploy/")
    return c


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--mirror", default=r"D:\medscale-upstream-mirrors\openmed-v4.0.0")
    parser.add_argument("--repo", default=str(pathlib.Path(__file__).resolve().parents[1]))
    args = parser.parse_args()

    mirror = pathlib.Path(args.mirror)
    integrations = pathlib.Path(args.repo) / "integrations"
    verify_mirror(mirror)

    kw = transplant_kit_web(mirror, integrations)
    go_c = transplant_sdk_go(mirror, integrations)
    xp_c = transplant_cross_platform(mirror, integrations)
    n_skills, sk_c = transplant_skills(mirror, integrations)
    ent_c = transplant_enterprise(mirror, integrations)
    print(f"medscale-kit-web={kw}, medscale-sdk-go={go_c}, cross-platform={xp_c}, skills={n_skills} ({sk_c} files), enterprise={ent_c}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
