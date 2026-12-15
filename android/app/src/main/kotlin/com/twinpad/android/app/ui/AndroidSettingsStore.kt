package com.twinpad.android.app.ui

import android.content.Context
import com.twinpad.android.app.hid.TransportMode
import com.twinpad.android.app.surface.ControlDistribution

private const val MIN_AUDIO_VOLUME_PERCENT = 0
private const val MAX_AUDIO_VOLUME_PERCENT = 100
private const val METRICS_LEVEL_OFF = 0
private const val METRICS_LEVEL_FPS = 1
private const val METRICS_LEVEL_TEXT = 2
private const val METRICS_LEVEL_ADVANCED = 3

/** CR-034: lente del teléfono que alimenta la superficie CAM de Cemu. */
enum class CameraLens { FRONT, BACK }

/**
 * CR-213/CR-214: nivel único de las métricas del HUD en el drawer (0..3).
 * Los niveles son excluyentes: cada uno muestra solo su capa. El nivel de
 * métricas en texto (TEXT) solo pinta la línea; el avanzado (ADVANCED) solo
 * las líneas de etapas y detalles.
 */
enum class MetricsLevel(
    val sliderValue: Int,
) {
    OFF(METRICS_LEVEL_OFF),
    FPS(METRICS_LEVEL_FPS),
    TEXT(METRICS_LEVEL_TEXT),
    ADVANCED(METRICS_LEVEL_ADVANCED),
    ;

    fun showsFps(): Boolean = this == FPS

    fun showsText(): Boolean = this == TEXT

    fun showsAdvanced(): Boolean = this == ADVANCED

    companion object {
        fun fromSliderValue(value: Int): MetricsLevel = entries.firstOrNull { it.sliderValue == value } ?: OFF
    }
}

/** Ajustes locales del drawer; nunca persiste datos de Pairing ni claves de sesión. */
data class AndroidSettings(
    val audioVolumePercent: Int = DEFAULT_AUDIO_VOLUME_PERCENT,
    val showGyroMonitor: Boolean = false,
    /** CR-213: nivel del slider de métricas del HUD (nace sin métricas). */
    val metricsLevel: MetricsLevel = MetricsLevel.OFF,
    val showControls: Boolean = true,
    /** CR-196: distribución de mando elegida en el drawer (vista del
     * perfil, no se persiste en el perfil); CR-032 la sustituye por el
     * interruptor Nintendo, que se migra en el store. */
    val distribution: ControlDistribution = ControlDistribution.TWINPAD,
    /** CR-090: envío del micrófono del teléfono al GamePad (CR-035). Nace
     * activado: CR-035 ya lo gobierna por demanda (`mic_request` + Plugin
     * seleccionado) y añadir un opt-in apagado por defecto habría dejado sin
     * micrófono a los juegos que ya lo usan; desmarcado silencia la captura. */
    val microphoneStream: Boolean = true,
    /** CR-034: envío del video de cámara (opt-in del drawer). */
    val cameraStream: Boolean = false,
    /** CR-034: lente usada cuando [cameraStream] está activada. */
    val cameraLens: CameraLens = CameraLens.FRONT,
    /** CR-137: envío del tag NFC/Amiibo al GamePad (CR-126). Nace apagado
     * (opt-in, decisión del owner): sin marcar no se activa el lector ni se
     * manda `amiibo_tag`; al apagarlo con un tag montado, se desmonta. */
    val nfcSend: Boolean = false,
    /** CR-077: origen interno de los gauges — `true` = HOST (la PC que
     * corre el server, `host_metrics` del CR-076), `false` = el dispositivo
     * Gamepad ([DeviceMetricsSampler]). Desde CR-079 ya no tiene interruptor
     * en el drawer (default PC) pero sigue alimentando la vista de espera.
     */
    val metricsSourceHost: Boolean = true,
    /** CR-079: slider de gauges durante la sesión — `true` = en STREAMING
     * la ventana de espera aparece como hoja arrastrable sobre el video
     * (nace ABIERTA, decisión del owner); `false` = no se muestra. */
    val metricsSliderOverStream: Boolean = true,
    /** CR-142: preferencia de transporte del modal de configuraciones
     * avanzadas (SPEC-002 R25); AUTO deja la ruta en manos de la política. */
    val transportMode: TransportMode = TransportMode.AUTO,
) {
    /** CR-087/CR-205: bitrate provisional de la resolución nativa (clase 540p)
     * hasta conocer la dimensión real anunciada por `stream_start`. */
    val videoBitrateKbps: Int
        get() = bitrateForResolution(NATIVE_WIDTH, NATIVE_HEIGHT)

    /** Línea `video_config` de la sesión (SPEC-003 §4.1). CR-205: la única
     * resolución es la nativa, siempre `w=0` y `h=0`. [bitrateKbps] permite
     * fijar el bitrate con la dimensión real del `stream_start` (CR-087). */
    fun videoConfigLine(bitrateKbps: Int = videoBitrateKbps): String =
        buildString {
            append("{\"type\":\"video_config\",\"w\":")
            append(NATIVE_WIDTH)
            append(",\"h\":")
            append(NATIVE_HEIGHT)
            // CR-029: sin fps; emisión sin tope de tasa (SPEC-003 §4.1).
            append(",\"bitrate_kbps\":")
            append(bitrateKbps)
            append('}')
        }

    companion object {
        // CR-205: resolución nativa fija; no hay selector ni preferencia.
        const val NATIVE_WIDTH = 0
        const val NATIVE_HEIGHT = 0
        const val DEFAULT_AUDIO_VOLUME_PERCENT = 100
    }
}

/** Guardado síncrono pequeño en memoria de SharedPreferences; no bloquea con I/O de archivos. */
internal class AndroidSettingsStore(context: Context) {
    private val preferences = context.getSharedPreferences(PREFERENCES_NAME, Context.MODE_PRIVATE)

    fun load(): AndroidSettings =
        AndroidSettings(
            audioVolumePercent =
                preferences.getInt(KEY_AUDIO_VOLUME, AndroidSettings.DEFAULT_AUDIO_VOLUME_PERCENT),
            showGyroMonitor = preferences.getBoolean(KEY_GYRO_MONITOR, false),
            metricsLevel = storedMetricsLevel(),
            showControls = preferences.getBoolean(KEY_CONTROLS, true),
            distribution = storedDistribution(),
            microphoneStream = preferences.getBoolean(KEY_MICROPHONE_STREAM, true),
            cameraStream = preferences.getBoolean(KEY_CAMERA_STREAM, false),
            cameraLens =
                if (preferences.getString(KEY_CAMERA_LENS, null) == CameraLens.BACK.name) {
                    CameraLens.BACK
                } else {
                    CameraLens.FRONT
                },
            nfcSend = preferences.getBoolean(KEY_NFC_SEND, false),
            // CR-077: los gauges muestran la PC por defecto (CR-076 v2).
            metricsSourceHost = preferences.getBoolean(KEY_METRICS_SOURCE_HOST, true),
            metricsSliderOverStream =
                preferences.getBoolean(KEY_METRICS_SLIDER_OVER_STREAM, true),
            // CR-142: clave ausente = AUTO (sin migración); «Bluetooth» no
            // se persiste si el valor guardado es desconocido.
            transportMode =
                TransportMode.entries.firstOrNull {
                    it.name == preferences.getString(KEY_TRANSPORT_MODE, null)
                } ?: TransportMode.AUTO,
        )

    fun save(settings: AndroidSettings) {
        preferences.edit()
            .remove(KEY_LEGACY_WIDTH)
            .remove(KEY_LEGACY_HEIGHT)
            .remove(KEY_LEGACY_SCALE_MODE)
            .putInt(
                KEY_AUDIO_VOLUME,
                settings.audioVolumePercent.coerceIn(MIN_AUDIO_VOLUME_PERCENT, MAX_AUDIO_VOLUME_PERCENT),
            )
            .putBoolean(KEY_GYRO_MONITOR, settings.showGyroMonitor)
            .putString(KEY_METRICS_LEVEL, settings.metricsLevel.name)
            .remove(KEY_LEGACY_HUD)
            .remove(KEY_LEGACY_METRICS_TEXT)
            .remove(KEY_LEGACY_ADVANCED_METRICS)
            .putBoolean(KEY_CONTROLS, settings.showControls)
            .putString(KEY_DISTRIBUTION, settings.distribution.name)
            .remove(KEY_NINTENDO_DISTRIBUTION)
            .putBoolean(KEY_MICROPHONE_STREAM, settings.microphoneStream)
            .putBoolean(KEY_CAMERA_STREAM, settings.cameraStream)
            .putString(KEY_CAMERA_LENS, settings.cameraLens.name)
            .putBoolean(KEY_NFC_SEND, settings.nfcSend)
            .putBoolean(KEY_METRICS_SOURCE_HOST, settings.metricsSourceHost)
            .putBoolean(KEY_METRICS_SLIDER_OVER_STREAM, settings.metricsSliderOverStream)
            .putString(KEY_TRANSPORT_MODE, settings.transportMode.name)
            .apply()
    }

    /**
     * CR-213: nivel guardado por nombre; un nombre desconocido cae a OFF.
     * Migración de los tres interruptores anteriores: sin la clave nueva se
     * toma el nivel más alto que estuviera activo (avanzadas > texto > FPS).
     */
    private fun storedMetricsLevel(): MetricsLevel {
        val stored = preferences.getString(KEY_METRICS_LEVEL, null)
        if (stored != null) {
            return MetricsLevel.entries.firstOrNull { it.name == stored } ?: MetricsLevel.OFF
        }
        return when {
            preferences.getBoolean(KEY_LEGACY_ADVANCED_METRICS, false) -> MetricsLevel.ADVANCED
            preferences.getBoolean(KEY_LEGACY_METRICS_TEXT, false) -> MetricsLevel.TEXT
            preferences.getBoolean(KEY_LEGACY_HUD, false) -> MetricsLevel.FPS
            else -> MetricsLevel.OFF
        }
    }

    /**
     * CR-196: distribuciones de fábrica guardadas por nombre; un nombre
     * desconocido vuelve a Twinpad. Migración de CR-032: sin la clave nueva,
     * el interruptor «Distribución Nintendo» encendido se lee como Nintendo y
     * apagado como Twinpad (se conserva la elección del usuario).
     */
    private fun storedDistribution(): ControlDistribution {
        val stored = preferences.getString(KEY_DISTRIBUTION, null)
        if (stored != null) {
            return ControlDistribution.entries.firstOrNull { it.name == stored }
                ?: ControlDistribution.TWINPAD
        }
        return if (preferences.getBoolean(KEY_NINTENDO_DISTRIBUTION, false)) {
            ControlDistribution.NINTENDO
        } else {
            ControlDistribution.TWINPAD
        }
    }

    private companion object {
        const val PREFERENCES_NAME = "twinpad_user_settings"
        const val KEY_DISTRIBUTION = "control_distribution"
        const val KEY_AUDIO_VOLUME = "audio_volume_percent"
        const val KEY_GYRO_MONITOR = "show_gyro_monitor"
        const val KEY_METRICS_LEVEL = "metrics_level"
        const val KEY_CONTROLS = "show_controls"

        /** CR-205: claves retiradas de resolución y escalado; se borran al guardar. */
        const val KEY_LEGACY_WIDTH = "stream_width"
        const val KEY_LEGACY_HEIGHT = "stream_height"
        const val KEY_LEGACY_SCALE_MODE = "video_scale_mode"

        /** CR-213: claves retiradas de los tres interruptores de métricas; se
         * leen solo para migrar a [KEY_METRICS_LEVEL] y se borran al guardar. */
        const val KEY_LEGACY_HUD = "show_hud"
        const val KEY_LEGACY_METRICS_TEXT = "metrics_text_over_stream"
        const val KEY_LEGACY_ADVANCED_METRICS = "show_advanced_metrics"

        /** CR-032: clave retirada; solo se lee para migrar a [KEY_DISTRIBUTION]. */
        const val KEY_NINTENDO_DISTRIBUTION = "nintendo_distribution"
        const val KEY_MICROPHONE_STREAM = "microphone_stream"
        const val KEY_CAMERA_STREAM = "camera_stream"
        const val KEY_CAMERA_LENS = "camera_lens"
        const val KEY_NFC_SEND = "nfc_send"
        const val KEY_METRICS_SOURCE_HOST = "metrics_source_host"
        const val KEY_METRICS_SLIDER_OVER_STREAM = "metrics_slider_over_stream"
        const val KEY_TRANSPORT_MODE = "transport_mode"
    }
}
