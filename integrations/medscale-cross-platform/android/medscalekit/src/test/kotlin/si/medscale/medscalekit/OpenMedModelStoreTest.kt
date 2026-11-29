// Exercises the deprecated MLX-named members on purpose.
@file:Suppress("DEPRECATION")

package si.medscale.medscalekit

import si.medscale.medscalekit.artifact.ArtifactAcquisitionRequest
import si.medscale.medscalekit.artifact.ArtifactAcquisitionResult
import si.medscale.medscalekit.artifact.ArtifactBackendCapability
import si.medscale.medscalekit.artifact.ArtifactCacheState
import si.medscale.medscalekit.artifact.ArtifactFormat
import si.medscale.medscalekit.artifact.ArtifactNetworkConsent
import si.medscale.medscalekit.artifact.ArtifactRef
import si.medscale.medscalekit.artifact.ArtifactRuntime
import si.medscale.medscalekit.artifact.HuggingFaceFixtureServer
import java.io.File
import java.nio.file.Files
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertIs
import kotlin.test.assertNotNull
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class MedScaleModelStoreTest {
    @get:Rule
    val temporaryFolder = TemporaryFolder()

    @Test
    fun formatAwareStoreAcquiresInsteadOfThrowing() = runBlocking<Unit> {
        val cacheDirectory = temporaryFolder.newFolder("store")
        val repoId = "OpenMed/store-synthetic-onnx"
        HuggingFaceFixtureServer(
            repoId,
            mapOf(
                "model.onnx" to HuggingFaceFixtureServer.syntheticOnnx(4096),
                "config.json" to """{"synthetic":true}""".toByteArray(),
            ),
        ).use { server ->
            val ref = ArtifactRef(
                repoId = repoId,
                format = ArtifactFormat.ONNX,
                runtime = ArtifactRuntime.ONNX_RUNTIME,
                digest = server.digest(),
                revision = HuggingFaceFixtureServer.REVISION_SHA,
            )
            val request = ArtifactAcquisitionRequest(
                ref,
                ArtifactBackendCapability.onnxRuntime(),
                ArtifactNetworkConsent.GRANTED,
            )
            assertEquals(
                ArtifactCacheState.MISSING,
                MedScaleModelStore.artifactCacheState(ref, cacheDirectory),
            )

            val result = MedScaleModelStore.acquireArtifact(request, cacheDirectory, server.client())

            assertIs<ArtifactAcquisitionResult.Downloaded>(result)
            assertEquals(
                ArtifactCacheState.READY,
                MedScaleModelStore.artifactCacheState(ref, cacheDirectory),
            )
            assertEquals(
                result.artifact.directory,
                assertNotNull(MedScaleModelStore.cachedArtifact(ref, cacheDirectory)).directory,
            )
        }
    }

    @Test
    fun mlxDownloadStaysUnsupportedWithAValueFreeMessage() {
        val cacheDirectory = temporaryFolder.newFolder("mlx")

        val error = assertFailsWith<UnsupportedOperationException> {
            MedScaleModelStore.downloadMLXModel("OpenMed/tiny-mlx", "main", cacheDirectory)
        }

        assertTrue(error.message.orEmpty().contains("acquireArtifact"))
        assertFalse(error.message.orEmpty().contains(cacheDirectory.path))
    }

    @Test
    fun legacyReadyMarkerRemainsSourceCompatible() {
        val cacheDirectory = temporaryFolder.newFolder("legacy")
        val directory =
            MedScaleModelStore.cachedMLXModelDirectory("OpenMed/tiny", "main", cacheDirectory)
        directory.mkdirs()
        File(directory, ".medscale-artifact-ready").writeText("")

        assertEquals(
            directory,
            MedScaleModelStore.downloadMLXModel("OpenMed/tiny", "main", cacheDirectory),
        )
        assertTrue(MedScaleModelStore.isMLXModelCached("OpenMed/tiny", "main", cacheDirectory))
    }

    @Test
    fun scaffoldDirectoriesStayInsideTheCacheRoot() {
        val cacheDirectory = temporaryFolder.newFolder("contained")
        val root = cacheDirectory.canonicalPath + File.separator

        val unsafe = listOf(".." to "..", "." to ".", "../../etc" to "../..", "" to "")
        unsafe.forEach { (repo, revision) ->
            val directory =
                MedScaleModelStore.cachedMLXModelDirectory(repo, revision, cacheDirectory)
            assertTrue(directory.canonicalPath.startsWith(root))
        }
    }

    @Test
    fun symlinkedScaffoldDirectoriesAreRejectedAndNeverReady() {
        val cacheDirectory = temporaryFolder.newFolder("symlinked")
        val outside = temporaryFolder.newFolder("outside")
        File(outside, "main").mkdirs()
        File(outside, "main/.medscale-artifact-ready").writeText("")
        Files.createSymbolicLink(File(cacheDirectory, "MedScale_linked").toPath(), outside.toPath())

        val error = assertFailsWith<IllegalArgumentException> {
            MedScaleModelStore.cachedMLXModelDirectory("OpenMed/linked", "main", cacheDirectory)
        }

        assertFalse(error.message.orEmpty().contains(outside.path))
        assertEquals(
            MedScaleMLXModelCacheState.missing,
            MedScaleModelStore.mlxModelCacheState("OpenMed/linked", "main", cacheDirectory),
        )
        assertFalse(MedScaleModelStore.isMLXModelCached("OpenMed/linked", "main", cacheDirectory))
    }

    @Test
    fun mlxNamedMembersAreDeprecated() {
        val deprecatedMembers = MedScaleModelStore::class.java.declaredMethods
            .filter { it.name.contains("MLX", ignoreCase = true) }
            .filter { !it.name.endsWith("\$default") }

        assertEquals(
            setOf(
                "downloadMLXModel",
                "cachedMLXModelDirectory",
                "isMLXModelCached",
                "mlxModelCacheState",
            ),
            deprecatedMembers.map { it.name }.toSet(),
        )
        assertTrue(deprecatedMembers.all { it.isAnnotationPresent(Deprecated::class.java) })
        assertTrue(
            MedScaleMLXModelCacheState::class.java.isAnnotationPresent(Deprecated::class.java),
        )
    }
}
