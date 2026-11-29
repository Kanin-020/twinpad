package com.twinpad.android.app.ui

import org.junit.Assert.assertEquals
import org.junit.Test

/** TEST-069/TEST-089 — local drawer settings preserve stream configuration
 * values and wire output (CR-027 bitrate; CR-029 sin fps; CR-032 la
 * distribución Nintendo arranca apagada y no altera el wire; CR-090 el
 * micrófono arranca enviándose y su interruptor tampoco toca el wire;
 * CR-156 nativo y FPS oculto por defecto). */
class AndroidSettingsStoreTest {
    @Test
    fun stream_settings_encode_all_adjustable_values_together() {
        val settings =
            AndroidSettings(
                width = 960,
                height = 540,
                audioVolumePercent = 35,
                showHud = false,
                showControls = false,
            )

        // CR-029: `video_config` ya no lleva `fps` (emisión unlimited).
        // CR-087: el bitrate sigue a la resolución (540p → 10 000 kbps).
        assertEquals(
            "{\"type\":\"video_config\",\"w\":960,\"h\":540,\"bitrate_kbps\":10000}",
            settings.videoConfigLine(),
        )
        assertEquals(35, settings.audioVolumePercent)
        assertEquals(false, settings.showHud)
        assertEquals(false, settings.showControls)
        // CR-054: la preferencia es local (no altera ningún wire).
        val advanced = settings.copy(showAdvancedMetrics = true)
        assertEquals(true, advanced.showAdvancedMetrics)
        assertEquals(settings.videoConfigLine(), advanced.videoConfigLine())
        // CR-077: el origen de los gauges de espera también es local.
        val gamepadSource = settings.copy(metricsSourceHost = false)
        assertEquals(false, gamepadSource.metricsSourceHost)
        assertEquals(settings.videoConfigLine(), gamepadSource.videoConfigLine())
        // CR-079 (TEST-0160): el slider de gauges también es local y no
        // altera el contrato video_config.
        val sliderHidden = settings.copy(metricsSliderOverStream = false)
        assertEquals(false, sliderHidden.metricsSliderOverStream)
        assertEquals(settings.videoConfigLine(), sliderHidden.videoConfigLine())
        // CR-090: el interruptor del micrófono es local y deja el mismo
        // `video_config` (la captura viaja en `mic_chunk`, CR-035).
        val micMuted = settings.copy(microphoneStream = false)
        assertEquals(false, micMuted.microphoneStream)
        assertEquals(settings.videoConfigLine(), micMuted.videoConfigLine())
        // CR-137: el envío NFC también es local y no altera `video_config`.
        val nfcOff = settings.copy(nfcSend = false)
        assertEquals(false, nfcOff.nfcSend)
        assertEquals(settings.videoConfigLine(), nfcOff.videoConfigLine())
        // CR-142: elegir transporte es local y deja el mismo `video_config`.
        val lanOnly = settings.copy(transportMode = com.twinpad.android.app.hid.TransportMode.LAN)
        assertEquals(com.twinpad.android.app.hid.TransportMode.LAN, lanOnly.transportMode)
        assertEquals(settings.videoConfigLine(), lanOnly.videoConfigLine())
    }

    @Test
    fun stream_settings_have_stable_defaults() {
        // CR-156: fábrica = resolución nativa y HUD FPS apagado; los botones
        // táctiles y el escalado «contener» mantienen su default vigente.
        // CR-087: nativo usa 10 000 kbps provisional hasta conocer el frame.
        val defaults = AndroidSettings()
        assertEquals(0, defaults.width)
        assertEquals(0, defaults.height)
        assertEquals(10_000, defaults.videoBitrateKbps)
        assertEquals(AndroidSettings.DEFAULT_AUDIO_VOLUME_PERCENT, defaults.audioVolumePercent)
        assertEquals(VideoScaleMode.CONTAIN, defaults.scaleMode)
        assertEquals(false, defaults.showHud)
        assertEquals(true, defaults.showControls)
        // CR-032: la distribución de cara arranca en Xbox/Play.
        assertEquals(false, defaults.nintendoDistribution)
        // CR-054: las métricas avanzadas arrancan apagadas (opt-in).
        assertEquals(false, defaults.showAdvancedMetrics)
        // CR-077: el alternador arranca mostrando la PC (CR-076 v2).
        assertEquals(true, defaults.metricsSourceHost)
        // CR-079 (TEST-0160): el slider nace activo (hoja abierta al entrar
        // en sesión, decisión del owner).
        assertEquals(true, defaults.metricsSliderOverStream)
        // CR-090: el micrófono nace enviándose; CR-035 ya lo gobierna por
        // demanda, así que un opt-in apagado habría roto juegos que lo usan.
        assertEquals(true, defaults.microphoneStream)
        // CR-034: la cámara sigue siendo opt-in (apagada por defecto).
        assertEquals(false, defaults.cameraStream)
        // CR-137: el envío NFC es opt-in (apagado por defecto, decisión del
        // owner): hasta marcarlo no se activa el lector ni se manda `amiibo_tag`.
        assertEquals(false, defaults.nfcSend)
        // CR-142: el transporte nace en Auto (política vigente, SPEC-002 R25).
        assertEquals(com.twinpad.android.app.hid.TransportMode.AUTO, defaults.transportMode)
    }

    @Test
    fun `nintendo distribution no altera el contrato video_config`() {
        // CR-032: la preferencia es local (SPEC-002 R19); el wire no cambia.
        val settings =
            AndroidSettings(
                width = 1920,
                height = 1080,
                nintendoDistribution = true,
            )
        assertEquals(
            "{\"type\":\"video_config\",\"w\":1920,\"h\":1080,\"bitrate_kbps\":20000}",
            settings.videoConfigLine(),
        )
        assertEquals(VideoScaleMode.CONTAIN, settings.scaleMode)
    }
}
