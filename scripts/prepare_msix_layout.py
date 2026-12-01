#!/usr/bin/env python3
"""Prepare a non-publishing Windows MSIX layout from built MedScale Desktop artifacts.

This script stages an offline MSIX layout directory with rendered AppxManifest.xml
and PNG assets, validates XML and manifest invariants before writing outputs, and
records a non-publishing receipt. It never signs binaries, contacts Microsoft Partner
Center, or publishes packages.
"""
from __future__ import annotations

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import xml.etree.ElementTree as ET

APPX_NS = "http://schemas.microsoft.com/appx/manifest/foundation/windows10"
UAP_NS = "http://schemas.microsoft.com/appx/manifest/uap/windows10"
RESCAP_NS = "http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
SEMVER_RE = re.compile(
    r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$"
)
QUAD_VERSION_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$")
IDENTITY_NAME_RE = re.compile(r"^(?!.*\.\.)[A-Za-z0-9.-]{3,50}$")
PUBLISHER_RE = re.compile(r"^[A-Za-z][A-Za-z0-9]*=.+")
DEFAULT_TEMPLATE = Path(__file__).resolve().parents[1] / "packaging" / "windows-msix" / "AppxManifest.template.xml"
DEFAULT_ICONS_DIR = Path(__file__).resolve().parents[1] / "packaging" / "windows-msix" / "assets"
REQUIRED_PLACEHOLDERS = (
    "__MSIX_IDENTITY_NAME__",
    "__MSIX_PUBLISHER__",
    "__MSIX_VERSION__",
    "__MSIX_ARCH__",
    "__MSIX_PUBLISHER_DISPLAY__",
)
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"

ICON_ASSET_MAP = {
    "StoreLogo.png": ("StoreLogo.png", "50x50.png", "128x128.png", "icon.png"),
    "Square44x44Logo.png": ("Square44x44Logo.png", "44x44.png", "32x32.png", "128x128.png", "icon.png"),
    "Square150x150Logo.png": ("Square150x150Logo.png", "150x150.png", "128x128@2x.png", "128x128.png", "icon.png"),
    "Wide310x150Logo.png": ("Wide310x150Logo.png", "310x150.png", "128x128@2x.png", "128x128.png", "icon.png"),
}


def semver_to_msix_version(version: str) -> str:
    """Convert a MedScale semver string into a 4-part Windows MSIX version."""
    if "\r" in version or "\n" in version or "\x00" in version:
        raise ValueError("version must not contain control characters or NUL bytes")
    clean = version.strip(" ")
    if not clean:
        raise ValueError("version must not be empty")
    quad = QUAD_VERSION_RE.fullmatch(clean)
    if quad:
        parts = [int(quad.group(i)) for i in range(1, 5)]
    else:
        match = SEMVER_RE.fullmatch(clean)
        if not match:
            raise ValueError(f"unsupported semver format: {version!r}")
        parts = [int(match.group(1)), int(match.group(2)), int(match.group(3)), 0]
    if any(p > 65535 for p in parts):
        raise ValueError(f"MSIX version component exceeds 65535: {parts}")
    return ".".join(str(p) for p in parts)


def _validate_manifest_field(value: str, *, label: str) -> str:
    """Validate and normalize a manifest metadata attribute against control chars and emptiness."""
    if any(ord(ch) < 32 or ch == "\x7f" for ch in value):
        raise ValueError(f"{label} must not contain control characters")
    clean = value.strip()
    if not clean:
        raise ValueError(f"{label} must not be empty")
    return clean


def _validate_identity_and_publisher(
    identity_name: str, publisher: str, publisher_display: str
) -> tuple[str, str, str]:
    """Validate MSIX Identity/@Name, Identity/@Publisher, and PublisherDisplayName."""
    clean_name = _validate_manifest_field(identity_name, label="identity_name")
    if not IDENTITY_NAME_RE.fullmatch(clean_name):
        raise ValueError(
            f"identity_name {clean_name!r} must match Windows Package Name rules ([A-Za-z0-9.-]{{3,50}})"
        )
    clean_pub = _validate_manifest_field(publisher, label="publisher")
    if not PUBLISHER_RE.fullmatch(clean_pub):
        raise ValueError(f"publisher {clean_pub!r} must be an X.500 subject (e.g. 'CN=...')")
    clean_display = _validate_manifest_field(publisher_display, label="publisher_display")
    if len(clean_display) > 256:
        raise ValueError("publisher_display must be at most 256 characters")
    return clean_name, clean_pub, clean_display


def _xml_escape(value: str) -> str:
    """Escape XML special characters in an already control-char-validated string."""
    return (
        value.replace("&", "&amp;")
        .replace('"', "&quot;")
        .replace("'", "&apos;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
    )


def _sha256_file(path: Path) -> str:
    """Return lowercase hexadecimal SHA-256 digest of a file."""
    h = sha256()
    with path.open("rb") as fh:
        while chunk := fh.read(65536):
            h.update(chunk)
    return h.hexdigest()


def _read_png_dimensions(path: Path) -> tuple[int, int]:
    """Read PNG width and height from the IHDR header and verify PNG signature."""
    header = path.read_bytes()[:24]
    if len(header) < 24 or header[:8] != PNG_SIGNATURE or header[12:16] != b"IHDR":
        raise ValueError(f"asset is not a valid PNG file: {path}")
    width, height = struct.unpack(">II", header[16:24])
    if width <= 0 or height <= 0:
        raise ValueError(f"invalid PNG dimensions ({width}x{height}) in {path}")
    return width, height


def _resolve_icon_source(
    icons_dir: Path, resolved_icons_dir: Path, candidates: tuple[str, ...], *, target_name: str, require_wide: bool
) -> Path:
    """Resolve a non-symlink icon file inside icons_dir matching PNG requirements."""
    for name in candidates:
        candidate = icons_dir / name
        if candidate.is_symlink():
            raise ValueError(f"icon asset must not be a symlink: {candidate}")
        if candidate.is_file():
            resolved = candidate.resolve()
            if not resolved.is_relative_to(resolved_icons_dir):
                raise ValueError(f"icon asset escapes icons_dir: {candidate}")
            width, height = _read_png_dimensions(resolved)
            if require_wide and target_name == "Wide310x150Logo.png" and width <= height:
                raise ValueError(
                    f"--pack requires wide rectangular Wide310x150Logo artwork (got {width}x{height} from {candidate.name})"
                )
            return resolved
    raise FileNotFoundError(f"none of {candidates} found in {icons_dir}")


def _validate_paths(
    *, exe_path: Path, icons_dir: Path, out_dir: Path, template_path: Path
) -> tuple[Path, Path, Path, Path]:
    """Validate input and output paths against symlinks, root targets, overlap, and stale files."""
    for p, label in (
        (exe_path, "exe_path"),
        (icons_dir, "icons_dir"),
        (out_dir, "out_dir"),
        (template_path, "template_path"),
    ):
        if "\x00" in str(p):
            raise ValueError(f"{label} must not contain NUL bytes")
        if p.is_symlink():
            raise ValueError(f"{label} must not be a symlink: {p}")

    resolved_exe = exe_path.resolve()
    resolved_icons = icons_dir.resolve()
    resolved_out = out_dir.resolve()
    resolved_template = template_path.resolve()

    if not resolved_exe.is_file():
        raise FileNotFoundError(f"executable not found: {exe_path}")
    if not resolved_icons.is_dir():
        raise FileNotFoundError(f"icons directory not found: {icons_dir}")
    if not resolved_template.is_file():
        raise FileNotFoundError(f"manifest template not found: {template_path}")
    if resolved_out == resolved_out.parent:
        raise ValueError(f"out_dir must not be a filesystem root: {resolved_out}")
    for inp, label in (
        (resolved_exe, "exe_path"),
        (resolved_icons, "icons_dir"),
        (resolved_template, "template_path"),
    ):
        if inp == resolved_out or resolved_out.is_relative_to(inp) or inp.is_relative_to(resolved_out):
            raise ValueError(f"out_dir ({resolved_out}) must not overlap {label} ({inp})")

    if resolved_out.exists():
        if not resolved_out.is_dir():
            raise ValueError(f"out_dir exists and is not a directory: {resolved_out}")
        if any(resolved_out.iterdir()):
            raise ValueError(f"out_dir must be a fresh or empty directory: {resolved_out}")

    return resolved_exe, resolved_icons, resolved_out, resolved_template


def _render_and_validate_manifest(
    *,
    template_text: str,
    identity_name: str,
    publisher: str,
    publisher_display: str,
    msix_version: str,
    arch: str,
    staged_asset_rels: set[str],
) -> str:
    """Substitute placeholders in AppxManifest.template.xml and validate the resulting XML tree."""
    for token in REQUIRED_PLACEHOLDERS:
        if token not in template_text:
            raise ValueError(f"template is missing required placeholder {token}")

    rendered = (
        template_text.replace("__MSIX_IDENTITY_NAME__", _xml_escape(identity_name))
        .replace("__MSIX_PUBLISHER__", _xml_escape(publisher))
        .replace("__MSIX_VERSION__", msix_version)
        .replace("__MSIX_ARCH__", arch)
        .replace("__MSIX_PUBLISHER_DISPLAY__", _xml_escape(publisher_display))
    )
    if "__MSIX_" in rendered:
        raise ValueError("unresolved MSIX template placeholder remains")

    root = ET.fromstring(rendered)
    if root.tag != f"{{{APPX_NS}}}Package":
        raise ValueError(f"unexpected AppxManifest root tag: {root.tag}")

    ident = root.find(f"{{{APPX_NS}}}Identity")
    if ident is None:
        raise ValueError("AppxManifest.xml missing <Identity>")
    if (
        ident.attrib.get("Name") != identity_name
        or ident.attrib.get("Publisher") != publisher
        or ident.attrib.get("Version") != msix_version
        or ident.attrib.get("ProcessorArchitecture") != arch
    ):
        raise ValueError("AppxManifest.xml <Identity> attributes do not match requested values")

    props = root.find(f"{{{APPX_NS}}}Properties")
    if props is None:
        raise ValueError("AppxManifest.xml missing <Properties>")
    for tag in ("DisplayName", "PublisherDisplayName", "Logo"):
        el = props.find(f"{{{APPX_NS}}}{tag}")
        if el is None or not (el.text or "").strip():
            raise ValueError(f"AppxManifest.xml missing non-empty <Properties>/<{tag}>")

    tdf = root.find(f"{{{APPX_NS}}}Dependencies/{{{APPX_NS}}}TargetDeviceFamily")
    if tdf is None or tdf.attrib.get("Name") != "Windows.Desktop":
        raise ValueError("AppxManifest.xml must declare <TargetDeviceFamily Name='Windows.Desktop'>")

    app = root.find(f"{{{APPX_NS}}}Applications/{{{APPX_NS}}}Application")
    if (
        app is None
        or app.attrib.get("Executable") != "MedScale.exe"
        or app.attrib.get("EntryPoint") != "Windows.FullTrustApplication"
    ):
        raise ValueError("AppxManifest.xml must declare MedScale.exe Windows.FullTrustApplication entry point")

    ve = app.find(f"{{{UAP_NS}}}VisualElements")
    if ve is None:
        raise ValueError("AppxManifest.xml missing <uap:VisualElements>")
    for attr in ("Square150x150Logo", "Square44x44Logo"):
        ref = ve.attrib.get(attr, "").replace("\\", "/")
        if ref not in staged_asset_rels:
            raise ValueError(f"VisualElements {attr}={ref!r} does not resolve to staged Assets")

    logo_ref = (props.findtext(f"{{{APPX_NS}}}Logo") or "").strip().replace("\\", "/")
    if logo_ref not in staged_asset_rels:
        raise ValueError(f"Properties Logo={logo_ref!r} does not resolve to staged Assets")

    cap = root.find(f".//{{{RESCAP_NS}}}Capability[@Name='runFullTrust']")
    if cap is None:
        raise ValueError("AppxManifest.xml must declare rescap:runFullTrust")

    return rendered


def find_makeappx(arch: str = "x64") -> str | None:
    """Locate MakeAppx.exe on PATH or in installed Windows 10/11 SDK directories."""
    on_path = shutil.which("makeappx") or shutil.which("MakeAppx.exe")
    if on_path:
        return on_path
    if os.name != "nt":
        return None
    prog_x86 = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"))
    sdk_bin = prog_x86 / "Windows Kits" / "10" / "bin"
    if not sdk_bin.is_dir():
        return None
    ver_dirs: list[tuple[tuple[int, ...], Path]] = []
    for entry in sdk_bin.iterdir():
        if not entry.is_dir():
            continue
        parts = entry.name.split(".")
        if parts and all(p.isdigit() for p in parts):
            ver_dirs.append((tuple(int(p) for p in parts), entry))
    for _, ver_dir in sorted(ver_dirs, reverse=True):
        for candidate_arch in (arch, "x64", "arm64"):
            candidate = ver_dir / candidate_arch / "makeappx.exe"
            if candidate.is_file():
                return str(candidate)
    return None


def prepare_msix_layout(
    *,
    exe_path: Path,
    icons_dir: Path | None = None,
    out_dir: Path,
    version: str,
    arch: str = "x64",
    identity_name: str = "MedScale.Desktop.Preview",
    publisher: str = "CN=PENDING_MICROSOFT_PARTNER_CENTER_SUBJECT",
    publisher_display: str = "MedScale",
    template_path: Path = DEFAULT_TEMPLATE,
    pack: bool = False,
) -> dict[str, object]:
    """Validate inputs, stage an unsigned offline MSIX layout directory, and write a receipt."""
    if arch not in {"x64", "arm64"}:
        raise ValueError(f"unsupported MSIX architecture {arch!r}; expected 'x64' or 'arm64'")

    resolved_arg_icons = icons_dir if icons_dir is not None else DEFAULT_ICONS_DIR
    msix_version = semver_to_msix_version(version)
    clean_name, clean_pub, clean_display = _validate_identity_and_publisher(
        identity_name, publisher, publisher_display
    )
    resolved_exe, resolved_icons, resolved_out, resolved_template = _validate_paths(
        exe_path=exe_path, icons_dir=resolved_arg_icons, out_dir=out_dir, template_path=template_path
    )

    icon_sources: dict[str, Path] = {}
    for target_name, candidates in ICON_ASSET_MAP.items():
        icon_sources[target_name] = _resolve_icon_source(
            resolved_arg_icons, resolved_icons, candidates, target_name=target_name, require_wide=pack
        )

    template_text = resolved_template.read_text(encoding="utf-8")
    staged_asset_rels = {f"Assets/{name}" for name in ICON_ASSET_MAP}
    rendered_manifest = _render_and_validate_manifest(
        template_text=template_text,
        identity_name=clean_name,
        publisher=clean_pub,
        publisher_display=clean_display,
        msix_version=msix_version,
        arch=arch,
        staged_asset_rels=staged_asset_rels,
    )

    # Only create files on disk after every input, PNG, and XML validation passes.
    assets_dir = resolved_out / "Assets"
    assets_dir.mkdir(parents=True, exist_ok=True)

    staged_exe = resolved_out / "MedScale.exe"
    shutil.copy2(resolved_exe, staged_exe)

    staged_assets: dict[str, str] = {}
    for target_name, src in icon_sources.items():
        dst = assets_dir / target_name
        shutil.copy2(src, dst)
        staged_assets[f"Assets/{target_name}"] = _sha256_file(dst)

    manifest_path = resolved_out / "AppxManifest.xml"
    manifest_path.write_text(rendered_manifest, encoding="utf-8", newline="\n")

    msix_package: Path | None = None
    if pack:
        makeappx = find_makeappx(arch)
        if not makeappx:
            raise RuntimeError("MakeAppx.exe was not found on PATH or in Windows Kits 10 SDK for --pack")
        msix_package = resolved_out.parent / f"MedScale_{msix_version}_{arch}.msix"
        subprocess.run(
            [makeappx, "pack", "/o", "/d", str(resolved_out), "/p", str(msix_package)],
            check=True,
        )

    receipt: dict[str, object] = {
        "schema": "medscale.msix-layout-receipt.v1",
        "status": "PREPARED_LAYOUT_ONLY",
        "signed": False,
        "store_published": False,
        "identity_name": clean_name,
        "publisher": clean_pub,
        "publisher_display": clean_display,
        "version": msix_version,
        "arch": arch,
        "executable": "MedScale.exe",
        "executable_sha256": _sha256_file(staged_exe),
        "manifest_sha256": _sha256_file(manifest_path),
        "assets_sha256": staged_assets,
        "msix_package": str(msix_package) if msix_package else None,
    }
    (resolved_out / "msix-layout-receipt.json").write_text(
        json.dumps(receipt, indent=2) + "\n", encoding="utf-8", newline="\n"
    )
    return receipt


def main(argv: list[str] | None = None) -> int:
    """CLI entrypoint for staging a non-publishing MedScale MSIX layout."""
    parser = argparse.ArgumentParser(description="Stage a non-publishing MedScale Windows MSIX layout.")
    parser.add_argument("--exe", type=Path, required=True, help="Path to built MedScale Desktop executable.")
    parser.add_argument(
        "--icons-dir",
        type=Path,
        default=DEFAULT_ICONS_DIR,
        help=f"Directory containing PNG icon assets (default: {DEFAULT_ICONS_DIR}).",
    )
    parser.add_argument("--out-dir", type=Path, required=True, help="Target layout staging directory.")
    parser.add_argument("--version", required=True, help="Release version (semver or 4-part Windows version).")
    parser.add_argument("--arch", default="x64", choices=("x64", "arm64"))
    parser.add_argument("--identity-name", default="MedScale.Desktop.Preview")
    parser.add_argument("--publisher", default="CN=PENDING_MICROSOFT_PARTNER_CENTER_SUBJECT")
    parser.add_argument("--publisher-display", default="MedScale")
    parser.add_argument("--template", type=Path, default=DEFAULT_TEMPLATE)
    parser.add_argument("--pack", action="store_true", help="Run MakeAppx.exe pack if installed (still unsigned).")
    args = parser.parse_args(argv)

    receipt = prepare_msix_layout(
        exe_path=args.exe,
        icons_dir=args.icons_dir,
        out_dir=args.out_dir,
        version=args.version,
        arch=args.arch,
        identity_name=args.identity_name,
        publisher=args.publisher,
        publisher_display=args.publisher_display,
        template_path=args.template,
        pack=args.pack,
    )
    print(json.dumps(receipt, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
