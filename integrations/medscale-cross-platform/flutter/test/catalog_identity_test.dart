import 'package:flutter_test/flutter_test.dart';
import 'package:medscalekit_flutter/medscalekit.dart';

void main() {
  test('exposes 0.1.0 package version, safety disclaimer, and qualification posture', () {
    expect(medScaleKitPackageVersion, equals('0.1.0'));
    expect(medScaleClinicalSafetyDisclaimer.toLowerCase(), contains('not cleared or approved'));
    final summary = describeMedScaleCatalogModel(
      'OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M',
      formats: const <String>['onnx'],
      license: 'apache-2.0',
      task: 'zero-shot-ner',
    );
    expect(summary.identity.medscaleCatalogId, equals('medscale/anatomy-medium-209m'));
    expect(summary.identity.displayName, equals('MedScale Anatomy Medium — 209M'));
    expect(summary.provenance, contains('does not claim original authorship'));

    final q = qualifyMedScaleCatalogEntry(
      'OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M',
      formats: const <String>['onnx'],
      license: 'apache-2.0',
      task: 'token-classification',
    );
    expect(q.highestTier, equals('entity_f1_benchmarked'));
    expect(q.executionStatus, equals('DISCOVERABLE'));
    expect(q.runtimeCompatibility, equals('expected_runnable'));
  });
}
