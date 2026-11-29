package si.medscale.medscalekit

import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [26])
class ModulePlaceholderTest {
    @Test
    fun exposesPlaceholderVersion() {
        assertEquals("4.0.0", MedScaleKit.VERSION)
    }
}
