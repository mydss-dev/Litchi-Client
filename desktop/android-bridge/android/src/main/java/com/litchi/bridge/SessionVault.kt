package com.litchi.bridge

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Per-installation AES-GCM in Android Keystore; no plaintext on disk or backups. */
internal class SessionVault(context: Context) {
    private val file = AtomicFile(File(context.noBackupFilesDir, "litchi-session.gcm"))
    private val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    private val alias = "litchi.session.v1"
    private val maxBytes = 16 * 1024

    @Synchronized fun save(value: String) {
        val bytes = value.toByteArray(Charsets.UTF_8)
        require(bytes.isNotEmpty() && bytes.size <= maxBytes)
        val key = key(create = true)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key)
        check(cipher.iv.size == 12)
        val out = file.startWrite()
        try {
            out.write(cipher.iv)
            out.write(cipher.doFinal(bytes))
            file.finishWrite(out)
        } catch (e: Exception) {
            file.failWrite(out)
            throw e
        } finally {
            bytes.fill(0)
        }
    }

    @Synchronized fun load(): String? {
        if (!file.baseFile.exists() && !File(file.baseFile.path + ".bak").exists()) return null
        val record = file.openRead().use { input ->
            val buffer = ByteArray(maxBytes + 29)
            var size = 0
            while (size < buffer.size) {
                val n = input.read(buffer, size, buffer.size - size)
                if (n < 0) break
                size += n
            }
            buffer.copyOf(size)
        }
        require(record.size in 28..maxBytes + 28)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(create = false), GCMParameterSpec(128, record, 0, 12))
        val bytes = cipher.doFinal(record, 12, record.size - 12)
        return try { bytes.toString(Charsets.UTF_8) } finally { bytes.fill(0) }
    }

    @Synchronized fun clear() {
        file.delete()
        if (store.containsAlias(alias)) store.deleteEntry(alias)
        check(!file.baseFile.exists())
    }

    private fun key(create: Boolean): SecretKey {
        (store.getKey(alias, null) as? SecretKey)?.let { return it }
        check(create) { "Saved session key unavailable" }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
            init(KeyGenParameterSpec.Builder(alias,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build())
        }.generateKey()
    }
}
