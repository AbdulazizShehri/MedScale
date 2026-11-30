// Opt-in real-artifact lane: a signed local bundle run through ONNX Runtime.
//
// This suite is skipped unless MEDSCALE_FLUTTER_REAL_BUNDLE_DIR is set. It
// refuses to run against the fixture session, so a mock-only run can never
// qualify a real runtime claim. Inputs are local files supplied by the
// operator; nothing is downloaded.
//
//   MEDSCALE_FFI_LIBRARY               libopenmed_ffi built with ONNX Runtime
//   MEDSCALE_FLUTTER_REAL_BUNDLE_DIR   signed portable bundle directory
//   MEDSCALE_FLUTTER_REAL_TRUST_POLICY trust-policy JSON for its signing key
//   MEDSCALE_FLUTTER_REAL_VECTORS      pre-tokenized synthetic cases (README)
//   MEDSCALE_FLUTTER_REAL_OS_VERSION   optional dotted OS version
//   MEDSCALE_FLUTTER_REAL_NOW          optional YYYY-MM-DDTHH:MM:SSZ instant
//   MEDSCALE_FLUTTER_REAL_EVIDENCE     optional path for value-free evidence

import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:medscalekit_flutter/medscalekit.dart';

String? _env(String name) {
  final String? value = Platform.environment[name];
  return value == null || value.isEmpty ? null : value;
}

String _required(String name) {
  final String? value = _env(name);
  if (value == null) {
    throw StateError('$name is required for the real-artifact lane');
  }
  return value;
}

Map<String, dynamic> _json(String path) =>
    jsonDecode(File(path).readAsStringSync()) as Map<String, dynamic>;

void main() {
  final String? bundleDirectory = _env('MEDSCALE_FLUTTER_REAL_BUNDLE_DIR');
  final Object skip = bundleDirectory == null
      ? 'set MEDSCALE_FLUTTER_REAL_BUNDLE_DIR to run the real-artifact lane'
      : false;

  test('a signed local bundle matches its vectors through ONNX Runtime',
      () async {
    expect(
      Platform.environment['MEDSCALE_FFI_TEST_SESSION'],
      isNot('1'),
      reason: 'a fixture session cannot qualify a real runtime claim',
    );
    final String library = _required('MEDSCALE_FFI_LIBRARY');
    final Set<MedScaleSessionKind> kinds =
        MedScaleKit.nativeSessionKinds(nativeLibraryPath: library);
    expect(kinds, contains(MedScaleSessionKind.onnxRuntime));
    expect(kinds, isNot(contains(MedScaleSessionKind.fixture)));

    final MedScalePlatformSupport support = MedScaleKit.platformSupport;
    expect(support.supported, isTrue);
    final MedScaleVerifiedBundle bundle = await MedScaleVerifiedBundle.open(
      directory: bundleDirectory!,
      trustPolicy: PortableBundleTrustPolicy.fromJson(
        _json(_required('MEDSCALE_FLUTTER_REAL_TRUST_POLICY')),
      ),
      context: PortableBundleContext(
        now: _env('MEDSCALE_FLUTTER_REAL_NOW') ??
            portableBundleTimestamp(DateTime.now()),
        target: PortableBundleTarget.flutter(
          platform: support.platform,
          osVersion: _env('MEDSCALE_FLUTTER_REAL_OS_VERSION'),
        ),
      ),
    );

    final Map<String, dynamic> vectors =
        _json(_required('MEDSCALE_FLUTTER_REAL_VECTORS'));
    expect(vectors['schema'], 'medscale.flutter_ffi.real_vectors');
    expect(vectors['version'], 1);
    final double tolerance =
        (vectors['score_tolerance'] as num? ?? 0.001).toDouble();
    final List<Map<String, dynamic>> cases =
        (vectors['cases'] as List<dynamic>).cast<Map<String, dynamic>>();
    expect(cases, isNotEmpty);
    final Map<String, MedScaleTokenBatch> batches = <String, MedScaleTokenBatch>{
      for (final Map<String, dynamic> item in cases)
        item['text'] as String: MedScaleTokenBatch(
          inputIds: (item['input_ids'] as List<dynamic>).cast<int>(),
          attentionMask: (item['attention_mask'] as List<dynamic>).cast<int>(),
          offsets: <MedScaleTokenOffset>[
            for (final Object? pair in item['offsets'] as List<dynamic>)
              MedScaleTokenOffset(
                (pair as List<dynamic>)[0] as int,
                pair[1] as int,
              ),
          ],
        ),
    };

    final MedScaleKit kit = await MedScaleKit.loadBundle(
      bundle: bundle,
      tokenizer: (String text) => batches[text]!,
      nativeLibraryPath: library,
    );
    int passed = 0;
    try {
      expect(kit.sessionKind, MedScaleSessionKind.onnxRuntime);
      for (final Map<String, dynamic> item in cases) {
        final String id = item['id'] as String;
        final MedScaleDeidentificationResult result = await kit.deidentify(
          item['text'] as String,
          threshold: (item['threshold'] as num? ?? 0.5).toDouble(),
        );
        final List<dynamic> expected = item['expected_spans'] as List<dynamic>;
        expect(result.spans, hasLength(expected.length), reason: id);
        for (int index = 0; index < expected.length; ++index) {
          final Map<String, dynamic> span =
              expected[index] as Map<String, dynamic>;
          expect(result.spans[index].start, span['start'], reason: id);
          expect(result.spans[index].end, span['end'], reason: id);
          expect(result.spans[index].label, span['label'], reason: id);
          expect(
            result.spans[index].score,
            closeTo((span['score'] as num).toDouble(), tolerance),
            reason: id,
          );
        }
        expect(result.deidentifiedText, item['expected_redacted'], reason: id);
        passed += 1;
      }
    } finally {
      kit.close();
    }

    final String? evidence = _env('MEDSCALE_FLUTTER_REAL_EVIDENCE');
    if (evidence != null) {
      File(evidence).writeAsStringSync(jsonEncode(<String, Object>{
        'bundle_id': bundle.bundleId,
        'cases': cases.length,
        'content_id': bundle.contentId,
        'passed': passed,
        'platform': support.platform,
        'runtime_format': bundle.runtimeFormat,
        'runtime_id': bundle.runtimeId,
        'runtime_precision': bundle.runtimePrecision,
        'schema': 'medscale.flutter_ffi.real_artifact_evidence',
        'sequence': bundle.sequence,
        'session_kind': 'onnx_runtime',
        'version': 1,
      }));
    }
  }, skip: skip);
}
