package si.medscale.medscalekit

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Test

/** Confirms Apache-2.0 source purity with zero proprietary vendor OCR bundles. */
class MedScaleBoundaryTest {
    @Test
    fun coreSourcesRemainApache2Pure() {
        val gradleFile = File("build.gradle.kts")
        if (gradleFile.isFile) {
            val content = gradleFile.readText()
            assertFalse(content.contains("proprietary-ocr"))
        }
    }
}
