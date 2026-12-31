package com.litchi.bridge

import android.content.Context
import io.nekohasekai.libbox.CommandServer
import io.nekohasekai.libbox.CommandServerHandler
import io.nekohasekai.libbox.Libbox
import io.nekohasekai.libbox.OverrideOptions
import io.nekohasekai.libbox.SetupOptions
import io.nekohasekai.libbox.SystemProxyStatus

/** libbox is owned only by the native VPN service's serial worker. */
internal object AndroidSingBoxEngine : CommandServerHandler {
    private var initialized = false
    private var platform: AndroidSingBoxPlatform? = null
    private var server: CommandServer? = null
    private var serviceClosed = false
    @Volatile private var service: LitchiVpnService? = null

    @Synchronized
    fun start(context: Context, owner: LitchiVpnService?, config: String) {
        check(server == null) { "Core is already active" }
        val app = context.applicationContext
        if (!initialized) {
            Libbox.setup(SetupOptions().apply {
                basePath = app.filesDir.absolutePath
                workingPath = app.filesDir.absolutePath
                tempPath = app.cacheDir.absolutePath
                fixAndroidStack = true
                commandServerListenPort = 0
                commandServerSecret = java.util.UUID.randomUUID().toString() + java.util.UUID.randomUUID().toString()
                logMaxLines = 100
                debug = false
            })
            initialized = true
        }
        val adapter = AndroidSingBoxPlatform(app)
        adapter.attachVpn(owner, allowCoreOnly = owner == null)
        platform = adapter
        service = owner
        try {
            val candidate = CommandServer(this, adapter)
            server = candidate
            serviceClosed = false
            candidate.start()
            candidate.startOrReloadService(config, OverrideOptions())
        } catch (e: Exception) {
            stop()
            throw e
        }
    }

    @Synchronized
    fun stop() {
        // Close the core's duplicate first. Service owns and closes its original
        // ParcelFileDescriptor after this function finishes.
        val old = server
        if (old != null) {
            // A failed close retains the exact owner; retry the unfinished
            // stage rather than opening a second core.
            if (!serviceClosed) {
                old.closeService()
                serviceClosed = true
            }
            old.close()
            server = null
        }
        platform?.attachVpn(null)
        platform = null
        service = null
        serviceClosed = false
    }

    override fun serviceStop() { service?.requestStopFromEngine() }
    // Config is supplied by the trusted Rust profile builder, not a command socket.
    override fun serviceReload() = Unit
    override fun getSystemProxyStatus() = SystemProxyStatus().apply {
        available = false
        enabled = false
    }
    override fun setSystemProxyEnabled(enabled: Boolean) = Unit
    override fun writeDebugMessage(message: String) = Unit // may contain node credentials
}
