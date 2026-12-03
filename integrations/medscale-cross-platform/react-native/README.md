# MedScaleKit React Native

`@medscale/kit-react-native` is a React Native bridge to MedScaleKit for
on-device PII analysis and de-identification. JavaScript calls go to the native
`MedScaleKitRN` module: MedScaleKit (Swift) on iOS and MedScaleKit Android on
Android. Spans returned to JavaScript carry offsets, labels, scores and HMAC
text hashes rather than matched source text.

The package is private and is not published to npm yet. Install it from a
local checkout or a workspace path.

## Requirements

| Surface | Minimum |
| --- | --- |
| React Native | 0.77 (peer dependency `react-native >= 0.77`) |
| iOS deployment target | 17.0 (the MedScaleKit Swift package floor) |
| Android `minSdkVersion` | 26 (the MedScaleKit Android floor) |
| Android build JDK | 17 |

React Native 0.77 is the compile baseline: the Android module pins
`com.facebook.react:react-android:0.77.3` for standalone builds, and the iOS
podspec needs `spm_dependency`, which React Native added in 0.75. When the
module is built on its own it uses AGP 8.7.3, Kotlin 2.0.21 and `compileSdk`
35. Inside an app, the React Native Gradle plugin forces the app's own
`react-android` version and the app's Android Gradle Plugin and Kotlin
versions apply.

## Autolinking

The package ships what the React Native CLI needs to autolink both platforms:

- `medscale-kit-react-native.podspec` at the package root, found by CocoaPods
  autolinking.
- `ios/MedScaleKitRN.m`, the Objective-C export file that registers the Swift
  `MedScaleKitRN` class and its four promise methods with `RCT_EXTERN_MODULE`.
- `android/build.gradle` (namespace `si.medscale.medscalekit.reactnative`) and
  `MedScaleKitRnPackage`, which registers `MedScaleKitRnModule` as
  `MedScaleKitRN`.
- `react-native.config.js`, which names the Android package import and
  instance. The CLI loads it with `require()`, so the package is CommonJS
  (no `"type": "module"`).

### iOS

MedScaleKit is a Swift package, not a CocoaPods pod. The podspec calls React
Native's `spm_dependency` helper, which adds the `MedScaleKit` product from
`https://github.com/AbdulazizShehri/MedScale.git` (up to the next major version
from `0.1.0`) to this pod's target during `pod install`. In the app's `Podfile`:

```ruby
platform :ios, '17.0'
```

React Native prints a warning when Swift package dependencies are linked
statically; build with `USE_FRAMEWORKS=dynamic pod install` if static linking
fails. The MLX backend does not run on the iOS Simulator; use a device, or the
Core ML backend in the Simulator.

### Android

MedScaleKit Android is published from immutable MedScale release tags through
JitPack. The module declares the scoped repository itself. If the app
centralizes repositories with `repositoriesMode`, use `PREFER_SETTINGS` and add
the repository to the app's `settings.gradle`:

```groovy
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
        maven {
            url "https://jitpack.io"
            content { includeGroup "com.github.AbdulazizShehri" }
        }
    }
}
```

These `rootProject.ext` properties override the module defaults:

| Property | Default |
| --- | --- |
| `compileSdkVersion` | `35` |
| `reactNativeVersion` | `0.77.3` |
| `medscalekitAndroidDependency` | `si.medscale:medscalekit:0.1.0` |
| `kotlinxCoroutinesVersion` | `1.8.1` |

Newer MedScaleKit Android AARs package the NDK's `libc++_shared.so`, which the
DJL tokenizer library needs; pre-0.1.0 snapshots predated that. React Native
ships its own copy, so the app must keep one with
`packaging.jniLibs.pickFirsts += "**/libc++_shared.so"`. The React Native
Gradle plugin (`com.facebook.react`, 0.77) already adds that rule to the app
module, so apps that apply it need no change; other hosts add it to the app's
`android` block. The kept copy should come from the newest NDK in the app. See
[Shared C++ runtime](../../docs/android-integration.md#shared-c-runtime-libc_sharedso).

## Privacy and Clinical Safety Disclaimer

- **Non-diagnostic & not cleared:** `@medscale/kit-react-native` (`0.1.0`) provides assistive on-device de-identification and NLP bridge bindings only. It is **not** a cleared medical device and must not autonomously diagnose or treat.
- **Synthetic / authorized scope:** Default qualification tracks use synthetic or authorized non-identifiable inputs; human review is required for clinical workflows.

## New Architecture

`MedScaleKitRN` is a legacy bridge module. The package does not provide a
codegen spec (`codegenConfig`) or a TurboModule implementation. Under the New
Architecture, React Native exposes the module through its automatic interop
layer, and `src/index.ts` resolves it through `TurboModuleRegistry` first, then
`NativeModules`.

## Errors and privacy

When the native module is not linked, every call rejects with
`MedScaleKitRN is not installed in the React Native runtime`.

Native rejections use one of four codes: `medscalekit_load_failed`,
`medscalekit_analyze_failed`, `medscalekit_extract_failed` and
`medscalekit_deidentify_failed`. The message is either a fixed bridge message
(for example `MedScaleKit model is not loaded`) or
`MedScaleKit native call failed`. Input text, file paths, option values and the
underlying native error are never forwarded, and the bridge code writes
nothing to native logs.

## Tests

From this directory:

```bash
npm ci
npm test
```

Packaging and native registration checks run from the repository root:

```bash
python -m pytest tests/mobile/test_rn_packaging.py -q
```
