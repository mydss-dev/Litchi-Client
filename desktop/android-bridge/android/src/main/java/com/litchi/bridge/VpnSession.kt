package com.litchi.bridge

/**
 * Process-local state. Configs contain node credentials: no Intent extras,
 * persistent files, JS events, notifications, or logs carry them.
 */
internal object VpnSession {
    data class Snapshot(val state: String, val error: String? = null, val networkRevision: Long = 0)
    @Volatile private var current = Snapshot("stopped")
    private var networkRevision = 0L
    private var pending: String? = null
    @Synchronized fun begin(config: String) {
        check(current.state in setOf("stopped", "error")) { "VPN is already starting or running" }
        pending = config
        current = Snapshot("starting")
    }
    @Synchronized fun beginProbe() {
        check(current.state == "stopped") { "VPN is active; probe must use its controller" }
        current = Snapshot("probing")
    }
    @Synchronized fun endProbe() {
        check(current.state == "probing")
        current = Snapshot("stopped")
    }
    @Synchronized fun take(): String? = pending.also { pending = null }
    @Synchronized fun status() = current.copy(networkRevision = networkRevision)
    @Synchronized fun networkChanged() { networkRevision++ }
    @Synchronized fun cleanupFailed(message: String) {
        pending = null
        current = Snapshot("cleanup_error", message)
    }
    @Synchronized fun running(): Boolean {
        if (current.state != "starting") return false
        current = Snapshot("running")
        return true
    }
    @Synchronized fun stopping(): Boolean {
        if (current.state == "stopped") return false
        pending = null
        current = Snapshot("stopping")
        return true
    }
    @Synchronized fun stopped() {
        pending = null
        current = Snapshot("stopped")
    }
    @Synchronized fun failed(message: String) {
        pending = null
        current = Snapshot("error", message)
    }
}
