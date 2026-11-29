#if canImport(MLX) && !os(watchOS) && !os(visionOS)
    import Foundation
    import XCTest

    @testable import MedScaleKit

    /// Skips an MLX-dependent test wherever the production gate refuses MLX,
    /// so the iOS Simulator lane reports it as skipped instead of aborting in
    /// mlx-swift's Metal library lookup.
    func skipUnlessMLXCanRun() throws {
        try XCTSkipUnless(
            MedScaleMLXRuntimeSupport.isSupported,
            "MLX cannot run on the iOS Simulator or an Intel Mac; run this test on Apple silicon macOS or a physical device."
        )
    }

    /// Proves every MLX entry point refuses with the typed, value-free
    /// unsupported error before it reads model files, downloads assets or
    /// reaches MLX.
    ///
    /// Each check runs twice: once under the simulated-Simulator seam, which
    /// works on any host, and once without it. On a supported host the
    /// unflagged call is a negative control that must fail for a different
    /// reason; on the iOS Simulator lane it exercises the real guard.
    final class MLXSimulatorBoundaryTests: XCTestCase {
        private static let fixtureName = "simulator-boundary-fixture"

        func testSupportRequiresAppleSiliconOutsideAnySimulator() {
            XCTAssertTrue(MedScaleMLXRuntimeSupport.supportsMLX(isSimulator: false, isAppleSilicon: true))
            XCTAssertFalse(MedScaleMLXRuntimeSupport.supportsMLX(isSimulator: true, isAppleSilicon: true))
            XCTAssertFalse(MedScaleMLXRuntimeSupport.supportsMLX(isSimulator: false, isAppleSilicon: false))
            XCTAssertFalse(MedScaleMLXRuntimeSupport.supportsMLX(isSimulator: true, isAppleSilicon: false))
        }

        func testBuildEnvironmentMatchesCompiledTarget() {
            #if targetEnvironment(simulator)
                XCTAssertFalse(MedScaleMLXRuntimeSupport.isSupported)
            #elseif arch(arm64) || arch(arm64e)
                XCTAssertTrue(MedScaleMLXRuntimeSupport.isSupported)
            #else
                XCTAssertFalse(MedScaleMLXRuntimeSupport.isSupported)
            #endif
            XCTAssertEqual(
                MLXTokenClassificationPipeline.isRuntimeSupported,
                MedScaleMLXRuntimeSupport.isSupported
            )
        }

        func testSimulatedSimulatorOnlyWithdrawsSupportInsideItsScope() throws {
            let outside = MedScaleMLXRuntimeSupport.isSupported
            try MedScaleMLXRuntimeSupport.$simulatesSimulator.withValue(true) {
                XCTAssertFalse(MedScaleMLXRuntimeSupport.isSupported)
                XCTAssertFalse(MLXTokenClassificationPipeline.isRuntimeSupported)
                XCTAssertThrowsError(try MedScaleMLXRuntimeSupport.requireSupported()) { error in
                    XCTAssertEqual(error as? MedScaleMLXRuntimeError, .unsupportedPlatform)
                }
            }
            MedScaleMLXRuntimeSupport.$simulatesSimulator.withValue(false) {
                XCTAssertEqual(MedScaleMLXRuntimeSupport.isSupported, outside)
            }
            XCTAssertEqual(MedScaleMLXRuntimeSupport.isSupported, outside)
        }

        func testUnsupportedErrorIsValueFree() {
            let error: Error = MedScaleMLXRuntimeError.unsupportedPlatform
            let directory = missingModelDirectory()
            let renderings = [
                error.localizedDescription,
                String(describing: error),
                String(reflecting: error),
                (error as NSError).description,
            ]
            for rendering in renderings {
                XCTAssertFalse(rendering.contains(directory.path))
                XCTAssertFalse(rendering.contains(Self.fixtureName))
                XCTAssertFalse(rendering.contains(NSHomeDirectory()))
            }
            XCTAssertEqual(
                error.localizedDescription,
                "Swift MLX inference requires Apple Silicon macOS or a real iPhone/iPad device."
            )
        }

        func testTokenClassificationPipelineRefusesBeforeReadingTheArtifact() throws {
            let directory = missingModelDirectory()
            assertRefused { _ = try MLXTokenClassificationPipeline(modelDirectoryURL: directory) }
            assertUnflagged {
                _ = try MLXTokenClassificationPipeline(modelDirectoryURL: directory)
            } otherwise: { error in
                XCTAssertNotEqual(error as? MedScaleMLXRuntimeError, .unsupportedPlatform)
            }
        }

        func testRuntimeMemoryCacheClearIsANoOpWhereMLXCannotRun() throws {
            #if canImport(Tokenizers)
                // Under the seam this must return without reaching the MLX
                // allocator. On the iOS Simulator the unflagged call would
                // abort the test process if the guard were missing.
                MedScaleMLXRuntimeSupport.$simulatesSimulator.withValue(true) {
                    MedScale.clearRuntimeMemoryCache()
                }
                if !MedScaleMLXRuntimeSupport.isSupported {
                    MedScale.clearRuntimeMemoryCache()
                }
            #else
                throw XCTSkip("MedScale requires swift-transformers on this platform.")
            #endif
        }

        #if canImport(Tokenizers)
            func testMedScaleMLXBackendRefusesBeforeReadingTheArtifact() throws {
                let directory = missingModelDirectory()
                assertRefused { _ = try MedScale(backend: .mlx(modelDirectoryURL: directory)) }
                assertUnflagged {
                    _ = try MedScale(backend: .mlx(modelDirectoryURL: directory))
                } otherwise: { error in
                    XCTAssertNotEqual(error as? MedScaleMLXRuntimeError, .unsupportedPlatform)
                }
            }

            func testZeroShotRuntimesRefuseBeforeReadingTheArtifact() throws {
                let directory = missingModelDirectory()
                assertRefused { _ = try MedScaleZeroShotNER(modelDirectoryURL: directory) }
                assertRefused { _ = try MedScaleZeroShotClassifier(modelDirectoryURL: directory) }
                assertRefused { _ = try MedScaleRelationExtractor(modelDirectoryURL: directory) }
                assertUnflagged {
                    _ = try MedScaleZeroShotNER(modelDirectoryURL: directory)
                } otherwise: { error in
                    XCTAssertNotEqual(error as? MedScaleMLXRuntimeError, .unsupportedPlatform)
                }
            }
        #endif

        #if canImport(MLXLMCommon) && canImport(MLXLLM) && canImport(MLXNN) && canImport(Tokenizers)
            func testMapleRefusesBeforeReadingTheModelDirectory() async throws {
                let directory = missingModelDirectory()
                await assertRefused { _ = try await MedScaleMaple(modelDirectoryURL: directory) }
                await assertUnflagged {
                    _ = try await MedScaleMaple(modelDirectoryURL: directory)
                } otherwise: { error in
                    guard case .missingFiles? = error as? MedScaleMapleRuntimeError else {
                        return XCTFail("Expected the missing-file check, got \(type(of: error))")
                    }
                }
            }
        #endif

        #if canImport(MLXLMCommon) && canImport(Tokenizers)
            func testCompassLocalLoadRefusesBeforeReadingTheModelDirectory() async throws {
                let directory = missingModelDirectory()
                await assertRefused {
                    _ = try await MedScaleVisionLanguageModel.load(modelDirectory: directory)
                }
                await assertUnflagged {
                    _ = try await MedScaleVisionLanguageModel.load(modelDirectory: directory)
                } otherwise: { error in
                    XCTAssertNotEqual(error as? MedScaleMLXRuntimeError, .unsupportedPlatform)
                }
            }

            func testCompassHubLoadRefusesBeforeAnyDownload() async throws {
                RefusingURLProtocol.reset()
                XCTAssertTrue(URLProtocol.registerClass(RefusingURLProtocol.self))
                defer { URLProtocol.unregisterClass(RefusingURLProtocol.self) }
                let progress = ProgressCounter()
                let modelID = "MedScale/\(Self.fixtureName)"

                await assertRefused {
                    _ = try await MedScaleVisionLanguageModel.load(
                        modelID: modelID,
                        progressHandler: { _ in progress.increment() }
                    )
                }
                if !MedScaleMLXRuntimeSupport.isSupported {
                    // The real Simulator guard, without the seam. A supported
                    // host would start a Hub download here, so it stops at the
                    // simulated check above.
                    await assertRefused(simulated: false) {
                        _ = try await MedScaleVisionLanguageModel.load(
                            modelID: modelID,
                            progressHandler: { _ in progress.increment() }
                        )
                    }
                }

                XCTAssertEqual(RefusingURLProtocol.startedRequests, 0)
                XCTAssertEqual(progress.value, 0)
            }
        #endif

        // MARK: - Helpers

        private func missingModelDirectory() -> URL {
            FileManager.default.temporaryDirectory.appending(
                path: "\(Self.fixtureName)-\(UUID().uuidString)",
                directoryHint: .isDirectory
            )
        }

        private func assertRefused(
            simulated: Bool = true,
            file: StaticString = #filePath,
            line: UInt = #line,
            _ body: () throws -> Void
        ) {
            MedScaleMLXRuntimeSupport.$simulatesSimulator.withValue(simulated) {
                do {
                    try body()
                    XCTFail("Expected the unsupported-platform refusal", file: file, line: line)
                } catch {
                    assertUnsupported(error, file: file, line: line)
                }
            }
        }

        private func assertRefused(
            simulated: Bool = true,
            file: StaticString = #filePath,
            line: UInt = #line,
            _ body: () async throws -> Void
        ) async {
            await MedScaleMLXRuntimeSupport.$simulatesSimulator.withValue(simulated) {
                do {
                    try await body()
                    XCTFail("Expected the unsupported-platform refusal", file: file, line: line)
                } catch {
                    assertUnsupported(error, file: file, line: line)
                }
            }
        }

        /// Runs `body` without the seam. Where MLX is supported it must fail
        /// for the reason `otherwise` checks; elsewhere the real guard must
        /// refuse it.
        private func assertUnflagged(
            file: StaticString = #filePath,
            line: UInt = #line,
            _ body: () throws -> Void,
            otherwise: (Error) -> Void
        ) {
            guard MedScaleMLXRuntimeSupport.isSupported else {
                return assertRefused(simulated: false, file: file, line: line, body)
            }
            do {
                try body()
                XCTFail("A missing model directory must not load", file: file, line: line)
            } catch {
                otherwise(error)
            }
        }

        private func assertUnflagged(
            file: StaticString = #filePath,
            line: UInt = #line,
            _ body: () async throws -> Void,
            otherwise: (Error) -> Void
        ) async {
            guard MedScaleMLXRuntimeSupport.isSupported else {
                return await assertRefused(simulated: false, file: file, line: line, body)
            }
            do {
                try await body()
                XCTFail("A missing model directory must not load", file: file, line: line)
            } catch {
                otherwise(error)
            }
        }

        private func assertUnsupported(
            _ error: Error,
            file: StaticString,
            line: UInt
        ) {
            XCTAssertEqual(
                error as? MedScaleMLXRuntimeError,
                .unsupportedPlatform,
                "Unexpected \(type(of: error))",
                file: file,
                line: line
            )
            XCTAssertFalse(
                error.localizedDescription.contains(Self.fixtureName),
                file: file,
                line: line
            )
        }
    }

    /// Fails and counts every request that reaches the shared URL session.
    private final class RefusingURLProtocol: URLProtocol {
        private static let lock = NSLock()
        nonisolated(unsafe) private static var started = 0

        static var startedRequests: Int {
            lock.lock()
            defer { lock.unlock() }
            return started
        }

        static func reset() {
            lock.lock()
            defer { lock.unlock() }
            started = 0
        }

        override class func canInit(with request: URLRequest) -> Bool { true }
        override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

        override func startLoading() {
            Self.lock.lock()
            Self.started += 1
            Self.lock.unlock()
            client?.urlProtocol(self, didFailWithError: URLError(.notConnectedToInternet))
        }

        override func stopLoading() {}
    }

    private final class ProgressCounter: @unchecked Sendable {
        private let lock = NSLock()
        private var count = 0

        var value: Int {
            lock.lock()
            defer { lock.unlock() }
            return count
        }

        func increment() {
            lock.lock()
            count += 1
            lock.unlock()
        }
    }
#endif
