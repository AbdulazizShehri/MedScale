package si.medscale.medscalekit.secrets

import android.security.keystore.KeyProperties
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [33])
class AndroidKeystoreSpecTest {
    private val keystore = AndroidKeystore(apiLevel = 33)

    @Test
    fun hmacGenerationSpecIsExplicitAndCarriesNoOptionalProtection() {
        val spec = keystore.keyGenParameterSpec(spec(MedScaleSecretAlgorithm.HMAC_SHA256))

        assertEquals(ALIAS, spec.keystoreAlias)
        assertEquals(KeyProperties.PURPOSE_SIGN or KeyProperties.PURPOSE_VERIFY, spec.purposes)
        assertArrayEquals(arrayOf(KeyProperties.DIGEST_SHA256), spec.digests)
        assertFalse(spec.isUserAuthenticationRequired)
        assertFalse(spec.isStrongBoxBacked)
        assertFalse(spec.isUnlockedDeviceRequired)
    }

    @Test
    fun aesGenerationSpecUsesRandomizedGcmWithoutPadding() {
        val spec = keystore.keyGenParameterSpec(spec(MedScaleSecretAlgorithm.AES_256_GCM))

        assertEquals(KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT, spec.purposes)
        assertEquals(256, spec.keySize)
        assertArrayEquals(arrayOf(KeyProperties.BLOCK_MODE_GCM), spec.blockModes)
        assertArrayEquals(arrayOf(KeyProperties.ENCRYPTION_PADDING_NONE), spec.encryptionPaddings)
        assertTrue(spec.isRandomizedEncryptionRequired)
    }

    @Test
    fun authenticationStrongBoxAndUnlockRequestsAreApplied() {
        val spec = keystore.keyGenParameterSpec(
            spec(
                MedScaleSecretAlgorithm.HMAC_SHA256,
                strongBox = true,
                auth = MedScaleUserAuthentication(30, allowStrongBiometric = false),
                unlocked = true,
            ),
        )

        assertTrue(spec.isUserAuthenticationRequired)
        assertEquals(30, spec.userAuthenticationValidityDurationSeconds)
        assertEquals(KeyProperties.AUTH_DEVICE_CREDENTIAL, spec.userAuthenticationType)
        assertTrue(spec.isInvalidatedByBiometricEnrollment)
        assertTrue(spec.isStrongBoxBacked)
        assertTrue(spec.isUnlockedDeviceRequired)
    }

    @Test
    fun importProtectionMirrorsTheGenerationSpec() {
        val hmac = keystore.keyProtection(
            spec(
                MedScaleSecretAlgorithm.HMAC_SHA256,
                auth = MedScaleUserAuthentication(45),
                unlocked = true,
            ),
        )
        val aes = keystore.keyProtection(spec(MedScaleSecretAlgorithm.AES_256_GCM))

        assertEquals(KeyProperties.PURPOSE_SIGN or KeyProperties.PURPOSE_VERIFY, hmac.purposes)
        assertArrayEquals(arrayOf(KeyProperties.DIGEST_SHA256), hmac.digests)
        assertTrue(hmac.isUserAuthenticationRequired)
        assertEquals(45, hmac.userAuthenticationValidityDurationSeconds)
        assertEquals(
            KeyProperties.AUTH_DEVICE_CREDENTIAL or KeyProperties.AUTH_BIOMETRIC_STRONG,
            hmac.userAuthenticationType,
        )
        assertTrue(hmac.isUnlockedDeviceRequired)
        assertEquals(KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT, aes.purposes)
        assertArrayEquals(arrayOf(KeyProperties.BLOCK_MODE_GCM), aes.blockModes)
        assertTrue(aes.isRandomizedEncryptionRequired)
        assertFalse(aes.isUserAuthenticationRequired)
    }

    @Test
    fun platformSecurityLevelAndOriginCodesMapToReportedProperties() {
        assertEquals(
            MedScaleSecurityLevel.STRONGBOX,
            securityLevelFromCode(KeyProperties.SECURITY_LEVEL_STRONGBOX),
        )
        assertEquals(
            MedScaleSecurityLevel.TRUSTED_ENVIRONMENT,
            securityLevelFromCode(KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT),
        )
        assertEquals(
            MedScaleSecurityLevel.SECURE_HARDWARE,
            securityLevelFromCode(KeyProperties.SECURITY_LEVEL_UNKNOWN_SECURE),
        )
        assertEquals(
            MedScaleSecurityLevel.SOFTWARE,
            securityLevelFromCode(KeyProperties.SECURITY_LEVEL_SOFTWARE),
        )
        assertEquals(
            MedScaleSecurityLevel.UNKNOWN,
            securityLevelFromCode(KeyProperties.SECURITY_LEVEL_UNKNOWN),
        )
        assertEquals(MedScaleSecurityLevel.SECURE_HARDWARE, securityLevelFromHardwareFlag(true))
        assertEquals(MedScaleSecurityLevel.SOFTWARE, securityLevelFromHardwareFlag(false))
        assertEquals(MedScaleSecretOrigin.GENERATED, originFromCode(KeyProperties.ORIGIN_GENERATED))
        assertEquals(MedScaleSecretOrigin.IMPORTED, originFromCode(KeyProperties.ORIGIN_IMPORTED))
        assertEquals(
            MedScaleSecretOrigin.IMPORTED,
            originFromCode(KeyProperties.ORIGIN_SECURELY_IMPORTED),
        )
        assertEquals(MedScaleSecretOrigin.UNKNOWN, originFromCode(KeyProperties.ORIGIN_UNKNOWN))
    }

    companion object {
        const val ALIAS = "medscale.deid-hash.default.v1"

        fun spec(
            algorithm: MedScaleSecretAlgorithm,
            strongBox: Boolean = false,
            auth: MedScaleUserAuthentication? = null,
            unlocked: Boolean = false,
        ) = MedScaleKeystoreKeySpec(
            alias = ALIAS,
            algorithm = algorithm,
            strongBoxBacked = strongBox,
            userAuthentication = auth,
            invalidatedByBiometricEnrollment = true,
            unlockedDeviceRequired = unlocked,
        )
    }
}

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [26])
class AndroidKeystoreLegacySpecTest {
    @Test
    fun preApi30AuthenticationUsesTheValidityDuration() {
        val spec = AndroidKeystore(apiLevel = 26).keyGenParameterSpec(
            AndroidKeystoreSpecTest.spec(
                MedScaleSecretAlgorithm.HMAC_SHA256,
                auth = MedScaleUserAuthentication(45),
            ),
        )

        assertTrue(spec.isUserAuthenticationRequired)
        assertEquals(45, spec.userAuthenticationValidityDurationSeconds)
        assertTrue(spec.isInvalidatedByBiometricEnrollment)
    }
}
