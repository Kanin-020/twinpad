package com.twinpad.android.app.ui

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import com.twinpad.android.app.surface.ControlDistribution
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** TEST-069/TEST-089/TEST-0301/TEST-0314 — local drawer settings preserve
 * stream configuration values and wire output (CR-027 bitrate; CR-029 sin
 * fps; CR-196 la distribución de mando arranca en Twinpad, no altera el wire
 * y migra el interruptor Nintendo de CR-032; CR-090 el micrófono arranca
 * enviándose y su interruptor tampoco toca el wire; CR-205 resolución nativa
 * fija; CR-213 nivel de métricas del HUD sin métricas por defecto, persistente
 * y migrado desde los interruptores FPS/texto/avanzadas). */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [31])
class AndroidSettingsStoreTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    @Test
    fun stream_settings_encode_all_adjustable_values_together() {
        val settings =
            AndroidSettings(
                audioVolumePercent = 35,
                metricsLevel = MetricsLevel.FPS,
                showControls = false,
            )

        // CR-029: `video_config` ya no lleva `fps` (emisión unlimited).
        // CR-205: la única resolución es la nativa; w/h siempre 0/0.
        // CR-087: el bitrate provisional de la resolución nativa es 10 000 kbps.
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            settings.videoConfigLine(),
        )
        assertEquals(35, settings.audioVolumePercent)
        assertEquals(MetricsLevel.FPS, settings.metricsLevel)
        assertEquals(false, settings.showControls)
        // CR-213: el nivel de métricas es local (no altera ningún wire).
        val advanced = settings.copy(metricsLevel = MetricsLevel.ADVANCED)
        assertEquals(MetricsLevel.ADVANCED, advanced.metricsLevel)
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
        // CR-156/CR-205: fábrica = resolución nativa fija y HUD FPS apagado;
        // los botones táctiles mantienen su default vigente.
        // CR-087: nativo usa 10 000 kbps provisional hasta conocer el frame.
        val defaults = AndroidSettings()
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            defaults.videoConfigLine(),
        )
        assertEquals(10_000, defaults.videoBitrateKbps)
        assertEquals(AndroidSettings.DEFAULT_AUDIO_VOLUME_PERCENT, defaults.audioVolumePercent)
        // CR-213: el slider de métricas nace en el nivel 0 (sin métricas).
        assertEquals(MetricsLevel.OFF, defaults.metricsLevel)
        assertEquals(true, defaults.showControls)
        // CR-196: la distribución arranca en Twinpad (la de fábrica).
        assertEquals(ControlDistribution.TWINPAD, defaults.distribution)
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
    fun `la distribucion no altera el contrato video_config`() {
        // CR-196: la preferencia es local (SPEC-002 R19); el wire no cambia.
        val settings =
            AndroidSettings(distribution = ControlDistribution.NINTENDO)
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            settings.videoConfigLine(),
        )
    }

    @Test
    fun `las preferencias retiradas de resolucion y escalado se ignoran y se limpian`() {
        // CR-205: una instalación con preferencias antiguas debe seguir usando
        // resolución nativa (0/0), sin opción de escalado.
        val preferences =
            context.getSharedPreferences("twinpad_user_settings", Context.MODE_PRIVATE)
        preferences.edit()
            .clear()
            .putInt("stream_width", 1280)
            .putInt("stream_height", 720)
            .putString("video_scale_mode", "EXPAND")
            .commit()
        val store = AndroidSettingsStore(context)
        val loaded = store.load()
        assertEquals(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":10000}",
            loaded.videoConfigLine(),
        )
        store.save(loaded)
        assertEquals(false, preferences.contains("stream_width"))
        assertEquals(false, preferences.contains("stream_height"))
        assertEquals(false, preferences.contains("video_scale_mode"))
    }

    @Test
    fun `la distribucion elegida se guarda y se relee`() {
        val store = AndroidSettingsStore(context)
        store.save(AndroidSettings(distribution = ControlDistribution.PLAYSTATION))
        assertEquals(ControlDistribution.PLAYSTATION, store.load().distribution)
    }

    @Test
    fun `el interruptor nintendo de cr032 migra a la distribucion nintendo`() {
        // CR-196: una instalación con el switch encendido conserva la elección.
        val preferences =
            context.getSharedPreferences("twinpad_user_settings", Context.MODE_PRIVATE)
        preferences.edit().clear().putBoolean("nintendo_distribution", true).commit()
        val store = AndroidSettingsStore(context)
        assertEquals(ControlDistribution.NINTENDO, store.load().distribution)
        // El guardado deja la clave nueva y retira la retirada.
        store.save(store.load())
        assertEquals(ControlDistribution.NINTENDO, store.load().distribution)
        assertEquals(false, preferences.contains("nintendo_distribution"))
    }

    @Test
    fun `el nivel de metricas se guarda y migra los interruptores antiguos`() {
        // CR-213: los cuatro niveles del slider se guardan por nombre; la
        // instalación nueva arranca en OFF y los interruptores retirados se
        // migran al nivel más alto activo y se limpian al guardar.
        val preferences =
            context.getSharedPreferences("twinpad_user_settings", Context.MODE_PRIVATE)
        val store = AndroidSettingsStore(context)
        try {
            MetricsLevel.entries.forEach { level ->
                store.save(AndroidSettings(metricsLevel = level))
                assertEquals(level, store.load().metricsLevel)
            }

            val legacyCases =
                listOf(
                    Triple("show_hud", MetricsLevel.FPS, true),
                    Triple("metrics_text_over_stream", MetricsLevel.TEXT, true),
                    Triple("show_advanced_metrics", MetricsLevel.ADVANCED, true),
                    Triple("sin claves antiguas", MetricsLevel.OFF, false),
                )
            legacyCases.forEach { (key, expected, write) ->
                preferences.edit().clear().commit()
                if (write) preferences.edit().putBoolean(key, true).commit()
                assertEquals(expected, store.load().metricsLevel)
                store.save(store.load())
                assertEquals(expected, store.load().metricsLevel)
                assertEquals(expected.name, preferences.getString("metrics_level", null))
                assertEquals(false, preferences.contains("show_hud"))
                assertEquals(false, preferences.contains("metrics_text_over_stream"))
                assertEquals(false, preferences.contains("show_advanced_metrics"))
            }

            // Varios interruptores antiguos activos: gana el nivel más alto.
            preferences.edit()
                .clear()
                .putBoolean("show_hud", true)
                .putBoolean("metrics_text_over_stream", true)
                .putBoolean("show_advanced_metrics", true)
                .commit()
            assertEquals(MetricsLevel.ADVANCED, store.load().metricsLevel)
        } finally {
            preferences.edit().clear().commit()
        }
    }
}
