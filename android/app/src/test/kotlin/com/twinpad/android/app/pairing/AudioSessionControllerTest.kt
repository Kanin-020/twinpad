package com.twinpad.android.app.pairing

import com.twinpad.android.app.audio.AudioPlayback
import com.twinpad.android.app.audio.AudioStateMachine
import com.twinpad.android.app.audio.PlaybackTrack
import com.twinpad.android.app.audio.PlaybackTrackFactory
import com.twinpad.android.app.stream.StreamStats
import org.junit.Assert.assertEquals
import org.junit.Test
import java.util.concurrent.atomic.AtomicInteger

/** TEST-0239 (CR-115): la salida del teléfono se fija antes del primer PCM. */
class AudioSessionControllerTest {
    private fun silentTrackFactory(created: AtomicInteger) =
        PlaybackTrackFactory { _, _, _ ->
            created.incrementAndGet()
            object : PlaybackTrack {
                override fun write(pcm: ByteArray) = Unit

                override fun setVolume(volume: Float) = Unit

                override fun stopAndRelease() = Unit
            }
        }

    @Test
    fun audio_start_reapplies_phone_route_before_first_chunk() {
        val routeApplied = AtomicInteger()
        val tracksCreated = AtomicInteger()
        val playback = AudioPlayback(silentTrackFactory(tracksCreated))
        val controller =
            AudioSessionController(
                AudioStateMachine(),
                playback,
                StreamStats(),
                ensurePhoneRoute = { routeApplied.incrementAndGet() },
            )

        try {
            controller.handleLine(
                """{"type":"audio_start","rate":48000,"channels":1,"sample_fmt":"s16le"}""",
                "audio_start",
            )
            assertEquals("la salida se fija al anunciarse el stream", 1, routeApplied.get())
            assertEquals("todavía no debe existir ninguna pista", 0, tracksCreated.get())
        } finally {
            playback.release()
        }
    }
}
