package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/** TEST-0151 — verifies SPEC-002 (CR-074, CR-156, CR-205): la resolución
 * nativa (0/0) viaja como centinela sin clamp y es la única disponible. */
class NativeResolutionTest {
    @Test
    fun nativeOptionIsTheDefaultAndSendsZeroZeroWire() {
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            AndroidSettings().videoConfigLine(),
        )
        // CR-087/CR-205: sin frame conocido parte de la clase 540p; con
        // dimensiones conocidas el bitrate cambia pero w/h sigue en 0/0.
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":15000}",
            AndroidSettings().videoConfigLine(bitrateForResolution(1280, 720)),
        )
    }
}
