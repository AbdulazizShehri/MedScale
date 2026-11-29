// MedScaleKit for platforms without dart:io and dart:ffi, such as Flutter web.
//
// Every entry point reports an explicit, typed unsupported result instead of
// failing to compile or falling back to a remote service. Browser apps use the
// `medscale` npm package, which runs the same verifier with WebCrypto.

import 'dart:typed_data';

import 'errors.dart';
import 'portable_bundle_types.dart';
import 'types.dart';

const String _platform = 'web';

/// Portable-bundle verification is unavailable without dart:ffi.
class PortableBundle {
  PortableBundle._();

  /// Returns a refused result with `signature_verifier_unavailable`.
  static PortableBundleVerification verify({
    required List<int> manifest,
    required List<int> envelope,
    required PortableBundleTrustPolicy trustPolicy,
    required PortableBundleContext context,
    Map<String, List<int>>? files,
  }) {
    context.validate();
    return const PortableBundleVerification(
      ok: false,
      reason: 'signature_verifier_unavailable',
      contentId: null,
    );
  }

  /// Returns a refused result with `signature_verifier_unavailable`.
  static PortableBundleVerification verifyDirectory(
    String directory, {
    required PortableBundleTrustPolicy trustPolicy,
    required PortableBundleContext context,
  }) {
    context.validate();
    return const PortableBundleVerification(
      ok: false,
      reason: 'signature_verifier_unavailable',
      contentId: null,
    );
  }

  /// Throws [MedScaleUnsupportedPlatformException].
  static String canonicalJson(Object? value) =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  static Map<String, dynamic> parseManifest(
    List<int> manifest, {
    List<String> understoodExtensions = const <String>[],
  }) =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  static String contentId(List<int> manifest) =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  static Uint8List signingInput(List<int> manifest) =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  static bool verifyEd25519(
    List<int> publicKey,
    List<int> signature,
    List<int> message,
  ) =>
      throw const MedScaleUnsupportedPlatformException(_platform);
}

/// Verified bundles cannot be opened without dart:ffi.
class MedScaleVerifiedBundle {
  MedScaleVerifiedBundle._();

  /// Throws [MedScaleUnsupportedPlatformException].
  static Future<MedScaleVerifiedBundle> open({
    required String directory,
    required PortableBundleTrustPolicy trustPolicy,
    required PortableBundleContext context,
    String? runtimeId,
  }) async =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  PortableBundleVerification get verification =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  String get contentId =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  String get bundleId =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  int get sequence =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  String get runtimeId =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  String get runtimeFormat =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  String get runtimePrecision =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  List<String> get labels =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  Future<Uint8List> readVerifiedFile(String path) async =>
      throw const MedScaleUnsupportedPlatformException(_platform);
}

/// Native runtime ownership is unavailable without dart:ffi.
class MedScaleRuntimeOwner {
  /// Throws [MedScaleUnsupportedPlatformException].
  factory MedScaleRuntimeOwner.create({String? nativeLibraryPath}) =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  int get id => throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  int release() => throw const MedScaleUnsupportedPlatformException(_platform);
}

/// MedScaleKit is unsupported without dart:ffi.
class MedScaleKit {
  MedScaleKit._();

  /// Reports that this platform cannot load models.
  static MedScalePlatformSupport get platformSupport =>
      const MedScalePlatformSupport(
        platform: _platform,
        supported: false,
        runtimes: <String>[],
        reason: 'platform_unsupported',
      );

  /// Always zero: no native runtime exists on this platform.
  static int liveRuntimeCount({String? nativeLibraryPath}) => 0;

  /// Always empty: no native library exists on this platform.
  static Set<MedScaleSessionKind> nativeSessionKinds({
    String? nativeLibraryPath,
  }) =>
      const <MedScaleSessionKind>{};

  /// Throws [MedScaleUnsupportedPlatformException].
  static Future<MedScaleKit> loadBundle({
    required MedScaleVerifiedBundle bundle,
    required MedScaleTokenizer tokenizer,
    double defaultThreshold = 0.5,
    String? nativeLibraryPath,
    int ownerId = 0,
  }) async =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  double get defaultThreshold =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  MedScaleVerifiedBundle get bundle =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  int get generation =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Not reachable: no instance can be created on this platform.
  bool get isClosed => true;

  /// Not reachable: no instance can be created on this platform.
  MedScaleSessionKind get sessionKind =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  Future<List<MedScaleSpan>> extractPii(
    String text, {
    double? threshold,
    MedScaleCancellationToken? cancellation,
  }) async =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  Future<MedScaleDeidentificationResult> deidentify(
    String text, {
    double? threshold,
    MedScaleCancellationToken? cancellation,
  }) async =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// Throws [MedScaleUnsupportedPlatformException].
  Future<void> replaceBundle(MedScaleVerifiedBundle bundle) async =>
      throw const MedScaleUnsupportedPlatformException(_platform);

  /// No-op: nothing native to release.
  void close() {}
}
