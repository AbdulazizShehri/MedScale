/// Package release version aligned across MedScale v0.1.0 SDKs.
const String medScaleKitPackageVersion = '0.1.0';

/// Mandatory clinical boundary notice: assistive software output only.
const String medScaleClinicalSafetyDisclaimer =
    'Assistive on-device NLP utilities for clinician or research review only. '
    'Not cleared or approved as a medical device; do not use for autonomous '
    'diagnosis or clinical decisions. Validate on synthetic or authorized data.';

/// Deterministic MedScale catalog identity paired with upstream provenance.
class MedScaleCatalogIdentity {
  const MedScaleCatalogIdentity({
    required this.medscaleCatalogId,
    required this.displayName,
    required this.sourceRepoId,
    required this.sourcePublisher,
  });

  final String medscaleCatalogId;
  final String displayName;
  final String sourceRepoId;
  final String sourcePublisher;
}

/// 5-tier catalog qualification posture matching MedScale Core (ecosystem_v4).
class MedScaleCatalogQualification {
  const MedScaleCatalogQualification({
    required this.highestTier,
    required this.cataloged,
    required this.rightsPermissive,
    required this.downloadableOptIn,
    required this.runtimeCompatible,
    required this.inferenceTested,
    required this.entityF1Benchmarked,
    required this.clinicallyEvaluated,
    required this.executionStatus,
    required this.runtimeCompatibility,
  });

  final String highestTier;
  final bool cataloged;
  final bool rightsPermissive;
  final bool downloadableOptIn;
  final bool runtimeCompatible;
  final bool inferenceTested;
  final bool entityF1Benchmarked;
  final bool clinicallyEvaluated;
  final String executionStatus;
  final String runtimeCompatibility;
}

const Set<String> _permissiveLicenses = <String>{
  'apache-2.0',
  'mit',
  'bsd-2-clause',
  'bsd-3-clause',
  'isc',
  'cc0-1.0',
  'cc-by-3.0',
  'cc-by-4.0',
  'unlicense',
  'mpl-2.0',
};

const Set<String> _benchmarkedEntityF1Repos = <String>{
  'OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M',
  'OpenMed/OpenMed-NER-AnatomyDetect-BioMed-109M',
  'OpenMed/OpenMed-NER-AnatomyDetect-BioMed-335M',
  'OpenMed/OpenMed-NER-AnatomyDetect-TinyMed-135M',
  'OpenMed/OpenMed-NER-DiseaseDetect-BioClinical-108M',
  'OpenMed/OpenMed-NER-DiseaseDetect-BioMed-335M',
  'OpenMed/OpenMed-NER-DiseaseDetect-BioPatient-108M',
  'OpenMed/OpenMed-NER-PharmaDetect-BioClinical-108M',
  'OpenMed/OpenMed-NER-PharmaDetect-BioMed-109M',
  'OpenMed/OpenMed-NER-PharmaDetect-BioMed-335M',
  'OpenMed/OpenMed-NER-PharmaDetect-TinyMed-135M',
  'OpenMed/OpenMed-PII-BioClinicalBERT-Base-110M-v1',
  'OpenMed/OpenMed-PII-BioClinicalModern-Base-149M-v1',
  'OpenMed/OpenMed-PII-ClinicalE5-Small-33M-v1',
  'OpenMed/OpenMed-PII-ClinicalLongformer-Base-149M-v1',
  'OpenMed/OpenMed-PII-FastClinical-Small-82M-v1',
  'OpenMed/OpenMed-PII-LiteClinical-Small-66M-v1',
  'OpenMed/OpenMed-PII-SuperClinical-Base-184M-v1',
  'OpenMed/OpenMed-PII-SuperClinical-Small-44M-v1',
  'OpenMed/OpenMed-PII-SuperMedical-Base-125M-v1',
  'OpenMed/OpenMed-PII-mLiteClinical-Base-135M-v1',
};

String formatCatalogProvenance(
  String sourceRepoId,
  String sourcePublisher,
  String license,
) {
  return 'MedScale ecosystem catalog alias for discovery and resolution; '
      'upstream model weights and repository are published by $sourcePublisher '
      '($sourceRepoId) under license $license. MedScale does not claim original '
      'authorship of upstream third-party weights.';
}

MedScaleCatalogQualification qualifyMedScaleCatalogEntry(
  String sourceRepoId, {
  List<String> formats = const <String>[],
  String? license,
  String? task,
}) {
  final normLic = (license ?? '').trim().toLowerCase();
  final rightsPermissive = _permissiveLicenses.contains(normLic);
  final normFormats = formats.map((f) => f.trim().toLowerCase()).toList();
  final normTask = (task ?? '').trim().toLowerCase();
  final hasOnnx = normFormats.any((f) => f.contains('onnx'));
  final hasSafetensors = normFormats.any((f) => f.contains('safetensors'));
  final hasDownloadable = normFormats.any(
    (f) => f.contains('onnx') || f.contains('safetensors') || f == 'pytorch' || f == 'gguf',
  );
  final supportedTask = normTask == 'token-classification' ||
      normTask == 'text-classification' ||
      normTask == 'sequence-classification';

  final String runtimeCompatibility;
  final bool runtimeCompatible;
  if (!rightsPermissive) {
    runtimeCompatibility = 'rights_pending';
    runtimeCompatible = false;
  } else if (hasOnnx && supportedTask) {
    runtimeCompatibility = 'expected_runnable';
    runtimeCompatible = true;
  } else if (hasSafetensors && supportedTask) {
    runtimeCompatibility = 'expected_runnable_safetensors';
    runtimeCompatible = true;
  } else {
    runtimeCompatibility = 'metadata_only';
    runtimeCompatible = false;
  }

  final downloadableOptIn = rightsPermissive && (runtimeCompatible || hasDownloadable);
  final entityBench = _benchmarkedEntityF1Repos.contains(sourceRepoId);
  final highestTier = entityBench
      ? 'entity_f1_benchmarked'
      : runtimeCompatible
          ? 'runtime_compatible'
          : downloadableOptIn
              ? 'downloadable_opt_in'
              : 'cataloged';

  return MedScaleCatalogQualification(
    highestTier: highestTier,
    cataloged: true,
    rightsPermissive: rightsPermissive,
    downloadableOptIn: downloadableOptIn,
    runtimeCompatible: runtimeCompatible,
    inferenceTested: false,
    entityF1Benchmarked: entityBench,
    clinicallyEvaluated: false,
    executionStatus: rightsPermissive ? 'DISCOVERABLE' : 'RIGHTS_PENDING',
    runtimeCompatibility: runtimeCompatibility,
  );
}

const Map<String, List<String>> _generalAndVisionOverrides =
    <String, List<String>>{
  'laneformer-2b-it-q4-mlx': <String>[
    'medscale/clinical-laneformer-2b-it-q4-mlx',
    'MedScale Laneformer Instruct — 2B (Q4 MLX)',
  ],
  'maple-preview-4bit-mlx': <String>[
    'medscale/clinical-maple-preview-4bit-mlx',
    'MedScale Maple Preview (4-bit MLX)',
  ],
  'maple-preview-4bit-onnx-android': <String>[
    'medscale/clinical-maple-preview-4bit-onnx-mobile',
    'MedScale Maple Preview (4-bit ONNX Mobile)',
  ],
  'maple-preview-4bit-onnx-webgpu': <String>[
    'medscale/clinical-maple-preview-4bit-onnx-webgpu',
    'MedScale Maple Preview (4-bit ONNX WebGPU)',
  ],
  'maple-preview-8bit-mlx': <String>[
    'medscale/clinical-maple-preview-8bit-mlx',
    'MedScale Maple Preview (8-bit MLX)',
  ],
  'Ministral-3B-Medical-v1': <String>[
    'medscale/clinical-ministral-3b-medical-v1',
    'MedScale Medical Ministral — 3B',
  ],
  'Ministral-3B-PII-Preview': <String>[
    'medscale/pii-ministral-3b-preview',
    'MedScale PII Ministral Preview — 3B',
  ],
  'Qwen2.5-VL-3B-Medical-v1': <String>[
    'medscale/clinical-qwen2.5-vl-3b-medical-v1',
    'MedScale Medical Qwen2.5-VL — 3B',
  ],
  'Qwen3.5-2B-Medical-v1': <String>[
    'medscale/clinical-qwen3.5-2b-medical-v1',
    'MedScale Medical Qwen3.5 — 2B',
  ],
  'Ministral-3B-MedVL': <String>[
    'medscale/vision-ministral-3b-medvl',
    'MedScale Vision Ministral MedVL — 3B',
  ],
  'Qwen2.5-3B-MedVL': <String>[
    'medscale/vision-qwen2.5-3b-medvl',
    'MedScale Vision Qwen2.5 MedVL — 3B',
  ],
  'Qwen3.5-2B-MedVL': <String>[
    'medscale/vision-qwen3.5-2b-medvl',
    'MedScale Vision Qwen3.5 MedVL — 2B',
  ],
};

const List<List<String>> _variantSuffixes = <List<String>>[
  <String>['-onnx-android', '-onnx-mobile', ' (ONNX Mobile)'],
  <String>['-onnx-webgpu', '-onnx-webgpu', ' (ONNX WebGPU)'],
  <String>['-mlx-8bit', '-mlx-8bit', ' (8-bit MLX)'],
  <String>['-mlx-q8', '-mlx-q8', ' (Q8 MLX)'],
  <String>['-mlx-4bit', '-mlx-4bit', ' (4-bit MLX)'],
  <String>['-mlx-q4', '-mlx-q4', ' (Q4 MLX)'],
  <String>['-mlx', '-mlx', ' (MLX)'],
];

const Map<String, List<String>> _domainLabels = <String, List<String>>{
  'Anatomy': <String>['Anatomy', 'anatomy'],
  'BloodCancer': <String>['Blood Cancer', 'blood-cancer'],
  'Chemical': <String>['Chemical', 'chemical'],
  'DNA': <String>['DNA', 'dna'],
  'Disease': <String>['Disease', 'disease'],
  'Genome': <String>['Genome', 'genome'],
  'Genomic': <String>['Genomic', 'genomic'],
  'Oncology': <String>['Oncology', 'oncology'],
  'Organism': <String>['Organism', 'organism'],
  'Pathology': <String>['Pathology', 'pathology'],
  'Pharma': <String>['Pharma', 'pharma'],
  'Protein': <String>['Protein', 'protein'],
  'Species': <String>['Species', 'species'],
};

const Map<String, String> _tokenLabels = <String, String>{
  'BiomedBERTFull': 'BiomedBERT Full',
  'ClinicDischarge': 'Clinic Discharge',
  'LiteClinicalU': 'LiteClinical-U',
  'mClinicalE5': 'Multilingual ClinicalE5',
  'mLiteClinical': 'Multilingual LiteClinical',
  'mSuperClinical': 'Multilingual SuperClinical',
};

String _sanitizeSlugSegment(String raw) {
  final sanitized = raw.toLowerCase().replaceAll(RegExp(r'[^a-z0-9.]+'), '-');
  return sanitized.replaceAll(RegExp(r'^-+|-+$'), '');
}

String _capitalizeWord(String word) {
  if (word.isEmpty) return word;
  return '${word[0].toUpperCase()}${word.substring(1)}';
}

/// Deterministic user-facing catalog identity derived from upstream repo ID.
MedScaleCatalogIdentity deriveMedScaleCatalogIdentity(String sourceRepoId) {
  final slashIdx = sourceRepoId.indexOf('/');
  final sourcePublisher =
      slashIdx >= 0 ? sourceRepoId.substring(0, slashIdx) : 'unknown';
  final slug =
      slashIdx >= 0 ? sourceRepoId.substring(slashIdx + 1) : sourceRepoId;

  final ov = _generalAndVisionOverrides[slug];
  if (ov != null) {
    return MedScaleCatalogIdentity(
      medscaleCatalogId: ov[0],
      displayName: ov[1],
      sourceRepoId: sourceRepoId,
      sourcePublisher: sourcePublisher,
    );
  }

  var withoutFormat = slug;
  var fmtSlug = '';
  var fmtDisp = '';
  for (final entry in _variantSuffixes) {
    if (slug.endsWith(entry[0])) {
      withoutFormat = slug.substring(0, slug.length - entry[0].length);
      fmtSlug = entry[1];
      fmtDisp = entry[2];
      break;
    }
  }

  var work = withoutFormat.endsWith('-v1')
      ? withoutFormat.substring(0, withoutFormat.length - 3)
      : withoutFormat;
  if (sourcePublisher.isNotEmpty &&
      work.toLowerCase().startsWith('${sourcePublisher.toLowerCase()}-')) {
    work = work.substring(sourcePublisher.length + 1);
  }

  if (work.startsWith('privacy-filter')) {
    final rest = work.substring('privacy-filter'.length).replaceFirst(RegExp(r'^-+'), '');
    final parts = rest.split('-').where((p) => p.isNotEmpty).toList();
    final labels = parts.map((p) {
      if (p == 'multilingual') return 'Multilingual';
      if (p == 'nemotron') return 'Nemotron';
      if (p == 'v2') return 'v2';
      return _capitalizeWord(p);
    }).toList();
    final suffixPart = parts.isEmpty ? '' : '-${parts.join('-')}';
    final labelPart = labels.isEmpty ? '' : ' ${labels.join(' ')}';
    return MedScaleCatalogIdentity(
      medscaleCatalogId: 'medscale/privacy-filter$suffixPart$fmtSlug',
      displayName: 'MedScale Privacy Filter$labelPart$fmtDisp',
      sourceRepoId: sourceRepoId,
      sourcePublisher: sourcePublisher,
    );
  }

  if (work.startsWith('ZeroShot-NER-')) {
    final parts = work.substring('ZeroShot-NER-'.length).split('-');
    if (parts.length >= 3) {
      final domRaw = parts.first;
      final paramsRaw = parts.last;
      final mid = parts.sublist(1, parts.length - 1);
      final scaleRaw = mid.join(' ');
      final scaleSlug = mid.map((p) => p.toLowerCase()).join('-');
      final domEntry = _domainLabels[domRaw];
      final domDisp = domEntry != null ? domEntry[0] : domRaw;
      final domSlug =
          domEntry != null ? domEntry[1] : _sanitizeSlugSegment(domRaw);
      final scaleDisp = scaleRaw == 'Multi' ? 'Multilingual' : scaleRaw;
      return MedScaleCatalogIdentity(
        medscaleCatalogId:
            'medscale/$domSlug-$scaleSlug-${paramsRaw.toLowerCase()}$fmtSlug',
        displayName: 'MedScale $domDisp $scaleDisp — $paramsRaw$fmtDisp',
        sourceRepoId: sourceRepoId,
        sourcePublisher: sourcePublisher,
      );
    }
  }

  if (work.startsWith('ClinicalNER-')) {
    final parts = work
        .substring('ClinicalNER-'.length)
        .split('-')
        .where((p) => p.isNotEmpty)
        .toList();
    if (parts.length >= 2) {
      final paramsRaw = parts.last;
      final mid = parts
          .sublist(0, parts.length - 1)
          .map((p) => _tokenLabels[p] ?? p)
          .join(' ');
      final lowerJoined = parts.map((p) => p.toLowerCase()).join('-');
      return MedScaleCatalogIdentity(
        medscaleCatalogId: 'medscale/clinical-ner-$lowerJoined$fmtSlug',
        displayName: 'MedScale Clinical NER $mid — $paramsRaw$fmtDisp',
        sourceRepoId: sourceRepoId,
        sourcePublisher: sourcePublisher,
      );
    }
  }

  if (work.startsWith('NER-')) {
    final parts = work
        .substring('NER-'.length)
        .split('-')
        .where((p) => p.isNotEmpty)
        .toList();
    if (parts.length >= 3) {
      final domRaw = parts.first;
      final paramsRaw = parts.last;
      final backbone = parts.sublist(1, parts.length - 1);
      final domKey =
          domRaw.endsWith('Detect') ? domRaw.substring(0, domRaw.length - 6) : domRaw;
      final domEntry = _domainLabels[domKey];
      final domDisp = domEntry != null ? domEntry[0] : domKey;
      final domSlug =
          domEntry != null ? domEntry[1] : _sanitizeSlugSegment(domKey);
      final backboneSlug = backbone.map((p) => p.toLowerCase()).join('-');
      final backboneDisp =
          backbone.map((p) => _tokenLabels[p] ?? p).join(' ');
      return MedScaleCatalogIdentity(
        medscaleCatalogId:
            'medscale/ner-$domSlug-$backboneSlug-${paramsRaw.toLowerCase()}$fmtSlug',
        displayName: 'MedScale $domDisp $backboneDisp — $paramsRaw$fmtDisp',
        sourceRepoId: sourceRepoId,
        sourcePublisher: sourcePublisher,
      );
    }
  }

  if (work.startsWith('PII-')) {
    final parts = work
        .substring('PII-'.length)
        .split('-')
        .where((p) => p.isNotEmpty)
        .toList();
    if (parts.length >= 2) {
      final paramsRaw = parts.last;
      final mid = parts
          .sublist(0, parts.length - 1)
          .map((p) => _tokenLabels[p] ?? p)
          .join(' ');
      final lowerJoined = parts.map((p) => p.toLowerCase()).join('-');
      return MedScaleCatalogIdentity(
        medscaleCatalogId: 'medscale/pii-$lowerJoined$fmtSlug',
        displayName: 'MedScale PII $mid — $paramsRaw$fmtDisp',
        sourceRepoId: sourceRepoId,
        sourcePublisher: sourcePublisher,
      );
    }
  }

  final cleanedSlug = _sanitizeSlugSegment(work);
  final cleanedOwner = _sanitizeSlugSegment(sourcePublisher);
  final fullSlug = (cleanedOwner.isNotEmpty && cleanedOwner != 'unknown')
      ? (cleanedSlug.isEmpty ? cleanedOwner : '$cleanedOwner-$cleanedSlug')
      : cleanedSlug;
  final aliasTail = fullSlug.isEmpty ? 'model' : fullSlug;
  final titleTail = fullSlug.isEmpty
      ? 'Catalog Model'
      : fullSlug
          .split('-')
          .where((p) => p.isNotEmpty)
          .map(_capitalizeWord)
          .join(' ');
  return MedScaleCatalogIdentity(
    medscaleCatalogId: 'medscale/$aliasTail$fmtSlug',
    displayName: 'MedScale $titleTail$fmtDisp',
    sourceRepoId: sourceRepoId,
    sourcePublisher: sourcePublisher,
  );
}

/// Unified user-facing catalog summary paired with qualification and provenance.
class MedScaleCatalogModelSummary {
  const MedScaleCatalogModelSummary({
    required this.identity,
    required this.qualification,
    required this.provenance,
  });

  final MedScaleCatalogIdentity identity;
  final MedScaleCatalogQualification qualification;
  final String provenance;
}

/// Returns MedScale catalog identity, 5-tier qualification posture, and provenance.
MedScaleCatalogModelSummary describeMedScaleCatalogModel(
  String sourceRepoId, {
  List<String> formats = const <String>[],
  String? license,
  String? task,
}) {
  final identity = deriveMedScaleCatalogIdentity(sourceRepoId);
  final qualification = qualifyMedScaleCatalogEntry(
    sourceRepoId,
    formats: formats,
    license: license,
    task: task,
  );
  final provenance = formatCatalogProvenance(
    identity.sourceRepoId,
    identity.sourcePublisher,
    license ?? 'unknown',
  );
  return MedScaleCatalogModelSummary(
    identity: identity,
    qualification: qualification,
    provenance: provenance,
  );
}
