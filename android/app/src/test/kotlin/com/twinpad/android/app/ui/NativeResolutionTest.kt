package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/** TEST-0151 — verifies SPEC-002 (CR-074, CR-156): «Nativa» (0/0) viaja
 * como centinela sin clamp y es el default de instalación nueva. */
class NativeResolutionTest {
    @Test
    fun nativeOptionIsTheDefaultAndSendsZeroZeroWire() {
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            AndroidSettings().videoConfigLine(),
        )
        // CR-087: sin frame conocido, «Nativa» parte de la clase 540p.
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            AndroidSettings(width = 0, height = 0).videoConfigLine(),
        )
    }
}
