// The MLX-named store members stay present (deprecated) for source compatibility.
@file:Suppress("DEPRECATION")

package si.medscale.medscalekit.parity

import si.medscale.medscalekit.EntityPrediction
import si.medscale.medscalekit.MedScale
import si.medscale.medscalekit.MedScaleMLXModelCacheState
import si.medscale.medscalekit.MedScaleModelStore
import org.junit.Assert.assertTrue
import org.junit.Test

class ApiParityTest {
    @Test
    fun openMedExposesSwiftParityMethods() {
        val methods = MedScale::class.java.methods.map { it.name }.toSet()

        assertTrue(methods.contains("analyzeText"))
        assertTrue(methods.contains("extractPII"))
        assertTrue(methods.contains("extractPIIChunked"))
    }

    @Test
    fun entityPredictionExposesSwiftParityFields() {
        val fields = EntityPrediction::class.java.declaredFields.map { it.name }.toSet()

        assertTrue(fields.contains("label"))
        assertTrue(fields.contains("text"))
        assertTrue(fields.contains("confidence"))
        assertTrue(fields.contains("start"))
        assertTrue(fields.contains("end"))
    }

    @Test
    fun modelStoreExposesSwiftParityMethods() {
        val methods = MedScaleModelStore::class.java.methods.map { it.name }.toSet()

        assertTrue(methods.contains("downloadMLXModel"))
        assertTrue(methods.contains("cachedMLXModelDirectory"))
        assertTrue(methods.contains("isMLXModelCached"))
        assertTrue(methods.contains("mlxModelCacheState"))
    }

    @Test
    fun modelCacheStateExposesSwiftParityCases() {
        val states = MedScaleMLXModelCacheState.values().map { it.name }.toSet()

        assertTrue(states.contains("missing"))
        assertTrue(states.contains("partial"))
        assertTrue(states.contains("ready"))
    }
}
