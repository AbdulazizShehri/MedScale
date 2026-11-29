// swift-tools-version: 5.10
// The swift-tools-version declares the minimum version of Swift required to build this package.

import PackageDescription

// Mirror of the consumer-facing root Package.swift, used by the demos and the
// simulator CI lanes. Keep dependencies, requirements, products, platforms and
// target conditions identical; only target source paths may differ. CI enforces
// this with scripts/release/check_swift_manifest_drift.py.

let package = Package(
    name: "MedScaleKit",
    defaultLocalization: "en",
    platforms: [
        .iOS(.v17),
        .macOS(.v14),
        .watchOS(.v10),
        .visionOS(.v1),
    ],
    products: [
        .library(name: "MedScaleSpeech", targets: ["MedScaleSpeech"]),
        .library(
            name: "MedScaleKit",
            targets: ["MedScaleKit"]
        ),
        .library(
            name: "MedScaleExtensionSupport",
            targets: ["MedScaleExtensionSupport"]
        ),
        .library(
            name: "MedScaleShareExtension",
            targets: ["MedScaleShareExtension"]
        ),
        .library(
            name: "MedScaleActionExtension",
            targets: ["MedScaleActionExtension"]
        ),
    ],
    dependencies: [
        .package(url: "https://github.com/argmaxinc/argmax-oss-swift.git", exact: "1.1.1"),
        // swift-transformers for HuggingFace-compatible tokenization
        .package(url: "https://github.com/huggingface/swift-transformers.git", exact: "1.0.0"),
        .package(url: "https://github.com/ml-explore/mlx-swift.git", exact: "0.32.3"),
        // 3.32.3 is the first tag that contains upstream #419, which preserves
        // multimodal RoPE state from prefill into autoregressive decode.
        .package(url: "https://github.com/ml-explore/mlx-swift-lm.git", exact: "3.32.3"),
        .package(url: "https://github.com/weichsel/ZIPFoundation.git", from: "0.9.19"),
    ],
    targets: [
        .target(
            name: "MedScaleSpeech",
            dependencies: ["MedScaleKit", .product(name: "WhisperKit", package: "argmax-oss-swift")],
            path: "Sources/MedScaleSpeech"
        ),
        .testTarget(
            name: "MedScaleSpeechTests",
            dependencies: ["MedScaleSpeech", "MedScaleKit"],
            path: "Tests/MedScaleSpeechTests"
        ),
        .target(
            name: "MedScaleKit",
            dependencies: [
                .product(
                    name: "Transformers",
                    package: "swift-transformers",
                    condition: .when(platforms: [.iOS, .macOS])
                ),
                .product(
                    name: "MLX",
                    package: "mlx-swift",
                    condition: .when(platforms: [.iOS, .macOS])
                ),
                .product(
                    name: "MLXNN",
                    package: "mlx-swift",
                    condition: .when(platforms: [.iOS, .macOS])
                ),
                .product(
                    name: "MLXLMCommon",
                    package: "mlx-swift-lm",
                    condition: .when(platforms: [.iOS, .macOS])
                ),
                .product(
                    name: "MLXLLM",
                    package: "mlx-swift-lm",
                    condition: .when(platforms: [.iOS, .macOS])
                ),
                .product(
                    name: "ZIPFoundation",
                    package: "ZIPFoundation",
                    condition: .when(platforms: [.iOS, .macOS])
                ),
            ],
            resources: [
                .process("Resources")
            ]
        ),
        .target(
            name: "MedScaleExtensionSupport",
            dependencies: ["MedScaleKit"],
            resources: [
                .process("Resources")
            ]
        ),
        .target(
            name: "MedScaleShareExtension",
            dependencies: ["MedScaleExtensionSupport", "MedScaleKit"],
            path: "Sources/ShareExtension",
            resources: [
                .process("Resources")
            ]
        ),
        .target(
            name: "MedScaleActionExtension",
            dependencies: ["MedScaleExtensionSupport"],
            path: "Sources/ActionExtension",
            resources: [
                .process("Resources")
            ]
        ),
        // Test support only: no product exposes this target, so apps never link it.
        .target(
            name: "MedScalePrivacySweep",
            path: "Sources/MedScalePrivacySweep",
            resources: [
                .process("Resources")
            ]
        ),
        .testTarget(
            name: "MedScaleKitTests",
            dependencies: ["MedScaleKit", "MedScalePrivacySweep"]
        ),
        .testTarget(
            name: "ExtensionTests",
            dependencies: [
                "MedScaleKit",
                "MedScaleExtensionSupport",
                "MedScaleShareExtension",
                "MedScaleActionExtension",
                "MedScalePrivacySweep",
            ]
        ),
    ]
)
