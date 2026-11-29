#!/usr/bin/env bash
# Fail fast unless the MedScaleKitRN bridge can be autolinked into a host app.
#
# The bridge package on master ships only src/index.ts and the two native
# module sources. Autolinking needs the packaging from #4478: a podspec, the
# Objective-C RCT_EXTERN_MODULE export, an Android Gradle module with a
# ReactPackage, react-native.config.js, and a CommonJS package.json. Until
# that lands, the simulator and emulator parity jobs cannot build.
set -euo pipefail

PACKAGE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
missing=()
for path in \
  medscale-kit-react-native.podspec \
  ios/MedScaleKitRN.m \
  android/build.gradle \
  react-native.config.js; do
  [[ -e "$PACKAGE_DIR/$path" ]] || missing+=("$path")
done
if ! find "$PACKAGE_DIR/android" -name 'MedScaleKitRnPackage.kt' -print -quit | grep -q .; then
  missing+=("android/**/MedScaleKitRnPackage.kt")
fi
if node -e 'process.exit(require(process.argv[1]).type === "module" ? 0 : 1)' \
  "$PACKAGE_DIR/package.json"; then
  missing+=("package.json without \"type\": \"module\"")
fi

if ((${#missing[@]} > 0)); then
  echo "::error::React Native parity needs the MedScaleKitRN packaging from #4478. Missing: ${missing[*]}" >&2
  exit 1
fi
echo "MedScaleKitRN packaging present"
