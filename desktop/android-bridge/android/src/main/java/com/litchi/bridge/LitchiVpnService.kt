package com.litchi.bridge

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.VpnService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor
import io.nekohasekai.libbox.TunOptions
import java.util.concurrent.Executors

class LitchiVpnService : VpnService() {
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var tunEstablished = false
    // libbox service.go duplicates the fd; this service owns the original.
    private var tunDescriptor: ParcelFileDescriptor? = null
    @Volatile private var ending = false
    private val worker = Executors.newSingleThreadExecutor()
    private var startupQueued = false
    private var destroyed = false
    private var cleaned = false
    private var cleanupInFlight = false
    private var finalError: String? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_START -> {
                if (startupQueued || ending) return START_NOT_STICKY
                startupQueued = true
                try {
                    foreground("Connecting")
                } catch (_: Exception) {
                    requestStop("Unable to start foreground VPN service")
                    return START_NOT_STICKY
                }
                val config = VpnSession.take()
                if (config == null || prepare(this) != null) {
                    requestStop("VPN authorization or configuration is unavailable")
                    return START_NOT_STICKY
                }
                worker.execute {
                    try {
                        AndroidSingBoxEngine.start(applicationContext, this, config)
                        check(tunEstablished) { "VPN interface not established" }
                        if (!VpnSession.running()) {
                            main.post { requestStop() }
                        } else main.post {
                            if (!ending) {
                                try { foreground("Connected") }
                                catch (_: Exception) { requestStop("Unable to maintain VPN notification") }
                            }
                        }
                    } catch (_: Exception) {
                        main.post { requestStop("VPN core failed to establish a tunnel") }
                    }
                }
            }
            ACTION_STOP -> requestStop()
            else -> requestStop() // never reconnect from stale process restart
        }
        return START_NOT_STICKY
    }

    internal fun requestStopFromEngine() = main.post { requestStop() }.let { Unit }

    private fun requestStop(error: String? = null) {
        check(Looper.myLooper() == Looper.getMainLooper())
        if (cleaned || cleanupInFlight || destroyed && worker.isShutdown) return
        cleanupInFlight = true
        ending = true
        VpnSession.stopping()
        worker.execute {
            var failure = error
            var coreClosed = false
            try {
                AndroidSingBoxEngine.stop()
                coreClosed = true
            } catch (_: Exception) {
                failure = "VPN shutdown could not be confirmed"
            } finally {
                if (coreClosed) {
                    try { tunDescriptor?.close(); tunDescriptor = null; tunEstablished = false }
                    catch (_: Exception) { failure = "VPN descriptor shutdown could not be confirmed" }
                }
                main.post {
                    cleanupInFlight = false
                    if (!coreClosed || tunDescriptor != null) {
                        VpnSession.cleanupFailed(failure ?: "VPN shutdown could not be confirmed")
                        // Keep live ownership for an explicit stop retry. If the
                        // OS destroyed this instance, block restart until process cleanup.
                    } else {
                        cleaned = true
                        finalError = failure
                        stopForeground(STOP_FOREGROUND_REMOVE)
                        if (destroyed) publishStopped() else stopSelf()
                    }
                }
            }
        }
    }

    // Never permit another start until the previous Android service instance
    // has been destroyed and its worker finished closing the detached FD.
    private fun publishStopped() {
        if (!destroyed || !cleaned) return
        finalError?.let(VpnSession::failed) ?: VpnSession.stopped()
    }

    override fun onRevoke() {
        // Framework may revoke from a Binder thread. Own teardown on main;
        // do not call default onRevoke(), which stops the service prematurely.
        main.post { requestStop() }
    }
    override fun onDestroy() {
        destroyed = true
        requestStop()
        publishStopped()
        worker.shutdown()
        super.onDestroy()
    }

    internal fun refreshUnderlyingNetworks(network: android.net.Network?) {
        if (tunEstablished) runCatching { setUnderlyingNetworks(network?.let { arrayOf(it) }) }
    }

    internal fun openTunForSingBox(options: TunOptions): Int {
        check(!ending && !tunEstablished) { "VPN interface already active or stopping" }
        check(options.autoRoute) { "VPN requires automatic routing" }
        val builder = Builder().setSession("Litchi").setMtu(options.mtu)
        val v4 = options.inet4Address
        var has4 = false
        while (v4.hasNext()) { val p = v4.next(); builder.addAddress(p.address(), p.prefix()); has4 = true }
        val v6 = options.inet6Address
        var has6 = false
        while (v6.hasNext()) { val p = v6.next(); builder.addAddress(p.address(), p.prefix()); has6 = true }
        // Do not quietly omit a family and leak it onto the physical network.
        check(has4 && has6) { "VPN requires IPv4 and IPv6 routes" }
        builder.addRoute("0.0.0.0", 0).addRoute("::", 0)
        val dns = options.dnsServerAddress.value
        check(dns.isNotBlank()) { "VPN DNS address is unavailable" }
        builder.addDnsServer(dns)
        // false inherits meteredness from actual underlying network(s), not unmetered.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) builder.setMetered(false)
        val cm = getSystemService(ConnectivityManager::class.java)
        val physical = cm.allNetworks.filter {
            cm.getNetworkCapabilities(it)?.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN) == true
        }
        builder.setUnderlyingNetworks(physical.takeIf { it.isNotEmpty() }?.toTypedArray())
        val descriptor = builder.establish() ?: error("VPN interface could not be established")
        tunDescriptor = descriptor
        tunEstablished = true
        // The pinned libbox duplicate is closed by the core; close our original
        // after core shutdown, including failed startup, to restore system routes.
        return descriptor.fd
    }

    private fun foreground(text: String) {
        val manager = getSystemService(NotificationManager::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            manager.createNotificationChannel(NotificationChannel(CHANNEL, "Litchi VPN", NotificationManager.IMPORTANCE_LOW))
        }
        val stop = PendingIntent.getService(this, 0, Intent(this, LitchiVpnService::class.java).setAction(ACTION_STOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val launch = packageManager.getLaunchIntentForPackage(packageName)?.let {
            PendingIntent.getActivity(this, 1, it, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        }
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) Notification.Builder(this, CHANNEL)
            else @Suppress("DEPRECATION") Notification.Builder(this)
        val notification = builder.setSmallIcon(R.drawable.ic_notification_connection)
            .setContentTitle("Litchi").setContentText(text).setContentIntent(launch)
            .setOngoing(true).addAction(android.R.drawable.ic_menu_close_clear_cancel, "Disconnect", stop).build()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE)
            startForeground(ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        else startForeground(ID, notification)
    }

    companion object {
        const val ACTION_START = "com.litchi.bridge.START"
        const val ACTION_STOP = "com.litchi.bridge.STOP"
        private const val CHANNEL = "litchi_native_vpn"
        private const val ID = 1001
    }
}
