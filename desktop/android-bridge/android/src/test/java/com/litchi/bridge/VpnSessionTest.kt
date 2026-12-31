package com.litchi.bridge

import org.junit.Assert.*
import org.junit.Before
import org.junit.Test

class VpnSessionTest {
    @Before fun reset() { VpnSession.stopped() }
    @Test fun startMustBeConfirmedAndPendingConfigTakenOnce() {
        VpnSession.begin("fixture")
        assertEquals("starting", VpnSession.status().state)
        assertEquals("fixture", VpnSession.take())
        assertNull(VpnSession.take())
        assertTrue(VpnSession.running())
        assertEquals("running", VpnSession.status().state)
    }
    @Test fun stopWinsOverStartupAndBlocksNextUntilComplete() {
        VpnSession.begin("fixture")
        assertTrue(VpnSession.stopping())
        assertNull(VpnSession.take())
        assertFalse(VpnSession.running())
        assertTrue(runCatching { VpnSession.begin("next") }.isFailure)
        VpnSession.stopped()
        VpnSession.begin("next")
        assertEquals("next", VpnSession.take())
    }
    @Test fun offlineProbeCannotReplaceVpnOrConsumeConfig() {
        VpnSession.beginProbe()
        assertEquals("probing", VpnSession.status().state)
        assertTrue(runCatching { VpnSession.begin("vpn") }.isFailure)
        assertNull(VpnSession.take())
        VpnSession.endProbe()
        assertEquals("stopped", VpnSession.status().state)
        VpnSession.begin("vpn")
        assertTrue(runCatching { VpnSession.beginProbe() }.isFailure)
    }
    @Test fun unconfirmedCleanupNeverAllowsNewCore() {
        VpnSession.begin("fixture")
        VpnSession.running()
        VpnSession.stopping()
        VpnSession.cleanupFailed("unconfirmed")
        assertEquals("cleanup_error", VpnSession.status().state)
        assertTrue(runCatching { VpnSession.begin("next") }.isFailure)
        assertTrue(runCatching { VpnSession.beginProbe() }.isFailure)
    }
    @Test fun networkGenerationIsMonotonicAcrossStateChanges() {
        val before = VpnSession.status().networkRevision
        VpnSession.networkChanged()
        VpnSession.begin("fixture")
        assertEquals(before + 1, VpnSession.status().networkRevision)
        VpnSession.stopped()
        assertEquals(before + 1, VpnSession.status().networkRevision)
    }
    @Test fun failureDoesNotReportConnected() {
        VpnSession.begin("fixture")
        VpnSession.failed("failed")
        assertFalse(VpnSession.running())
        assertNull(VpnSession.take())
        assertEquals("failed", VpnSession.status().error)
    }
}
