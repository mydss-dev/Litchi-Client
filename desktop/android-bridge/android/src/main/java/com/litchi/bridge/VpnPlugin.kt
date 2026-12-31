package com.litchi.bridge

import android.Manifest
import android.app.Activity
import android.app.NotificationManager
import android.content.pm.PackageManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.net.Uri
import android.net.VpnService
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import io.nekohasekai.libbox.Libbox
import java.util.concurrent.Executors

@InvokeArg internal class StartArgs { lateinit var config: String }
@InvokeArg internal class SecretArgs { lateinit var session: String }
@InvokeArg internal class LinkArgs { lateinit var url: String }
@InvokeArg internal class ClipboardArgs { lateinit var text: String }

@TauriPlugin
class VpnPlugin(private val activity: Activity) : Plugin(activity) {
    private val main = Handler(Looper.getMainLooper())
    private val io = Executors.newSingleThreadExecutor()
    private val vault by lazy { SessionVault(activity.applicationContext) }
    private var permissionPending = false

    private fun maybeRequestNotifications() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) return
        val prefs = activity.getSharedPreferences("litchi_notification_permission", Activity.MODE_PRIVATE)
        if (prefs.getBoolean("asked", false) || activity.isFinishing || activity.isDestroyed) return
        prefs.edit().putBoolean("asked", true).apply()
        activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 7302)
    }

    @Command fun prepare(invoke: Invoke) {
        if (permissionPending) { invoke.reject("VPN permission request is in progress"); return }
        try {
            val permission = VpnService.prepare(activity)
            if (permission == null) {
                invoke.resolve(JSObject().apply { put("granted", true) })
            } else {
                permissionPending = true
                startActivityForResult(invoke, permission, "permissionResult")
            }
        } catch (_: Exception) {
            permissionPending = false
            invoke.reject("Unable to request VPN authorization")
        }
    }

    @ActivityCallback private fun permissionResult(invoke: Invoke, result: ActivityResult) {
        permissionPending = false
        invoke.resolve(JSObject().apply { put("granted", result.resultCode == Activity.RESULT_OK &&
            VpnService.prepare(activity) == null) })
    }

    @Command fun start(invoke: Invoke) {
        try {
            val config = invoke.parseArgs(StartArgs::class.java).config
            require(config.isNotBlank() && config.length <= 8 * 1024 * 1024)
            check(VpnService.prepare(activity) == null)
            VpnSession.begin(config)
        } catch (_: Exception) {
            invoke.reject("VPN permission or configuration is unavailable, or VPN already active")
            return
        }
        try {
            val intent = Intent(activity, LitchiVpnService::class.java).setAction(LitchiVpnService.ACTION_START)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) activity.startForegroundService(intent)
            else activity.startService(intent)
            awaitState(invoke, "running")
        } catch (_: Exception) {
            VpnSession.failed("Failed to start Android VPN service")
            invoke.reject("Failed to start Android VPN service")
        }
    }

    @Command fun startProbe(invoke: Invoke) {
        val config = try {
            val value = invoke.parseArgs(StartArgs::class.java).config
            require(value.isNotBlank() && value.length <= 8 * 1024 * 1024)
            VpnSession.beginProbe()
            value
        } catch (_: Exception) {
            invoke.reject("Cannot start probe while VPN or another probe is active")
            return
        }
        io.execute {
            try {
                AndroidSingBoxEngine.start(activity.applicationContext, null, config)
                invoke.resolve(snapshot())
            } catch (_: Exception) {
                try { AndroidSingBoxEngine.stop(); VpnSession.endProbe() }
                catch (_: Exception) { VpnSession.cleanupFailed("Unable to confirm probe shutdown") }
                invoke.reject("Unable to start libbox probe")
            }
        }
    }

    @Command fun stopProbe(invoke: Invoke) {
        if (VpnSession.status().state != "probing") {
            invoke.reject("No active probe")
            return
        }
        io.execute {
            try {
                AndroidSingBoxEngine.stop()
                VpnSession.endProbe()
                invoke.resolve(snapshot())
            } catch (_: Exception) {
                VpnSession.cleanupFailed("Unable to confirm probe shutdown")
                invoke.reject("Unable to confirm probe shutdown")
            }
        }
    }

    @Command fun stop(invoke: Invoke) {
        when (VpnSession.status().state) {
            "probing" -> { stopProbe(invoke); return }
            "error" -> { VpnSession.stopped(); invoke.resolve(snapshot()); return }
            "cleanup_error" -> { invoke.reject("VPN cleanup unconfirmed; restart the app process before retrying"); return }
        }
        if (!VpnSession.stopping()) { invoke.resolve(snapshot()); return }
        try {
            activity.startService(Intent(activity, LitchiVpnService::class.java).setAction(LitchiVpnService.ACTION_STOP))
            awaitState(invoke, "stopped")
        } catch (_: Exception) {
            invoke.reject("Failed to request VPN shutdown")
        }
    }

    @Command fun status(invoke: Invoke) = invoke.resolve(snapshot())

    private fun snapshot(): JSObject {
        val status = VpnSession.status()
        return JSObject().apply {
            put("state", status.state)
            put("network_revision", status.networkRevision)
            put("notifications_enabled", activity.getSystemService(NotificationManager::class.java).areNotificationsEnabled())
            put("error", status.error ?: org.json.JSONObject.NULL)
            put("version", runCatching { Libbox.version() }.getOrNull() ?: org.json.JSONObject.NULL)
        }
    }

    private fun awaitState(invoke: Invoke, desired: String) {
        val deadline = android.os.SystemClock.elapsedRealtime() + 30000
        val poll = object : Runnable {
            override fun run() {
                val status = VpnSession.status()
                when {
                    status.state == desired -> {
                        invoke.resolve(snapshot())
                        if (desired == "running") runCatching { maybeRequestNotifications() }
                    }
                    status.state in setOf("error", "cleanup_error") -> invoke.reject(status.error ?: "VPN error")
                    desired == "running" && status.state == "stopped" -> invoke.reject("VPN start cancelled")
                    android.os.SystemClock.elapsedRealtime() >= deadline ->
                        // Never advertise success solely because startService returned.
                        invoke.reject("VPN state not confirmed; check status before retrying")
                    else -> main.postDelayed(this, 100)
                }
            }
        }
        main.post(poll)
    }

    @Command fun saveSession(invoke: Invoke) {
        val value = try { invoke.parseArgs(SecretArgs::class.java).session }
        catch (_: Exception) { invoke.reject("Invalid session"); return }
        io.execute {
            try { vault.save(value); invoke.resolve() }
            catch (_: Exception) { invoke.reject("Unable to securely save session") }
        }
    }

    @Command fun loadSession(invoke: Invoke) {
        io.execute {
            try {
                val value = vault.load()
                invoke.resolve(JSObject().apply { put("session", value ?: org.json.JSONObject.NULL) })
            } catch (_: Exception) { invoke.reject("Unable to decrypt saved session; sign in again") }
        }
    }

    @Command fun clearSession(invoke: Invoke) {
        io.execute {
            try { vault.clear(); invoke.resolve() }
            catch (_: Exception) { invoke.reject("Unable to remove saved session") }
        }
    }

    @Command fun openHttps(invoke: Invoke) {
        try {
            val url = Uri.parse(invoke.parseArgs(LinkArgs::class.java).url)
            require(url.scheme == "https" && !url.host.isNullOrBlank() && url.userInfo == null)
            activity.startActivity(Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE))
            invoke.resolve()
        } catch (_: Exception) { invoke.reject("Unable to open HTTPS address") }
    }
    @Command fun copyText(invoke: Invoke) {
        try {
            val text = invoke.parseArgs(ClipboardArgs::class.java).text
            require(text.length <= 4096)
            activity.getSystemService(ClipboardManager::class.java)
                .setPrimaryClip(ClipData.newPlainText("Litchi", text))
            invoke.resolve()
        } catch (_: Exception) { invoke.reject("Unable to copy text") }
    }
}
