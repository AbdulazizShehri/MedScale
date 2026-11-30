# MedScale 0.1.0-beta.1 release candidate

**Status: candidate, not published.** Built from commit `3d120c0100d0c8ffc74c3bd681d6a00a8937f75a` in [this run](https://github.com/AbdulazizShehri/MedScale/actions/runs/46340120610).
Every file below passed its installation test in that run, a ClamAV scan with fresh signatures and a checksum re-verification, and has a GitHub build-provenance attestation
(`gh attestation verify <file> --repo AbdulazizShehri/MedScale`).

`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`. Synthetic workspaces and licensed non-patient audio only. Not for clinical use.
No file is code-signed by a trusted publisher. See [ZERO_COST_DISTRIBUTION.md](ZERO_COST_DISTRIBUTION.md).

## Files

| File | Platform | Arch | Kind | Bytes | SHA-256 | Tested |
|---|---|---|---|---|---|---|
| `MedScale_0.1.0-beta.1_SBOM.cdx.json` | all | all | sbom | 328,867 | `849522a8895088cccfee7f2cc0b19cd1072e06ebe662a4be29645662ea17024f` | n/a (CycloneDX SBOM) |
| `MedScale_0.1.0-beta.1_linux-arm64-NOTICE.md` | linux | arm64 | platform-notice | 2,539 | `ee8e6987f0ea2d814f5709fd9b20a260512f8c962109066e5622e1f9828ad6cd` | n/a (per-platform third-party notices) |
| `MedScale_0.1.0-beta.1_linux-arm64-SBOM.cdx.json` | linux | arm64 | platform-sbom | 328,868 | `334f9c6f1dbcf67031533f1106c0eee18517e68b0b7b7a42583cdf858b676c1f` | n/a (per-platform CycloneDX SBOM) |
| `MedScale_0.1.0-beta.1_linux-arm64-notices.zip` | linux | arm64 | notices | 3,539,636 | `d78c583b05effb366edbee071b90e27cb06c7cc2d3f3e8a32b0950d941d726a7` | n/a (licenses, notices and MPL sources) |
| `MedScale_0.1.0-beta.1_linux-arm64-package-manifest.json` | linux | arm64 | package-manifest | 296,942 | `e7ec2096fe7350edd7ea5917542d70f90c836c50a1cdcc748c74d8bf40941810` | n/a (signed/pinned per-installer JSON manifest) |
| `MedScale_0.1.0-beta.1_linux-x64-NOTICE.md` | linux | x64 | platform-notice | 2,539 | `ee8e6987f0ea2d814f5709fd9b20a260512f8c962109066e5622e1f9828ad6cd` | n/a (per-platform third-party notices) |
| `MedScale_0.1.0-beta.1_linux-x64-SBOM.cdx.json` | linux | x64 | platform-sbom | 328,867 | `849522a8895088cccfee7f2cc0b19cd1072e06ebe662a4be29645662ea17024f` | n/a (per-platform CycloneDX SBOM) |
| `MedScale_0.1.0-beta.1_linux-x64-notices.zip` | linux | x64 | notices | 3,539,643 | `57d22244ca2db0f3a9d72fa320e8c16399877ff490fbfb14a2e3fbba4b3a55b0` | n/a (licenses, notices and MPL sources) |
| `MedScale_0.1.0-beta.1_linux-x64-package-manifest.json` | linux | x64 | package-manifest | 296,940 | `79b3f24eff0a12c86b864142d4296766d1c67454d283d828f626fdcb19792349` | n/a (signed/pinned per-installer JSON manifest) |
| `MedScale_0.1.0-beta.1_macos-arm64-NOTICE.md` | macos | arm64 | platform-notice | 2,539 | `ee8e6987f0ea2d814f5709fd9b20a260512f8c962109066e5622e1f9828ad6cd` | n/a (per-platform third-party notices) |
| `MedScale_0.1.0-beta.1_macos-arm64-SBOM.cdx.json` | macos | arm64 | platform-sbom | 328,859 | `ccf31023b0bbfc25a330431a58ce7eb4e46dd0699df5501ded45bf6b02b2e31d` | n/a (per-platform CycloneDX SBOM) |
| `MedScale_0.1.0-beta.1_macos-arm64-notices.zip` | macos | arm64 | notices | 3,539,903 | `d49ec49ae9644ebd607a372cd0404a14d4a82d87152bb5ae00ef0a49d9ae7b1a` | n/a (licenses, notices and MPL sources) |
| `MedScale_0.1.0-beta.1_macos-arm64-package-manifest.json` | macos | arm64 | package-manifest | 297,614 | `edae3c9d1dc12ef0951000fb723438432e57f98d151ae385761a7fd438da4adf` | n/a (signed/pinned per-installer JSON manifest) |
| `MedScale_0.1.0-beta.1_macos-x64-NOTICE.md` | macos | x64 | platform-notice | 2,539 | `ee8e6987f0ea2d814f5709fd9b20a260512f8c962109066e5622e1f9828ad6cd` | n/a (per-platform third-party notices) |
| `MedScale_0.1.0-beta.1_macos-x64-SBOM.cdx.json` | macos | x64 | platform-sbom | 328,858 | `8ae46cd6eac50eb81e2cc0a2cdae1a4cd4039a99d410a19616ae1bc81e2d831e` | n/a (per-platform CycloneDX SBOM) |
| `MedScale_0.1.0-beta.1_macos-x64-notices.zip` | macos | x64 | notices | 3,539,899 | `31bab20b5d8fbd34a06be4666f7b51cd6efd325f31494ad0cc4b9d4f4bb711e5` | n/a (licenses, notices and MPL sources) |
| `MedScale_0.1.0-beta.1_macos-x64-package-manifest.json` | macos | x64 | package-manifest | 297,604 | `ae6f7095f5e6d769e95d24d6f63bc1ed069311b5006d9aee3526fc0a2824f25d` | n/a (signed/pinned per-installer JSON manifest) |
| `MedScale_0.1.0-beta.1_windows-x64-NOTICE.md` | windows | x64 | platform-notice | 2,555 | `a46f98e4755339cd57e459a7760b4030da2d271c01c09e8dc58a23cb3def0fa5` | n/a (per-platform third-party notices) |
| `MedScale_0.1.0-beta.1_windows-x64-SBOM.cdx.json` | windows | x64 | platform-sbom | 344,639 | `5a3a3e9adfdcb607dd106f050b11f7e872e3842d52dbbcf2bb28a7dabba557b0` | n/a (per-platform CycloneDX SBOM) |
| `MedScale_0.1.0-beta.1_windows-x64-notices.zip` | windows | x64 | notices | 3,540,221 | `d8a960304dd357ec60b2bc7d9ae739421c685adc08d0446a0d3c52fefd74e295` | n/a (licenses, notices and MPL sources) |
| `MedScale_0.1.0-beta.1_windows-x64-package-manifest.json` | windows | x64 | package-manifest | 305,293 | `9916116ca3538fecac922386aa2519dc19abcf9aa91c90637416616ca46ef7ff` | n/a (signed/pinned per-installer JSON manifest) |
| `MedScale_0.1.0_aarch64.AppImage` | linux | arm64 | appimage | 99,826,184 | `55013405ae090aaeae820e0f5b2c9bd85fa96b1219bea8264c4fb4e743052899` | Opened without installing on a clean runner |
| `MedScale_0.1.0_aarch64.dmg` | macos | arm64 | dmg | 22,679,427 | `92e67c136f88922cc22478d96525682d7b449619c5445ca97b45bd81cdbfdd2e` | Mounted, copied to Applications, opened and removed on a clean runner |
| `MedScale_0.1.0_amd64.AppImage` | linux | x64 | appimage | 101,489,144 | `1da05db3e59afab564078844a5210792fd4d51358097ea9c757783c6d80043a2` | Opened without installing on a clean runner |
| `MedScale_0.1.0_amd64.deb` | linux | x64 | deb | 25,806,156 | `963e24b5d4d36e31700647ab2c81daa7b70f2a10226b0398b2e44787dca13508` | Installed, opened, reinstalled keeping data, and removed on a clean runner |
| `MedScale_0.1.0_arm64.deb` | linux | arm64 | deb | 26,205,184 | `cd210c46f985a77b32feed0f25e656b10ba39a04d70a8fc4ce8f843cfb4affdb` | Installed, opened, reinstalled keeping data, and removed on a clean runner |
| `MedScale_0.1.0_x64-portable.zip` | windows | x64 | portable | 26,272,004 | `b1e096e42586b022e7ced69a3df35c3cc75a27c0a933269e049c030ffc819303` | Extracted and opened on a clean runner |
| `MedScale_0.1.0_x64-setup.exe` | windows | x64 | installer | 15,247,559 | `980cdcc33c8e530fcd5169152f6d02ce6ab5793b12dbdd6dc5a32ae26c1a10a3` | Installed, opened and uninstalled on a clean runner (Windows installed journey) |
| `MedScale_0.1.0_x64.dmg` | macos | x64 | dmg | 24,850,556 | `2d6a812796ce6a6949b0830c0606b1526b6bf923d1fbacb4ee870c85fd6e1d10` | Mounted, copied to Applications, opened and removed on a clean runner |
| `medscale-0.1.0-aarch64-apple-darwin.tar.gz` | cli | aarch64-apple-darwin | cli | 24,014,005 | `1a68ebc6475ede3bd3b33f5f660bb1ff0b669f5654d777141a7cd487ecde2dfb` | Binary tests, then extracted and run from a clean PATH |
| `medscale-0.1.0-aarch64-unknown-linux-gnu.tar.gz` | cli | aarch64-unknown-linux-gnu | cli | 26,857,445 | `5c18b93c99eb2d71df972fb7b9bdcc3bcfc9bc9d9f0308058746c8240402f148` | Binary tests, then extracted and run from a clean PATH |
| `medscale-0.1.0-x86_64-apple-darwin.tar.gz` | cli | x86_64-apple-darwin | cli | 25,287,339 | `f6f76209e23d3704a06f60055e0f2c167633e2454a96ae66f2fbcbec72503d15` | Extracted and run (version, status) under Rosetta 2; binary tests not run on Intel |
| `medscale-0.1.0-x86_64-pc-windows-msvc.zip` | cli | x86_64-pc-windows-msvc | cli | 26,683,164 | `c838f900f3dc0c73898d8deba8dd1e81e031f7025906519ebb4055d7d1bcff5d` | Binary tests, then extracted and run from a clean PATH |
| `medscale-0.1.0-x86_64-unknown-linux-gnu.tar.gz` | cli | x86_64-unknown-linux-gnu | cli | 26,484,214 | `1eac098dae47e03e3cc6963a96aab9d7f258d0f819002f5ca958ee67c28cd84c` | Binary tests, then extracted and run from a clean PATH |

## Warnings shown with each download

- **windows:** Unsigned: SmartScreen warns (More info, Run anyway); Smart App Control blocks it.
- **macos:** Ad-hoc signed, not notarized: approve once under System Settings, Privacy & Security, Open Anyway.
- **linux:** Unsigned: check the SHA-256 before installing. arm64 needs an ARMv8.2-A CPU with FP16.
- **cli:** Unsigned: the same SmartScreen and Gatekeeper prompts apply to the binary.

## Still open (not blocking an unsigned engineering beta, stated publicly)

- Not code-signed by a trusted publisher (founder decision; SignPath Foundation possible after a first release).
- Smart App Control on Windows 11 blocks unsigned apps; there is no workaround we recommend.
- No automatic updates. Users install a newer version over the old one; back up the vault first.
- Upgrades between released versions are untested: this is the first release.
- Real patient data blockers B2, B3 and B4 remain (REAL_DATA_READINESS.md).

## To publish (founder only)

1. Review the files and the run above.
2. Create the GitHub Release `v0.1.0-beta.1` from commit `3d120c0100d0c8ffc74c3bd681d6a00a8937f75a` with these exact files and make it immutable.
3. Post one GitHub comment containing these 13 `APPROVE` lines and 13 `SIGNING` lines:

```
APPROVE 55013405ae090aaeae820e0f5b2c9bd85fa96b1219bea8264c4fb4e743052899
APPROVE 92e67c136f88922cc22478d96525682d7b449619c5445ca97b45bd81cdbfdd2e
APPROVE 1da05db3e59afab564078844a5210792fd4d51358097ea9c757783c6d80043a2
APPROVE 963e24b5d4d36e31700647ab2c81daa7b70f2a10226b0398b2e44787dca13508
APPROVE cd210c46f985a77b32feed0f25e656b10ba39a04d70a8fc4ce8f843cfb4affdb
APPROVE b1e096e42586b022e7ced69a3df35c3cc75a27c0a933269e049c030ffc819303
APPROVE 980cdcc33c8e530fcd5169152f6d02ce6ab5793b12dbdd6dc5a32ae26c1a10a3
APPROVE 2d6a812796ce6a6949b0830c0606b1526b6bf923d1fbacb4ee870c85fd6e1d10
APPROVE 1a68ebc6475ede3bd3b33f5f660bb1ff0b669f5654d777141a7cd487ecde2dfb
APPROVE 5c18b93c99eb2d71df972fb7b9bdcc3bcfc9bc9d9f0308058746c8240402f148
APPROVE f6f76209e23d3704a06f60055e0f2c167633e2454a96ae66f2fbcbec72503d15
APPROVE c838f900f3dc0c73898d8deba8dd1e81e031f7025906519ebb4055d7d1bcff5d
APPROVE 1eac098dae47e03e3cc6963a96aab9d7f258d0f819002f5ca958ee67c28cd84c
SIGNING windows unsigned
SIGNING windows-portable unsigned
SIGNING macos ad-hoc
SIGNING macos-intel ad-hoc
SIGNING linux-deb unsigned
SIGNING linux-appimage unsigned
SIGNING linux-arm64-deb unsigned
SIGNING linux-arm64-appimage unsigned
SIGNING cli-windows-x64 unsigned
SIGNING cli-macos-arm64 unsigned
SIGNING cli-macos-x64 unsigned
SIGNING cli-linux-x64 unsigned
SIGNING cli-linux-arm64 unsigned
```

4. Engineering then adds the tag to the download page's qualification gate and fills `release-manifest.json`; `npm run verify-release` must pass before any link appears.
