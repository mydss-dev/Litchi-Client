package com.litchi.bridge

import android.app.Activity
import android.content.Intent
import android.net.VpnService
import android.os.Build
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import java.net.HttpURLConnection
import java.net.Proxy
import java.net.URL
import java.net.ServerSocket
import android.os.SystemClock

/**
 * Test-only fixture, never included in the production APK. CI emulator owns
 * the VPN permission and the HTTP proxy endpoint at 10.0.2.2:18080.
 * App traffic to a TEST-NET destination is answered by the fixture HTTP proxy;
 * no direct route to the synthetic destination exists.
 */
@RunWith(AndroidJUnit4::class)
class VpnDatapathTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private fun request(url: String): String = (URL(url).openConnection(Proxy.NO_PROXY) as HttpURLConnection).let { connection ->
        connection.connectTimeout = 4000
        connection.readTimeout = 4000
        try {
            assertEquals(200, connection.responseCode)
            connection.inputStream.bufferedReader().use { it.readText() }
        } finally { connection.disconnect() }
    }

    private fun awaitState(desired: String) {
        val deadline = SystemClock.elapsedRealtime() + 25000
        while (SystemClock.elapsedRealtime() < deadline) {
            val state = VpnSession.status()
            if (state.state == desired) return
            if (state.state == "error") error("VPN error: ${state.error}")
            SystemClock.sleep(100)
        }
        error("Expected VPN state $desired, saw ${VpnSession.status()}")
    }

    @Test fun realTunTrafficAndRouteRestoration() {
        // The instrumented service runs from a visible test activity, so newer
        // Android foreground-service launch restrictions are tested normally.
        ActivityScenario.launch(FixtureActivity::class.java).use { testTunnel() }
    }

    private fun testTunnel() {
        assertNull("CI emulator must grant VPN via appops", VpnService.prepare(context))
        val controller = ServerSocket(0).use { it.localPort }
        val secret = java.util.UUID.randomUUID().toString()
        val config = JSONObject("""
          {
            "log":{"level":"warn"},
            "dns":{"servers":[{"type":"local","tag":"local"}],"final":"local","strategy":"ipv4_only"},
            "inbounds":[{"type":"tun","tag":"tun","address":["172.19.0.1/30","fdfe:dcba:9876::1/126"],"mtu":1500,"auto_route":true,"strict_route":true,"stack":"system"}],
            "outbounds":[{"type":"http","tag":"proxy","server":"10.0.2.2","server_port":18080}],
            "route":{"auto_detect_interface":true,"default_domain_resolver":{"server":"local"},"rules":[{"protocol":"dns","action":"hijack-dns"}],"final":"proxy"},
            "experimental":{"clash_api":{"external_controller":"127.0.0.1:$controller","secret":"$secret"}}
          }
        """.trimIndent()).toString()
        val endpoint = "http://198.51.100.111:18081/litchi-tun"
        val before = runCatching { request(endpoint) }
        assertTrue("TEST-NET destination must not respond directly", before.isFailure)
        VpnSession.begin(config)
        val start = Intent(context, LitchiVpnService::class.java).setAction(LitchiVpnService.ACTION_START)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) context.startForegroundService(start)
        else context.startService(start)
        try {
            awaitState("running")
            assertEquals("litchi-tun-ok", request(endpoint))
        } finally {
            context.startService(Intent(context, LitchiVpnService::class.java).setAction(LitchiVpnService.ACTION_STOP))
            awaitState("stopped")
        }
        assertTrue("TEST-NET must no longer use VPN proxy after disconnect", runCatching { request(endpoint) }.isFailure)
        assertEquals("native-network-ok", request("http://10.0.2.2:18081/plain"))
    }
}

class FixtureActivity : Activity()
