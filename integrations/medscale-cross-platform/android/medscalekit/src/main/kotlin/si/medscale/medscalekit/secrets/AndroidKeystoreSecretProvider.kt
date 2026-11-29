package si.medscale.medscalekit.secrets

import android.os.Build
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.StrongBoxUnavailableException
import android.security.keystore.UserNotAuthenticatedException
import java.security.InvalidAlgorithmParameterException
import java.security.UnrecoverableKeyException
import javax.crypto.AEADBadTagException

/**
 * [MedScaleSecretProvider] that keeps every key inside the Android Keystore.
 *
 * Each [MedScaleSecretReference] maps to aliases
 * `medscale.<purpose>.<label>.v<version>`, and version state is read back from
 * the Keystore alias list, so the provider writes nothing to preferences,
 * files, or caches. New keys are generated (or imported) non-exportable with
 * the explicit purposes, authentication, and StrongBox settings of the
 * requested [MedScaleSecretPolicy]. After creation the provider reads the
 * platform `KeyInfo` and deletes the new key instead of returning it when the
 * observed protection is weaker than the policy requires.
 *
 * Platform exceptions become value-free codes: a permanently invalidated key is
 * [MedScaleSecretFailure.INVALIDATED], missing or expired user authentication is
 * [MedScaleSecretFailure.LOCKED], an unavailable required feature is
 * [MedScaleSecretFailure.UNSUPPORTED], and anything else is
 * [MedScaleSecretFailure.PROVIDER_ERROR].
 *
 * @param keystore Key-store seam; inject a fake for host JVM tests.
 */
class AndroidKeystoreSecretProvider(
    private val keystore: MedScaleKeystore = AndroidKeystore(),
) : MedScaleSecretProvider {
    override fun get(
        reference: MedScaleSecretReference,
        version: Int?,
        policy: MedScaleSecretPolicy,
    ): MedScaleSecretResult<MedScaleSecretHandle> = guarded {
        val resolved = version ?: versions(reference).lastOrNull() ?: return missing()
        val alias = reference.alias(resolved)
        val info = keystore.keyInfo(alias) ?: return missing()
        val properties = propertiesOf(reference, resolved, info)
        if (!policy.isSatisfiedBy(properties)) {
            return MedScaleSecretResult.Failure(MedScaleSecretFailure.UNSUPPORTED)
        }
        val handle = KeystoreSecretHandle(keystore, alias, properties)
        handle.probe()
        MedScaleSecretResult.Success(handle)
    }

    @Synchronized
    override fun put(
        reference: MedScaleSecretReference,
        material: ByteArray,
        policy: MedScaleSecretPolicy,
    ): MedScaleSecretResult<MedScaleSecretCreated> {
        val algorithm = reference.purpose.algorithm
        require(
            material.size >= algorithm.minimumImportBytes &&
                (algorithm != MedScaleSecretAlgorithm.AES_256_GCM || material.size == 32),
        ) { "secret material length does not fit the reference purpose" }
        return create(reference, policy, material)
    }

    @Synchronized
    override fun rotate(
        reference: MedScaleSecretReference,
        policy: MedScaleSecretPolicy,
    ): MedScaleSecretResult<MedScaleSecretCreated> =
        create(reference, policy, material = null)

    @Synchronized
    override fun delete(
        reference: MedScaleSecretReference,
        version: Int?,
    ): MedScaleSecretResult<Unit> = guarded {
        val present = versions(reference)
        val targets = if (version == null) present else present.filter { it == version }
        if (targets.isEmpty()) return missing()
        targets.forEach { keystore.delete(reference.alias(it)) }
        MedScaleSecretResult.Success(Unit)
    }

    override fun describe(
        reference: MedScaleSecretReference,
    ): MedScaleSecretResult<List<MedScaleSecretProperties>> = guarded {
        val described = versions(reference).mapNotNull { version ->
            keystore.keyInfo(reference.alias(version))?.let {
                propertiesOf(reference, version, it)
            }
        }
        if (described.isEmpty()) missing() else MedScaleSecretResult.Success(described)
    }

    /** Generate ([material] `null`) or import the next version. */
    private fun create(
        reference: MedScaleSecretReference,
        policy: MedScaleSecretPolicy,
        material: ByteArray?,
    ): MedScaleSecretResult<MedScaleSecretCreated> {
        if (!platformCanHonor(policy)) {
            return MedScaleSecretResult.Failure(MedScaleSecretFailure.UNSUPPORTED)
        }
        var alias: String? = null
        return try {
            val version = (versions(reference).lastOrNull() ?: 0) + 1
            val newAlias = reference.alias(version)
            alias = newAlias
            val requestStrongBox = policy.strongBox != MedScaleStrongBoxMode.OFF &&
                keystore.apiLevel >= STRONGBOX_REQUEST_API
            var fallback = policy.strongBox == MedScaleStrongBoxMode.PREFERRED &&
                !requestStrongBox
            try {
                store(specFor(newAlias, reference, policy, requestStrongBox), material)
            } catch (error: Exception) {
                val canFallBack = policy.strongBox == MedScaleStrongBoxMode.PREFERRED &&
                    isStrongBoxUnavailable(error)
                if (!canFallBack) throw error
                keystore.delete(newAlias)
                store(specFor(newAlias, reference, policy, strongBox = false), material)
                fallback = true
            }
            val info = keystore.keyInfo(newAlias)
                ?: throw MedScaleSecretException(MedScaleSecretFailure.PROVIDER_ERROR)
            val properties = propertiesOf(reference, version, info)
            if (!policy.isSatisfiedBy(properties)) {
                keystore.delete(newAlias)
                alias = null
                return MedScaleSecretResult.Failure(MedScaleSecretFailure.UNSUPPORTED)
            }
            alias = null
            MedScaleSecretResult.Success(
                MedScaleSecretCreated(properties, requestStrongBox, fallback),
            )
        } catch (error: Exception) {
            alias?.let { runCatching { keystore.delete(it) } }
            MedScaleSecretResult.Failure(classifySecretFailure(error, creating = true))
        }
    }

    private fun store(spec: MedScaleKeystoreKeySpec, material: ByteArray?) {
        if (material == null) keystore.generate(spec) else keystore.import(spec, material)
    }

    private fun platformCanHonor(policy: MedScaleSecretPolicy): Boolean {
        val api = keystore.apiLevel
        if (policy.strongBox == MedScaleStrongBoxMode.REQUIRED && api < STRONGBOX_VERIFY_API) {
            return false
        }
        if (policy.unlockedDeviceRequired && api < STRONGBOX_REQUEST_API) return false
        val auth = policy.userAuthentication ?: return true
        val bothAuthenticators = auth.allowDeviceCredential && auth.allowStrongBiometric
        return api >= AUTH_TYPES_API || bothAuthenticators
    }

    private fun specFor(
        alias: String,
        reference: MedScaleSecretReference,
        policy: MedScaleSecretPolicy,
        strongBox: Boolean,
    ) = MedScaleKeystoreKeySpec(
        alias = alias,
        algorithm = reference.purpose.algorithm,
        strongBoxBacked = strongBox,
        userAuthentication = policy.userAuthentication,
        invalidatedByBiometricEnrollment = policy.invalidatedByBiometricEnrollment,
        unlockedDeviceRequired = policy.unlockedDeviceRequired,
    )

    private fun versions(reference: MedScaleSecretReference): List<Int> =
        keystore.aliases().mapNotNull(reference::versionOf).sorted()

    private fun propertiesOf(
        reference: MedScaleSecretReference,
        version: Int,
        info: MedScaleKeystoreKeyInfo,
    ) = MedScaleSecretProperties(
        reference = reference,
        version = version,
        origin = info.origin,
        securityLevel = info.securityLevel,
        userAuthenticationRequired = info.userAuthenticationRequired,
        userAuthenticationValiditySeconds = info.userAuthenticationValiditySeconds,
        userAuthenticationEnforcedBySecureHardware =
        info.userAuthenticationEnforcedBySecureHardware,
        invalidatedByBiometricEnrollment = info.invalidatedByBiometricEnrollment,
    )

    private fun <T> missing(): MedScaleSecretResult<T> =
        MedScaleSecretResult.Failure(MedScaleSecretFailure.MISSING)

    private companion object {
        const val STRONGBOX_REQUEST_API = 28
        const val AUTH_TYPES_API = 30
        const val STRONGBOX_VERIFY_API = 31
    }
}

private class KeystoreSecretHandle(
    private val keystore: MedScaleKeystore,
    private val alias: String,
    override val properties: MedScaleSecretProperties,
) : MedScaleSecretHandle {
    private val algorithm = properties.algorithm

    override fun mac(payload: ByteArray): MedScaleSecretResult<ByteArray> = guarded {
        if (algorithm != MedScaleSecretAlgorithm.HMAC_SHA256) return unsupported()
        MedScaleSecretResult.Success(keystore.mac(alias, payload))
    }

    override fun seal(
        plaintext: ByteArray,
        associatedData: ByteArray,
    ): MedScaleSecretResult<MedScaleSealedSecret> = guarded {
        if (algorithm != MedScaleSecretAlgorithm.AES_256_GCM) return unsupported()
        val sealed = keystore.encrypt(alias, plaintext, associatedData)
        MedScaleSecretResult.Success(MedScaleSealedSecret(properties.version, sealed))
    }

    override fun open(
        sealed: MedScaleSealedSecret,
        associatedData: ByteArray,
    ): MedScaleSecretResult<ByteArray> = guarded {
        if (algorithm != MedScaleSecretAlgorithm.AES_256_GCM) return unsupported()
        if (sealed.version != properties.version) {
            return MedScaleSecretResult.Failure(MedScaleSecretFailure.INTEGRITY_FAILED)
        }
        MedScaleSecretResult.Success(keystore.decrypt(alias, sealed.toByteArray(), associatedData))
    }

    /** Use the key once so lock and invalidation surface before real work. */
    fun probe() {
        when (algorithm) {
            MedScaleSecretAlgorithm.HMAC_SHA256 -> keystore.mac(alias, PROBE)
            MedScaleSecretAlgorithm.AES_256_GCM -> keystore.encrypt(alias, ByteArray(0), PROBE)
        }
    }

    override fun toString(): String {
        val purpose = properties.reference.purpose
        return "MedScaleSecretHandle(purpose=$purpose, version=${properties.version})"
    }

    private fun <T> unsupported(): MedScaleSecretResult<T> =
        MedScaleSecretResult.Failure(MedScaleSecretFailure.UNSUPPORTED)

    private companion object {
        val PROBE = "medscale:secret-probe:v1".toByteArray(Charsets.UTF_8)
    }
}

private inline fun <T> guarded(block: () -> MedScaleSecretResult<T>): MedScaleSecretResult<T> =
    try {
        block()
    } catch (error: Exception) {
        MedScaleSecretResult.Failure(classifySecretFailure(error, creating = false))
    }

/**
 * Map a Keystore or JCA exception, including wrapped causes, to a reason code.
 *
 * The exception message is never inspected or kept.
 */
internal fun classifySecretFailure(error: Throwable, creating: Boolean): MedScaleSecretFailure {
    var current: Throwable? = error
    var depth = 0
    while (current != null && depth < MAX_CAUSE_DEPTH) {
        platformFailure(current)?.let { return it }
        current = current.cause
        depth += 1
    }
    val unsupportedRequest = error is InvalidAlgorithmParameterException ||
        error is IllegalStateException ||
        error.cause is InvalidAlgorithmParameterException
    return if (creating && unsupportedRequest) {
        MedScaleSecretFailure.UNSUPPORTED
    } else {
        MedScaleSecretFailure.PROVIDER_ERROR
    }
}

private fun platformFailure(error: Throwable): MedScaleSecretFailure? {
    val sdk = Build.VERSION.SDK_INT
    return when {
        error is MedScaleSecretException -> error.failure
        error is KeyPermanentlyInvalidatedException -> MedScaleSecretFailure.INVALIDATED
        error is UnrecoverableKeyException -> MedScaleSecretFailure.INVALIDATED
        error is UserNotAuthenticatedException -> MedScaleSecretFailure.LOCKED
        error is AEADBadTagException -> MedScaleSecretFailure.INTEGRITY_FAILED
        sdk >= 28 && error is StrongBoxUnavailableException -> MedScaleSecretFailure.UNSUPPORTED
        sdk >= 33 && error is android.security.KeyStoreException -> when {
            error.requiresUserAuthentication() -> MedScaleSecretFailure.LOCKED
            error.numericErrorCode ==
                android.security.KeyStoreException.ERROR_KEY_DOES_NOT_EXIST ->
                MedScaleSecretFailure.MISSING
            else -> null
        }
        else -> null
    }
}

private fun isStrongBoxUnavailable(error: Throwable): Boolean {
    if (Build.VERSION.SDK_INT < 28) return false
    var current: Throwable? = error
    var depth = 0
    while (current != null && depth < MAX_CAUSE_DEPTH) {
        if (current is StrongBoxUnavailableException) return true
        current = current.cause
        depth += 1
    }
    return false
}

private const val MAX_CAUSE_DEPTH = 6
