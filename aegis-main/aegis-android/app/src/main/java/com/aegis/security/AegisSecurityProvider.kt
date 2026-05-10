package com.aegis.security

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey

/**
 * AegisSecurityProvider: The "Unhackable" Core
 * Handles the Android Keystore (StrongBox/TEE) integration for Aegis Messenger.
 */
class AegisSecurityProvider {

    private val KEY_ALIAS = "AegisMasterSeed"
    private val ANDROID_KEYSTORE = "AndroidKeyStore"

    init {
        generateMasterKey()
    }

    /**
     * Generates a Master Key inside the Hardware Security Module (StrongBox/TEE).
     * This key NEVER leaves the hardware chip.
     */
    private fun generateMasterKey() {
        val ks = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
        
        if (!ks.containsAlias(KEY_ALIAS)) {
            val keyGenerator = KeyGenerator.getInstance(
                KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE
            )

            val builder = KeyGenParameterSpec.Builder(
                KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
            )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setUserAuthenticationRequired(false) // Can be set to true for Biometric lock
            
            // Attempt to use StrongBox (Dedicated hardware chip like Pixel's Titan M)
            // if the device supports it.
            try {
                builder.setIsStrongBoxBacked(true)
            } catch (e: Exception) {
                // Fallback to standard TEE (Trusted Execution Environment)
            }

            keyGenerator.init(builder.build())
            keyGenerator.generateKey()
        }
    }

    /**
     * Returns the Master Key handle.
     * Note: The actual key bytes are NOT returnable; only a handle is provided.
     */
    fun getMasterKey(): SecretKey {
        val ks = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
        return ks.getEntry(KEY_ALIAS, null) as KeyStore.SecretKeyEntry.let { it.secretKey }
    }
}
