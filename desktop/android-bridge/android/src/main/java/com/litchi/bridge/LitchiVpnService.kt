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
import io.nekohasekai.libbox.TunOptions
import java.util.concurrent.Executors

class LitchiVpnService : VpnService() {
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var tunEstablished = false
    @Volatile private var ending = false
    private val worker = Executors.newSingleThreadExecutor()
    private var startupQueued = false

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_START -> {
                if (startupQueued || ending) return START_NOT_STICKY
                startupQueued = true
                try {
                    foreground("Connecting")
                } catch (_: Exception) {
                    VpnSession.failed("Unable to start foreground VPN service")
                    stopSelf()
                    return START_NOT_STICKY
                }
                val config = VpnSession.take()
                if (config == null || prepare(this) != null) {
                    VpnSession.failed("VPN authorization or configuration is unavailable")
                    stopSelf()
                    return START_NOT_STICKY
                }
                worker.execute {
                    try {
                        AndroidSingBoxEngine.start(applicationContext, this, config)
                        check(tunEstablished) { "VPN interface not established" }
                        if (!VpnSession.running()) {
                            finishOnWorker()
                        } else main.post {
                            if (!ending) foreground("Connected")
                        }
                    } catch (_: Exception) {
                        VpnSession.failed("VPN core failed to establish a tunnel")
                        finishOnWorker(preserveError = true)
                    }
                }
            }
            ACTION_STOP -> requestStop()
            else -> requestStop() // never reconnect from stale process restart
        }
        return START_NOT_STICKY
    }

    internal fun requestStopFromEngine() = main.post { requestStop() }.let { Unit }

    private fun requestStop() {
        if (ending) return
        ending = true
        VpnSession.stopping()
        worker.execute { finishOnWorker() }
    }

    private fun finishOnWorker(preserveError: Boolean = false) {
        try {
            AndroidSingBoxEngine.stop()
            tunEstablished = false
            if (!preserveError) VpnSession.stopped()
        } catch (_: Exception) {
            VpnSession.failed("VPN shutdown could not be confirmed")
        } finally {
            main.post {
                ending = true
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
            }
        }
    }

    override fun onRevoke() { requestStop(); super.onRevoke() }
    override fun onDestroy() {
        requestStop()
        worker.shutdown() // allow queued cleanup; Android also revokes service-owned VPN routes.
        super.onDestroy()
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
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) builder.setMetered(false)
        val cm = getSystemService(ConnectivityManager::class.java)
        val physical = cm.allNetworks.filter {
            cm.getNetworkCapabilities(it)?.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN) == true
        }
        builder.setUnderlyingNetworks(physical.takeIf { it.isNotEmpty() }?.toTypedArray())
        val fd = builder.establish()?.detachFd() ?: error("VPN interface could not be established")
        tunEstablished = true
        return fd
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
