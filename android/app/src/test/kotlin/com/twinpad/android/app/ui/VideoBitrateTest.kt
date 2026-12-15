package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/** TEST-0183 — verifies SPEC-002 (CR-087, CR-205): el bitrate del encoder se
 * deriva de la dimensión real del video (540p 10 Mbps, 720p 15 Mbps, 1080p
 * 20 Mbps) y la app envía siempre la resolución nativa (0/0). */
class VideoBitrateTest {
    @Test
    fun bitrate_follows_the_frame_dimensions() {
        assertEquals(10_000, bitrateForResolution(960, 540))
        assertEquals(15_000, bitrateForResolution(1280, 720))
        assertEquals(20_000, bitrateForResolution(1920, 1080))
        // Fuera de clases estándar: se conserva la clase por altura.
        assertEquals(10_000, bitrateForResolution(854, 480))
        assertEquals(10_000, bitrateForResolution(1918, 540))
        assertEquals(20_000, bitrateForResolution(2560, 1440))
        // Sin frame conocido: clase 540p.
        assertEquals(10_000, bitrateForResolution(0, 0))
    }

    @Test
    fun native_wire_uses_the_announced_stream_dimensions() {
        // CR-087/CR-205: la resolución viaja siempre como 0/0 y el bitrate lo
        // fija la dimensión real del `stream_start`.
        val native = AndroidSettings()
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":20000}",
            native.videoConfigLine(bitrateForResolution(1920, 1080)),
        )
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":15000}",
            native.videoConfigLine(bitrateForResolution(1280, 720)),
        )
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            native.videoConfigLine(),
        )
    }
}
