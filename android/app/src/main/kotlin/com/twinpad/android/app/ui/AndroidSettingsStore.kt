package com.twinpad.android.app.ui

import android.content.Context
import com.twinpad.android.app.hid.TransportMode
import com.twinpad.android.app.surface.ControlDistribution

private const val MIN_STREAM_WIDTH = 960
private const val MAX_STREAM_WIDTH = 1920
private const val MIN_STREAM_HEIGHT = 540
private const val MAX_STREAM_HEIGHT = 1080
private const val MIN_AUDIO_VOLUME_PERCENT = 0
private const val MAX_AUDIO_VOLUME_PERCENT = 100

/** CR-034: lente del teléfono que alimenta la superficie CAM de Cemu. */
enum class CameraLens { FRONT, BACK }

/** Ajustes locales del drawer; nunca persiste datos de Pairing ni claves de sesión. */
data class AndroidSettings(
    val width: Int = DEFAULT_WIDTH,
    val height: Int = DEFAULT_HEIGHT,
    val audioVolumePercent: Int = DEFAULT_AUDIO_VOLUME_PERCENT,
    val showGyroMonitor: Boolean = false,
    val showHud: Boolean = false,
    val showControls: Boolean = true,
    val scaleMode: VideoScaleMode = VideoScaleMode.CONTAIN,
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
    /** CR-054: bloque «Métricas avanzadas» del HUD con las etapas del
     * pipeline del Plugin (`video_stage_stats`); opt-in del drawer. */
    val showAdvancedMetrics: Boolean = false,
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
    /** CR-198: bloque de métricas en TEXTO sobre el vídeo — los mismos datos
     * del panel visual (CR-076 v2) con el aspecto del chip de fps (CR-112),
     * sin abrir la hoja de gauges. Opt-in del drawer, apagado por defecto. */
    val metricsTextOverStream: Boolean = false,
    /** CR-142: preferencia de transporte del modal de configuraciones
     * avanzadas (SPEC-002 R25); AUTO deja la ruta en manos de la política. */
    val transportMode: TransportMode = TransportMode.AUTO,
) {
    /** CR-087: bitrate derivado de la resolución elegida (540p 10 Mbps,
     * 720p 15 Mbps, 1080p 20 Mbps), sin control de usuario en el drawer
     * (CR-064 lo retiró). Derivado y no almacenado para que cualquier cambio
     * de resolución lo actualice aunque se haga con `copy`. */
    val videoBitrateKbps: Int
        get() = bitrateForResolution(width, height)

    /** Línea `video_config` de la sesión. [bitrateKbps] permite fijar el
     * bitrate cuando la clase de resolución se conoce fuera del drawer
     * (CR-087: «Nativa» con las dimensiones del `stream_start`). */
    fun videoConfigLine(bitrateKbps: Int = videoBitrateKbps): String =
        buildString {
            append("{\"type\":\"video_config\",\"w\":")
            append(width)
            append(",\"h\":")
            append(height)
            // CR-029: sin fps; emisión sin tope de tasa (SPEC-003 §4.1).
            append(",\"bitrate_kbps\":")
            append(bitrateKbps)
            append('}')
        }

    companion object {
        // CR-156: defaults de fábrica nativo y HUD FPS apagado. El bitrate
        // inicial nativo usa la clase 540p hasta conocer el frame real (CR-087).
        const val DEFAULT_WIDTH = 0
        const val DEFAULT_HEIGHT = 0
        const val DEFAULT_AUDIO_VOLUME_PERCENT = 100
    }
}

/** Guardado síncrono pequeño en memoria de SharedPreferences; no bloquea con I/O de archivos. */
internal class AndroidSettingsStore(context: Context) {
    private val preferences = context.getSharedPreferences(PREFERENCES_NAME, Context.MODE_PRIVATE)

    fun load(): AndroidSettings =
        AndroidSettings(
            width = preferences.getInt(KEY_WIDTH, AndroidSettings.DEFAULT_WIDTH),
            height = preferences.getInt(KEY_HEIGHT, AndroidSettings.DEFAULT_HEIGHT),
            audioVolumePercent =
                preferences.getInt(KEY_AUDIO_VOLUME, AndroidSettings.DEFAULT_AUDIO_VOLUME_PERCENT),
            showGyroMonitor = preferences.getBoolean(KEY_GYRO_MONITOR, false),
            showHud = preferences.getBoolean(KEY_HUD, false),
            showControls = preferences.getBoolean(KEY_CONTROLS, true),
            // CR-031: el default pasa a CONTAIN; EXPAND solo si quedó persistido.
            scaleMode =
                if (preferences.getString(KEY_SCALE_MODE, null) == VideoScaleMode.EXPAND.name) {
                    VideoScaleMode.EXPAND
                } else {
                    VideoScaleMode.CONTAIN
                },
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
            // CR-054: métricas avanzadas opt-in, off por defecto.
            showAdvancedMetrics = preferences.getBoolean(KEY_ADVANCED_METRICS, false),
            // CR-077: los gauges muestran la PC por defecto (CR-076 v2).
            metricsSourceHost = preferences.getBoolean(KEY_METRICS_SOURCE_HOST, true),
            metricsSliderOverStream =
                preferences.getBoolean(KEY_METRICS_SLIDER_OVER_STREAM, true),
            // CR-198: métricas en texto opt-in, off por defecto.
            metricsTextOverStream =
                preferences.getBoolean(KEY_METRICS_TEXT_OVER_STREAM, false),
            // CR-142: clave ausente = AUTO (sin migración); «Bluetooth» no
            // se persiste si el valor guardado es desconocido.
            transportMode =
                TransportMode.entries.firstOrNull {
                    it.name == preferences.getString(KEY_TRANSPORT_MODE, null)
                } ?: TransportMode.AUTO,
        )

    fun save(settings: AndroidSettings) {
        // CR-074: «Nativa» persiste 0/0 sin clamp; cualquier otro par baja
        // al rango 960×540–1920×1080 del drawer.
        val isNative = settings.width == 0 && settings.height == 0
        preferences.edit()
            .putInt(
                KEY_WIDTH,
                if (isNative) 0 else settings.width.coerceIn(MIN_STREAM_WIDTH, MAX_STREAM_WIDTH),
            )
            .putInt(
                KEY_HEIGHT,
                if (isNative) 0 else settings.height.coerceIn(MIN_STREAM_HEIGHT, MAX_STREAM_HEIGHT),
            )
            .putInt(
                KEY_AUDIO_VOLUME,
                settings.audioVolumePercent.coerceIn(MIN_AUDIO_VOLUME_PERCENT, MAX_AUDIO_VOLUME_PERCENT),
            )
            .putBoolean(KEY_GYRO_MONITOR, settings.showGyroMonitor)
            .putBoolean(KEY_HUD, settings.showHud)
            .putBoolean(KEY_CONTROLS, settings.showControls)
            .putString(KEY_SCALE_MODE, settings.scaleMode.name)
            .putString(KEY_DISTRIBUTION, settings.distribution.name)
            .remove(KEY_NINTENDO_DISTRIBUTION)
            .putBoolean(KEY_MICROPHONE_STREAM, settings.microphoneStream)
            .putBoolean(KEY_CAMERA_STREAM, settings.cameraStream)
            .putString(KEY_CAMERA_LENS, settings.cameraLens.name)
            .putBoolean(KEY_NFC_SEND, settings.nfcSend)
            .putBoolean(KEY_ADVANCED_METRICS, settings.showAdvancedMetrics)
            .putBoolean(KEY_METRICS_SOURCE_HOST, settings.metricsSourceHost)
            .putBoolean(KEY_METRICS_SLIDER_OVER_STREAM, settings.metricsSliderOverStream)
            .putBoolean(KEY_METRICS_TEXT_OVER_STREAM, settings.metricsTextOverStream)
            .putString(KEY_TRANSPORT_MODE, settings.transportMode.name)
            .apply()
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
        const val KEY_WIDTH = "stream_width"
        const val KEY_HEIGHT = "stream_height"
        const val KEY_AUDIO_VOLUME = "audio_volume_percent"
        const val KEY_GYRO_MONITOR = "show_gyro_monitor"
        const val KEY_HUD = "show_hud"
        const val KEY_CONTROLS = "show_controls"
        const val KEY_SCALE_MODE = "video_scale_mode"

        /** CR-032: clave retirada; solo se lee para migrar a [KEY_DISTRIBUTION]. */
        const val KEY_NINTENDO_DISTRIBUTION = "nintendo_distribution"
        const val KEY_MICROPHONE_STREAM = "microphone_stream"
        const val KEY_CAMERA_STREAM = "camera_stream"
        const val KEY_CAMERA_LENS = "camera_lens"
        const val KEY_NFC_SEND = "nfc_send"
        const val KEY_ADVANCED_METRICS = "show_advanced_metrics"
        const val KEY_METRICS_SOURCE_HOST = "metrics_source_host"
        const val KEY_METRICS_SLIDER_OVER_STREAM = "metrics_slider_over_stream"
        const val KEY_METRICS_TEXT_OVER_STREAM = "metrics_text_over_stream"
        const val KEY_TRANSPORT_MODE = "transport_mode"
    }
}
