package com.twinpad.android.app.pairing

import android.app.Application
import android.content.pm.PackageManager
import android.media.AudioManager
import android.os.SystemClock
import android.util.Log
import androidx.core.content.ContextCompat
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import com.twinpad.android.app.audio.AudioPlayback
import com.twinpad.android.app.core.Effect
import com.twinpad.android.app.core.PairingEvent
import com.twinpad.android.app.core.PairingStateMachine
import com.twinpad.android.app.core.PairingUiState
import com.twinpad.android.app.core.PendingLink
import com.twinpad.android.app.core.PendingLinkRequest
import com.twinpad.android.app.hid.GamepadState
import com.twinpad.android.app.hid.InputTransport
import com.twinpad.android.app.hid.TransportMode
import com.twinpad.android.app.pairing.network.BtSessionBridge
import com.twinpad.android.app.pairing.network.TcpPairingClient
import com.twinpad.android.app.stream.StreamUiState
import com.twinpad.android.app.ui.AndroidSettingsStore
import com.twinpad.android.app.ui.PairingLinkStore
import com.twinpad.android.app.ui.SavedLink
import com.twinpad.android.app.ui.TransportAvailability
import com.twinpad.android.app.ui.applyPhoneAudioRoute
import com.twinpad.android.app.ui.bitrateForResolution
import com.twinpad.android.app.ui.inputsTransportMode
import com.twinpad.android.app.wire.CameraRequestCodec
import com.twinpad.android.app.wire.GameInfo
import com.twinpad.android.app.wire.GameListCodec
import com.twinpad.android.app.wire.HostMetrics
import com.twinpad.android.app.wire.HostMetricsCodec
import com.twinpad.android.app.wire.InputCodec
import com.twinpad.android.app.wire.InputReport
import com.twinpad.android.app.wire.KeyboardRequestCodec
import com.twinpad.android.app.wire.KeyboardRequestMessage
import com.twinpad.android.app.wire.MicRequestCodec
import com.twinpad.android.app.wire.RumbleCodec
import com.twinpad.android.app.wire.RumbleMessage
import com.twinpad.android.app.wire.RumbleMotorsCodec
import com.twinpad.android.app.wire.StreamCodec
import com.twinpad.android.app.wire.StreamMessage
import com.twinpad.android.app.wire.VideoStageStatsCodec
import com.twinpad.android.app.wire.VideoStageStatsMessage
import com.twinpad.android.app.wire.VirtualPadStateCodec
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

private const val GYRO_LOG_REPORT_INTERVAL = 10

/** CR-142: el modal se re-suscribe al reabrirse sin cortar el flujo entre
 * aperturas (mismo patrón que un `WhileSubscribed` de UI). */
private const val TRANSPORT_AVAILABILITY_STOP_MS = 5_000L
private const val GYRO_LOG_TAG = "TwinpadGyro"

/**
 * Colaboradores del [PairingViewModel]. Los valores por defecto son las
 * instancias de producción; los tests pueden sustituir cualquiera.
 */
internal data class PairingCollaborators(
    val machine: PairingStateMachine = PairingStateMachine(),
    val network: TcpPairingClient = TcpPairingClient(),
    val streamMachine: com.twinpad.android.app.stream.StreamStateMachine =
        com.twinpad.android.app.stream.StreamStateMachine(),
    val audioMachine: com.twinpad.android.app.audio.AudioStateMachine =
        com.twinpad.android.app.audio.AudioStateMachine(),
    val gamepad: com.twinpad.android.app.hid.GamepadStateMachine =
        com.twinpad.android.app.hid.GamepadStateMachine(),
    val playback: AudioPlayback = AudioPlayback(),
    /** CR-094: vinculaciones cifradas; producción usa Android Keystore. */
    val linkStore: ((app: Application) -> com.twinpad.android.app.ui.PairingLinkStore)? = null,
    val streamStats: com.twinpad.android.app.stream.StreamStats =
        com.twinpad.android.app.stream.StreamStats(),
    /** CR-057 (SPEC-009): resuelve el `s` del QR antes de abrir TCP — IP
     * literal directa, `twinpad.local.` vía NsdManager. `null`: resolver venció
     * → E1. Inyectable para tests; producción lo conecta la factory. */
    val resolveServerHost: suspend (host: String, port: Int) -> Pair<String, Int>? =
        { host, port ->
            if (com.twinpad.android.app.pairing.network.HostResolution.isIpLiteral(host)) {
                host to port
            } else {
                null
            }
        },
)

/**
 * Único dueño del estado de la Pantalla de Pairing (DES-002 §4).
 * Alimenta la máquina con eventos y ejecuta sus [Effect]s: permisos,
 * conexión TCP y señales de cámara para la Activity.
 */
internal class PairingViewModel(
    app: Application,
    collaborators: PairingCollaborators = PairingCollaborators(),
) : AndroidViewModel(app) {
    private val machine = collaborators.machine
    private val network = collaborators.network

    /** CR-144 (SPEC-012): canal SPP cuando el medio elegido es Bluetooth. */
    private val btBridge = BtSessionBridge(getApplication())

    /** CR-144/CR-149: fallback BT del modo AUTO, válido solo para el intento
     * de conexión en curso (SPEC-012 R9). */
    private val autoFallback = AutoBtFallback()
    private val streamMachine = collaborators.streamMachine
    private val audioMachine = collaborators.audioMachine
    private val gamepad = collaborators.gamepad
    private val playback = collaborators.playback
    private val audioManager = app.getSystemService(Application.AUDIO_SERVICE) as AudioManager
    val streamStats = collaborators.streamStats
    private val rumblePlayer = RumblePlayer(app)
    private val linkStore =
        collaborators.linkStore?.invoke(app) ?: PairingLinkStore(app) // CR-094
    private val savedLinks =
        SavedLinksController(
            machine = machine,
            network = network,
            linkStore = linkStore,
            currentState = { _uiState.value },
            feed = { feed(it) },
            revokeLink = { saved ->
                // SPEC-009: el socket de revocación resuelve el host igual que
                // la conexión normal (`addr` puede ser `twinpad.local.`).
                viewModelScope.launch {
                    val target = collaborators.resolveServerHost(saved.addr, saved.port)
                    if (target != null) {
                        network.revoke(target.first, target.second, saved.sessionId, saved.sessionKey)
                    }
                }
            },
        )

    /** HUD del stream (fps/kbps); los mensajes se aplican en orden para
     * preservar la cadena base_fn de los patches (SPEC-003/CR-002). */
    private val _uiState = MutableStateFlow<PairingUiState>(machine.state)
    val uiState: StateFlow<PairingUiState> = _uiState

    /** CR-142: canal BT HID listo, uno de los dos canales operativos del
     * aviso del selector de transporte (SPEC-002 R25). */
    private val btReadySource = MutableStateFlow(false)

    /** CR-108 (decisión del owner): un enlace pedido con sesión viva se guarda
     * y se ejecuta cuando la sesión termina; la sesión activa no se toca. */
    private val pendingLink = PendingLink()
    private val _pendingLinkWaiting = MutableStateFlow(false)

    /** `true` mientras hay un enlace esperando el final de la sesión viva. */
    val pendingLinkWaiting: StateFlow<Boolean> = _pendingLinkWaiting

    /** CR-059: demanda del permiso BT que el failover necesita en caliente;
     * la Activity lo lanza al diálogo del SO y devuelve el resultado por
     * [onBluetoothPermissionResult] (el TAG/TwinpadBt lo narra). */
    private val _btPermissionRequests = MutableSharedFlow<Unit>(extraBufferCapacity = 1)
    val btPermissionRequests: SharedFlow<Unit> = _btPermissionRequests

    /** CR-142: preferencia de transporte del modal de configuraciones
     * avanzadas (SPEC-002 R25); nace del almacén y vive en memoria porque
     * HandoverPolicy la consulta por cada `input_report`. */
    private val transportMode =
        MutableStateFlow(AndroidSettingsStore(getApplication()).load().transportMode)

    /** CR-142: la preferencia se persiste y la aplica la ruta del siguiente
     * reporte (SPEC-004 §8.3); no toca `video_config` ni la sesión viva.
     * (Propiedad de función, no `fun`: detekt TooManyFunctions.) */
    val setTransportMode: (TransportMode) -> Unit = { mode ->
        if (transportMode.value != mode) {
            transportMode.value = mode
            val store = AndroidSettingsStore(getApplication())
            store.save(store.load().copy(transportMode = mode))
        }
    }

    /** CR-059: canal del gamepad por Bluetooth HID nativo (failover/alterna-
     * tiva completa); el ciclo, la ruta y la histéresis los gobierna el
     * switcher (ADR-009). */
    private val gamepadSwitcher =
        GamepadBtSwitcher(
            { _uiState.value is PairingUiState.Linked },
            { ready ->
                btReadySource.value = ready
                armGamepadChannel()
            },
            // CR-128/CR-150: Cemu consume el `input_report` de la sesión
            // (plugin Twinpad), no el HID del sistema; con él manda la sesión,
            // que puede ir por LAN o por el canal SPP de Bluetooth.
            { games.selectedGameId.value == CEMU_GAME_ID },
            // CR-142: preferencia del modal de configuraciones avanzadas
            // (SPEC-002 R25); se lee de memoria, no del almacén, porque el
            // route() corre por cada `input_report`.
            { transportMode.value },
        )

    /** Efectos que la Activity ejecuta (permiso, apertura/cierre de cámara). */
    private val _cameraEffects = MutableSharedFlow<Effect>(extraBufferCapacity = 16)
    val cameraEffects: SharedFlow<Effect> = _cameraEffects

    /** Estado de la Segunda pantalla (SPEC-003 §5) para la vista de stream. */
    private val _streamState = MutableStateFlow(StreamUiState())
    val streamState: StateFlow<StreamUiState> = _streamState

    /** CR-075: transporte media vigente de la conexión (true=UDP, false=TCP).
     * `null`: sin decisión o sesión cerrada (el HUD de métricas lo oculta). */
    private val _mediaTransport = MutableStateFlow<Boolean?>(null)
    val mediaTransport: StateFlow<Boolean?> = _mediaTransport

    /** CR-087: último bitrate que la app fijó para «Nativa». El drawer envía
     * la clase 540p por defecto hasta conocer el tamaño real; sin este
     * registro se reenviaría `video_config` en cada `stream_start` (cada
     * reenvío reinicia el encoder y fuerza IDR). */
    @Volatile private var lastNativeBitrateSentKbps: Int? = null

    /** Sesión cuya `media_route` ya se declaró (SPEC-003 §4.1, CR-146). */
    @Volatile private var mediaRouteSession: String? = null

    /** `video_config` del drawer (SPEC-003 §4.1); solo tiene sentido en LAN. */
    private val sendVideoConfig: (Int?) -> Unit = { fallbackBitrate ->
        val settings = AndroidSettingsStore(getApplication()).load()
        network.send(
            if (fallbackBitrate == null) {
                settings.videoConfigLine()
            } else {
                settings.videoConfigLine(fallbackBitrate)
            },
        )
    }

    /** CR-087: «Nativa» (0/0) no fija resolución propia, así que el bitrate
     * sigue a la dimensión anunciada en `stream_start`. Función-propiedad por
     * el umbral de funciones de detekt. */
    private val adjustNativeBitrate: (Int, Int) -> Unit = { width, height ->
        val settings = AndroidSettingsStore(getApplication()).load()
        val target = bitrateForResolution(width, height)
        if ((settings.width == 0 && settings.height == 0) && target != lastNativeBitrateSentKbps) {
            lastNativeBitrateSentKbps = target
            sendVideoConfig(target)
        }
    }

    private val mediaSession =
        PairingMediaSession(
            PairingMediaDependencies(
                viewModelScope,
                machine,
                network,
                streamMachine,
                streamStats,
                { AndroidSettingsStore(getApplication()).load().videoConfigLine() },
                // CR-146: por BT la sesión no abre canal media.
                { btBridge.isActive },
            ),
            currentStreamState = { _streamState.value },
            setStreamState = { state -> _streamState.value = state },
            setMediaTransport = { isUdp -> _mediaTransport.value = isUdp },
        )

    /** Juegos compatibles y selección del plugin (SPEC-006 §5). */
    private val games: GameSelectionController =
        GameSelectionController(
            network = network,
            clearMediaForSelectionChange = { clearMediaForSelectionChange() },
        )
    val availableGames: StateFlow<List<GameInfo>> = games.availableGames
    val selectedGameId: StateFlow<String?> = games.selectedGameId
    val selectionRequest: SharedFlow<List<com.twinpad.android.app.wire.GameInfo>> = games.selectionRequest

    /** CR-142: canales operativos (BT HID listo, sesión Linked y su
     * medio) para el aviso del selector de transporte (SPEC-002 R25).
     * CR-150: Cemu con sesión LAN y Bluetooth elegido avisa de que los inputs
     * salen por la sesión, porque su Plugin no consume el HID del sistema. */
    val transportAvailability: StateFlow<TransportAvailability> =
        combine(btReadySource, _uiState, btBridge.active, games.selectedGameId) { btReady, state, btSession, gameId ->
            TransportAvailability(
                btReady = btReady,
                lanLinked = state is PairingUiState.Linked,
                btSession = btSession,
                sessionReceiver = gameId == CEMU_GAME_ID,
            )
        }.stateIn(
            viewModelScope,
            SharingStarted.WhileSubscribed(TRANSPORT_AVAILABILITY_STOP_MS),
            TransportAvailability(),
        )

    /** CR-038: demanda vigente del video de cámara emitida por Cemu
     * (`camera_request`); gobernada por el uso real del juego (HLE
     * `camera`). Se aplica solo con el juego "cemu" seleccionado. */
    private val _cameraRequested = MutableStateFlow<Boolean>(false)
    val cameraRequested: StateFlow<Boolean> = _cameraRequested

    /** CR-035/CR-175: demanda vigente del micrófono emitida por el Plugin
     * seleccionado (`mic_request`); gobernada por MICOpen/MICClose del HLE
     * `mic` en Cemu o por la interfaz de micrófono de libretro en RetroArch.
     * El teléfono solo graba con demanda activa (bajo demanda). */
    private val _micRequested = MutableStateFlow<Boolean>(false)
    val micRequested: StateFlow<Boolean> = _micRequested

    /** CR-044: demanda vigente del teclado del juego emitida por Cemu
     * (`keyboard_request`); el overlay IME del teléfono lo reemplaza al
     * overlay de escritura de Cemu. `null`/`on=false`: teclado cerrado. */
    private val _keyboardRequested = MutableStateFlow<KeyboardRequestMessage?>(null)
    val keyboardRequested: StateFlow<KeyboardRequestMessage?> = _keyboardRequested

    /** CR-053: métricas por etapa del pipeline de video del Plugin
     * (`video_stage_stats`, ventana de 5 s) para el HUD del stream.
     * `null`: sin ventana recibida o sesión cerrada. */
    private val _videoStageStats = MutableStateFlow<VideoStageStatsMessage?>(null)
    val videoStageStats: StateFlow<VideoStageStatsMessage?> = _videoStageStats

    /** CR-076 v2: consumo del HOST (CPU/GPU/RAM/FPS del juego) para los
     * gauges de la ventana de espera (`host_metrics` emite el server cada
     * 2 s). `null`: sin muestra recibida o sesión cerrada. */
    private val _hostMetrics = MutableStateFlow<HostMetrics?>(null)
    val hostMetrics: StateFlow<HostMetrics?> = _hostMetrics

    /** Audio del stream (SPEC-005 §5), ver [AudioSessionController]. */
    private val audio =
        AudioSessionController(audioMachine, playback, streamStats, ensurePhoneRoute = { applyPlaybackRoute() })
    val audioState: StateFlow<com.twinpad.android.app.audio.AudioState> = audio.audioState

    init {
        // Las líneas de sesión (video: 30 líneas/s de ~350 KB) se procesan
        // FUERA del hilo de UI: el parseo del JSON + el decode base64 en
        // Main congelaban toda la app (⚙ sin respuesta, video a ~1 fps
        // visible) mientras el HUD contaba los frames que sí llegaban.
        // Los StateFlow son thread-safe y la compose recomposición vive en
        // Main (ENG P10: el efecto pesado vive en el hilo correcto).
        viewModelScope.launch(Dispatchers.Default) {
            network.lines.collect { line ->
                // CR-144: en AUTO la LAN puede no existir (Wi-Fi apagado) aunque
                // el QR traiga canal BT. Un `null` es el fallo del intento LAN:
                // se abre el SPP y se reconecta por el loopback antes de
                // declarar E1. `claim()` retira el fallback antes de lanzar IO:
                // dos `null` seguidos no abren dos SPP.
                if (line == null) {
                    val fallback = autoFallback.claim()
                    if (fallback != null) {
                        Log.i("TwinpadBtSession", "LAN sin respuesta: reintento por BT")
                        viewModelScope.launch(Dispatchers.IO) {
                            retryOverBluetooth(fallback.btAddr, fallback.handshakeLine)
                        }
                        return@collect
                    }
                }
                // CR-055 HB2: el heartbeat vive en la máquina de estados.
                // La ruta de medios de U4 no debe tragarse el `ping`: el server
                // vence HB4 a los 15 s si la app no contesta y mata la sesión.
                // La ruta rápida de `type` evita tocar el payload de medios.
                when {
                    line != null && lineType(line) == "ping" -> {
                        // Diagnóstico CR-055 (sin token ni datos del payload:
                        // R3). Con esto la huella del logcat es definitiva:
                        // la línea aparece ⇔ la app con este build recibe
                        // el `ping` del server y lo ruta a la máquina.
                        Log.i("PairingVM", "ping recibido: se responderá con pong")
                        feed(PairingEvent.WireMessage(line))
                    }
                    // CR-130: el estado inicial puede llegar junto al
                    // `pair_ack`; se aplica aunque la UI aún no esté Linked.
                    line != null && lineType(line) == "virtual_pad_state" -> handleVirtualPadState(line)
                    _uiState.value is PairingUiState.Linked -> onStreamLine(line) // SPEC-003: tráfico de sesión
                    else -> {
                        feed(PairingEvent.WireMessage(line))
                    }
                }
            }
        }
        // SPEC-003 §6: marcar V2 si el stream se queda sin frames; SPEC-005
        // §6: A2 si el audio supera el jitter buffer (500 ms).
        viewModelScope.launch {
            while (true) {
                kotlinx.coroutines.delay(com.twinpad.android.app.wire.ProtocolConstants.STREAM_TICK_MS)
                val now = System.currentTimeMillis()
                val streamStatus = streamMachine.tick(now)
                if (streamStatus != _streamState.value.state) {
                    _streamState.value = _streamState.value.copy(state = streamStatus)
                }
                audio.tick(now)
            }
        }
    }

    /** SPEC-003: una línea de la fase de sesión (post-pair_ack).
     * Actualiza el estado del stream y publica el frame si aplica. */
    private fun onStreamLine(line: String?) {
        if (line == null) {
            onSessionDisconnected()
            return
        }
        declareMediaRoute()
        // La ruta rápida separa `type` sin parsear payloads grandes de medios,
        // una sola vez por línea.
        val type = lineType(line) ?: return
        when (type) {
            "games_available" -> {
                val decoded = GameListCodec.decode(line)
                decoded?.let(games::onGamesAvailable)
            }
            "game_selected" -> GameListCodec.selectedGameId(line)?.let(games::onGameSelected)
            "audio_start", "audio_chunk", "audio_stop" -> audio.handleLine(line, type)
            "stream_start", "stream_stop" -> handleStreamControlLine(line, type)
            "video_frame", "video_patch" -> streamStats.onFrameRejected()
            "rumble" -> RumbleCodec.decode(line)?.let(rumblePlayer::play)
            // CR-131: rumble que Steam/SO escriben al DualSense virtual.
            "rumble_motors" ->
                RumbleMotorsCodec.decode(line)?.let { rumblePlayer.playStrength(it.strong, it.weak) }
            // CR-130: el Servidor activó/apagó su mando virtual.
            "virtual_pad_state" -> handleVirtualPadState(line)
            "camera_request", "mic_request", "keyboard_request", "video_stage_stats", "host_metrics" ->
                handleRequestLine(line, type)
            else -> Unit
        }
    }

    /** Demandas vigentes del juego (CR-038 cámara, CR-035 micrófono, CR-044
     * teclado) y CR-053: HUD de etapas del pipeline de video del Plugin. */
    private val handleRequestLine: (String, String) -> Unit = { line, type ->
        when (type) {
            "camera_request" -> CameraRequestCodec.decode(line)?.let { _cameraRequested.value = it.on }
            "mic_request" -> MicRequestCodec.decode(line)?.let { _micRequested.value = it.on }
            "keyboard_request" -> handleKeyboardRequest(line)
            "video_stage_stats" ->
                VideoStageStatsCodec.decode(line)?.let { _videoStageStats.value = it }
            // CR-076 v2: consumo del HOST para la ventana de espera.
            "host_metrics" ->
                HostMetricsCodec.decode(line)?.let { _hostMetrics.value = it }
        }
    }

    /** CR-044: rama de `keyboard_request` delegada (detekt: complejidad de
     * `onStreamLine` y umbral de funciones); aplica la demanda vigente. */
    private val handleKeyboardRequest: (String) -> Unit = { line ->
        KeyboardRequestCodec.decode(line)?.let { _keyboardRequested.value = it }
    }

    /** CR-130: el mando virtual del Servidor suspende/rearma el HID local.
     * (Lambda, patrón de [handleKeyboardRequest]: detekt TooManyFunctions.) */
    private val handleVirtualPadState: (String) -> Unit = { line ->
        VirtualPadStateCodec.decode(line)?.let {
            gamepadSwitcher.setVirtualPadActive(it.on)
            // CR-131: al apagar el mando virtual se corta la vibración que
            // pudiera venir del DualSense virtual.
            if (!it.on) rumblePlayer.play(RumbleMessage(ByteArray(0)))
        }
    }

    private fun onSessionDisconnected() {
        clearStreamSession()
        games.clear()
        feed(PairingEvent.WireMessage(null))
    }

    private fun clearStreamSession() {
        mediaSession.clearForSessionEnd()
        streamMachine.reset()
        _streamState.value = StreamUiState()
        audio.reset()
        streamStats.reset()
        rumblePlayer.play(RumbleMessage(ByteArray(0)))
        // CR-087: la próxima sesión vuelve a anunciar la clase de resolución.
        lastNativeBitrateSentKbps = null
        _keyboardRequested.value = null
        _videoStageStats.value = null
        // CR-077: sin sesión viva NO hay muestra del HOST vigente; dejar el
        // valor anterior pintaría en los gauges una lectura congelada de la
        // sesión que acaba de terminar (el server deja de emitir al cortar).
        _hostMetrics.value = null
        _mediaTransport.value = null
        // CR-130: al terminar la sesión se restaura la política normal y el
        // perfil BT HID; el próximo `virtual_pad_state` lo suspenderá de nuevo.
        gamepadSwitcher.setVirtualPadActive(false)
    }

    private fun handleStreamControlLine(
        line: String,
        type: String,
    ) {
        when (type) {
            "stream_start" -> {
                val message =
                    runCatching { StreamCodec.decode(line) as? StreamMessage.Start }.getOrNull()
                if (message == null) {
                    streamStats.onFrameRejected()
                } else {
                    // CR-146: el vídeo solo existe en sesión LAN; sobre BT el
                    // canvas es «Nativa» y sigue la clase del `stream_start`.
                    mediaSession.onStreamStart(message, line)
                    adjustNativeBitrate(message.width, message.height)
                }
            }
            "stream_stop" -> {
                val message = runCatching { StreamCodec.decode(line) as? StreamMessage.Stop }.getOrNull()
                if (message == null) streamStats.onFrameRejected() else mediaSession.onStreamStop()
            }
        }
    }

    fun attachMediaSurface(surface: android.view.Surface?) = mediaSession.attachSurface(surface)

    /** Solicita la fuente seleccionada (ver [GameSelectionController]). */
    fun selectGame(gameId: String) = games.select(gameId)

    private fun clearMediaForSelectionChange() {
        mediaSession.clearForSessionEnd()
        streamMachine.reset()
        _streamState.value = StreamUiState()
        audio.reset()
        // CR-038/035: sin sesión no hay demanda vigente que gobierne la
        // cámara ni el micrófono del teléfono. CR-044: idem el teclado.
        _cameraRequested.value = false
        _micRequested.value = false
        _keyboardRequested.value = null
        _mediaTransport.value = null
    }

    /** Punto de entrada de la UI/capa Android hacia la máquina. */
    fun onEvent(event: PairingEvent) {
        // CR-108: con sesión viva el escaneo no abre un intento nuevo; queda
        // registrado para ejecutarse al terminar la sesión.
        if (event is PairingEvent.QrScanned && sessionAlive()) {
            pendingLink.saveQr(event.raw)
            _pendingLinkWaiting.value = true
            return
        }
        feed(event)
    }

    /** Líneas de sesión media enviadas por el teléfono hacia el Servidor
     * (CR-034: `camera_frame`; CR-035: `mic_chunk` solo con demanda vigente). */
    fun sendSessionLine(line: String) = network.send(line)

    /** Ajuste de calidad del video en caliente (menú de la app): pide al
     * server nueva resolución/bitrate para las próximas sesiones (CR-029:
     * sin fps — el server emite según el ritmo del juego; v1: el server
     * lo aplica al re-anunciar; la sesión vigente continúa). */
    fun onStreamSettingsChanged(
        settings: com.twinpad.android.app.ui.AndroidSettings =
            AndroidSettingsStore(getApplication()).load(),
    ) {
        AndroidSettingsStore(getApplication()).save(settings)
        // CR-087: un envío explícito del drawer rearma el ajuste de «Nativa».
        lastNativeBitrateSentKbps = null
        sendVideoConfig(null)
    }

    /** SPEC-004 §7: un cambio de la superficie táctil genera un
     * `input_report`; el transporte lo decide HandoverPolicy (CR-059):
     * LAN si la sesión está Linked, si no el canal BT si está operativo;
     * en H0 los controles no envían (§6). El `seq` lo asigna la máquina
     * del gamepad (R2). */
    fun setAudioVolume(volume: Float) = audio.setVolume(volume)

    fun onGamepadInput(report: InputReport) {
        val updated = gamepad.onElementChanged(report)
        if (updated != null) {
            updated.motion?.takeIf { updated.seq % GYRO_LOG_REPORT_INTERVAL == 0 }?.let { motion ->
                Log.i(
                    GYRO_LOG_TAG,
                    "stage=android seq=${updated.seq} timestamp_us=${motion.timestampUs} " +
                        "accel=${motion.accel.joinToString(",")} gyro=${motion.gyro.joinToString(",")}",
                )
            }
            sendInputReport(gamepadSwitcher, network, updated)
        }
    }

    /** CR-059: resultado del permiso BT pedido en caliente por el failover.
     * (Lambda, patrón de [armGamepadChannel]: detekt TooManyFunctions.) */
    val onBluetoothPermissionResult: (Boolean) -> Unit = { granted ->
        if (granted) {
            gamepadSwitcher.onPermissionGranted()
        } else {
            Log.i("TwinpadBt", "bt-hid: BLUETOOTH_CONNECT denegado; sin canal BT")
        }
    }

    /** Resultado del permiso de cámara confirmado por el SO (SPEC-002 §8.1). */
    fun onCameraPermissionResult(granted: Boolean) {
        val event = if (granted) PairingEvent.CameraGranted else PairingEvent.CameraDenied
        feed(event)
    }

    /** La app fue a segundo plano (SPEC-002 §8.3): aborto limpio. */
    fun onAppBackgrounded() = feed(PairingEvent.AppBackgrounded)

    /** Vinculaciones guardadas, para la columna de dispositivos. */
    internal fun savedLinks(): List<SavedLink> = savedLinks.all()

    /** Identificador de la vinculación actualmente conectada (si la hay). */
    fun activeSessionId(): String? = (_uiState.value as? PairingUiState.Linked)?.sessionId

    /** Conecta a un dispositivo guardado: reanuda con `pair_resume`. Con una
     * sesión viva el enlace se registra y se ejecuta cuando esta termine
     * (CR-134), sin interrumpir la sesión activa. */
    fun connectSavedLink(sessionId: String) {
        if (sessionAlive()) {
            pendingLink.saveSavedDevice(sessionId)
            _pendingLinkWaiting.value = true
            return
        }
        // Tras un error la máquina está en U5 y `resumeFromLink` solo acepta
        // Idle: igual que «Reintentar», se limpia el error antes de conectar.
        if (_uiState.value is PairingUiState.Failure) feed(PairingEvent.Retry)
        savedLinks.connect(sessionId)
    }

    /** Olvida un dispositivo guardado (fila inactiva). */
    fun forgetSavedLink(sessionId: String) = savedLinks.forget(sessionId)

    /** CR-094 §2.3: Desconectar (sesión activa) cierra la sesión y quita la
     * vinculación local, para que al reabrir la app no se reanude lo que el
     * usuario desconectó a propósito. */
    fun onDisconnectRequested() {
        val active = activeSessionId()
        if (active != null) {
            savedLinks.forget(active)
        } else {
            // CR-102/CR-149: primero la máquina sale de la sesión y después se
            // cierra el socket (lo hace `Effect.Disconnect`). Al revés, el EOF
            // del cierre se procesa como caída y programa un `pair_resume`
            // espurio que el usuario no pidió.
            feed(PairingEvent.Cancelled)
        }
    }

    /** Abre BT una sola vez después de fallar LAN en AUTO y reenvía el Handshake.
     * Bloquea: solo se invoca desde IO. (Propiedad de función: detekt
     * TooManyFunctions.) */
    private val retryOverBluetooth: (String, String?) -> Unit = { btAddr, handshakeLine ->
        val localPort = btBridge.start(btAddr)
        if (localPort != null) {
            network.connect(BtSessionBridge.LOOPBACK, localPort, handshakeLine)
        } else {
            feed(PairingEvent.WireMessage(null))
        }
    }

    @Synchronized
    private fun feed(event: PairingEvent) {
        val effects = machine.onEvent(event)
        _uiState.value = machine.state
        // CR-149: el fallback BT vale solo para el intento en curso. Con el
        // Handshake completado se desarma, así una caída de la sesión sigue el
        // camino de HB5 en vez de abrir un SPP con un Handshake consumido
        // (SPEC-012 R5/R9).
        if (_uiState.value is PairingUiState.Linked) autoFallback.clear()
        runPendingLink()
        if (_uiState.value is PairingUiState.Linked) {
            // CR-055 HB5: en U4 el watchdog de silencio (15 s sin ninguna línea)
            // declara la conexión terminada; el pong mantiene viva la sesión.
            network.armSessionWatchdog()
            savedLinks.remember(_uiState.value as PairingUiState.Linked) // CR-094
        }
        // CR-056 (U6): el temporizador de reanudación vive mientras U6.
        scheduleResumeLoop()
        armGamepadChannel()
        effects.forEach(executeEffect)
    }

    /** CR-108: al quedarse sin sesión se ejecuta el enlace que esperaba.
     * (Lambda, patrón de [handleKeyboardRequest]: detekt TooManyFunctions.) */
    private val runPendingLink: () -> Unit = {
        val pending = pendingLink.takeWhenSessionEnded(sessionAlive())
        if (pending != null) {
            _pendingLinkWaiting.value = false
            // La sesión pudo terminar en U5 (caída): se vuelve a Idle igual que
            // «Reintentar» antes de iniciar el enlace guardado (CR-108 §6).
            if (_uiState.value is PairingUiState.Failure) feed(PairingEvent.Retry)
            when (pending) {
                is PendingLinkRequest.Qr -> feed(PairingEvent.QrScanned(pending.payload))
                is PendingLinkRequest.SavedDevice -> savedLinks.connect(pending.sessionId)
            }
        }
    }

    /** U4 vinculado o U6 reconectando: todavía hay sesión viva. */
    val sessionAlive: () -> Boolean = {
        _uiState.value is PairingUiState.Linked || _uiState.value is PairingUiState.Reconnecting
    }

    /** Temporizador U6 (CR-056, SPEC-001 §8.2): mientras la máquina esté en
     * «Reconectando», alimenta [PairingEvent.ResumeTick] con el tiempo desde
     * la caída. Primer intento inmediato; reintento cada 2 s dentro de la
     * ventana de retención del servidor (60 s). Al salir de U6 (pair_ack
     * successful o ventana vencida) el bucle muere solo.
     * (Lambda, patrón de [handleKeyboardRequest]: detekt TooManyFunctions.) */
    private val scheduleResumeLoop: () -> Unit = {
        val inResume = _uiState.value is PairingUiState.Reconnecting
        if (inResume && resumeJob == null) {
            val droppedAt = SystemClock.elapsedRealtime()
            resumeJob =
                viewModelScope.launch(Dispatchers.IO) {
                    while (true) {
                        val stateNow = _uiState.value
                        if (stateNow !is PairingUiState.Reconnecting) break
                        feed(PairingEvent.ResumeTick(SystemClock.elapsedRealtime() - droppedAt))
                        delay(RESUME_RETRY_MS)
                    }
                }
        } else if (!inResume) {
            resumeJob?.cancel()
            resumeJob = null
        }
    }

    /** CR-056: trabajo vivo del temporizador de reanudación U6. */
    @Volatile private var resumeJob: kotlinx.coroutines.Job? = null

    /** SPEC-004 §6 H0→H1: arma el canal del gamepad con salida por la ruta
     * vigente (LAN de la sesión, o el canal BT del switcher sin LAN); si no
     * hay ruta, resulta H0 y los controles dejan de enviar (§6 H1→H0).
     * (Lambda, patrón de [handleKeyboardRequest]: detekt TooManyFunctions.) */
    private val armGamepadChannel: () -> Unit = {
        val linked = _uiState.value is PairingUiState.Linked
        val ready = linked || gamepadSwitcher.isBtReady()
        if (gamepad.state == GamepadState.OFFLINE) {
            if (ready) {
                // CR-120: el reporte inicial sale por la misma ruta única.
                gamepad.onChannelReady()?.let { sendInputReport(gamepadSwitcher, network, it) }
            }
        } else if (!ready) {
            gamepad.onChannelDown() // §6 H1→H0: sin LAN ni BT los controles dejan de enviar
        }
    }

    /** CR-146 (SPEC-002 R26) / CR-148: medio real de los `input_report` — el
     * canal de la sesión (SPP = BT) o la ruta HID que elige `HandoverPolicy`.
     * No es la preferencia del drawer: si el canal elegido no está operativo,
     * la ruta vigente manda (CR-142). `AUTO` nunca es un resultado. */
    val inputsTransport: () -> TransportMode? = {
        inputsTransportMode(btBridge.isActive, gamepadSwitcher.route())
    }

    /** CR-146 (SPEC-003 §4.1): declara una vez por sesión qué transporte
     * consume medios. Con el canal SPP activo la sesión es BT y el Servidor
     * no emite audio ni vídeo para ella; si no, la ruta es LAN. */
    private val declareMediaRoute: () -> Unit = {
        val linked = _uiState.value as? PairingUiState.Linked
        if (linked != null && mediaRouteSession != linked.sessionId) {
            mediaRouteSession = linked.sessionId
            val route = if (btBridge.isActive) "bt" else "lan"
            network.send("{\"type\":\"media_route\",\"route\":\"$route\"}")
        }
    }

    /** Ejecuta los [Effect]s de la máquina en orden (DES-002 §4).
     * (Lambda, patrón de [handleKeyboardRequest]: detekt TooManyFunctions.) */
    private val executeEffect: (Effect) -> Unit = { effect ->
        when (effect) {
            is Effect.RequestCamera ->
                if (
                    ContextCompat.checkSelfPermission(
                        getApplication(),
                        android.Manifest.permission.CAMERA,
                    ) == PackageManager.PERMISSION_GRANTED
                ) {
                    feed(PairingEvent.CameraGranted) // R2: solo pide si falta
                } else {
                    _cameraEffects.tryEmit(effect) // Activity lanza el diálogo del SO
                }

            is Effect.Connect -> {
                val btAddr = effect.btAddr
                val overBt = btAddr != null && transportMode.value == TransportMode.BLUETOOTH
                // Configurar sincrónicamente antes de lanzar la conexión: un
                // rechazo rápido de LAN puede emitir `null` antes de que corra IO.
                autoFallback.arm(
                    if (!overBt && transportMode.value == TransportMode.AUTO) btAddr else null,
                    effect.handshakeLine,
                )
                // CR-057 (SPEC-009 §6): la conexión pasa por el resolver en
                // cada intento (also en la reanudación CR-056). Falla del
                // resolver con timeout = señal E1 determinista.
                viewModelScope.launch(Dispatchers.IO) {
                    // CR-144 (SPEC-012 R3): con medio Bluetooth y `b` en el QR,
                    // la sesión va por SPP; el wire y los timeouts no cambian.
                    Log.i(
                        "TwinpadBtSession",
                        "conexión: medio=${if (overBt) "BT" else "LAN"} bt=${btAddr ?: "-"} " +
                            "modo=${transportMode.value} host=${effect.addr}:${effect.port}",
                    )
                    if (overBt) {
                        autoFallback.clear()
                        val localPort = btBridge.start(btAddr)
                        Log.i("TwinpadBtSession", "canal SPP local puerto=$localPort")
                        if (localPort != null) {
                            network.connect(BtSessionBridge.LOOPBACK, localPort)
                        } else {
                            // BT-2: sin enlace no hay servidor alcanzable (E1).
                            feed(PairingEvent.WireMessage(null))
                        }
                    } else {
                        val target = collaborators.resolveServerHost(effect.addr, effect.port)
                        val fallback = autoFallback.claim()
                        if (target != null) {
                            network.connect(target.first, target.second)
                        } else if (fallback != null) {
                            retryOverBluetooth(fallback.btAddr, fallback.handshakeLine)
                        } else {
                            feed(PairingEvent.WireMessage(null))
                        }
                    }
                }
            }
            is Effect.SendLine -> network.send(effect.line)
            is Effect.Disconnect -> {
                autoFallback.clear()
                btBridge.stop()
                network.disconnect()
            }
            is Effect.StartCamera, is Effect.StopCamera, is Effect.ShowError ->
                _cameraEffects.tryEmit(effect)
        }
    }

    init {
        // CR-094: reconexión automática al abrir la app. Va al final de la clase:
        // `feed` usa los lambdas de arriba, que deben estar inicializados antes.
        savedLinks.resumeLast() // CR-094: reanuda la última vinculación guardada
        gamepadSwitcher.startChannel(getApplication()) // prueba BT: canal HID al abrir
    }

    /** CR-115: mientras el teléfono tenga una salida Bluetooth, el audio de
     * la sesión se reproduce en su altavoz para que el PC no suene como
     * bocina. Sin Bluetooth se deja la salida que elija el sistema. */
    val applyPlaybackRoute: () -> Unit = {
        applyPhoneAudioRoute(audioManager) { device -> playback.setOutputDevice(device) }
    }

    /** CR-059: el perfil BT se libera en `onCleared`, que corre al destruir la Activity. */
    override fun onCleared() {
        resumeJob?.cancel()
        mediaSession.close()
        playback.release()
        btBridge.stop()
        network.shutdown()
        // CR-059: liberar el perfil BT HID si quedó armado.
        gamepadSwitcher.shutdown()
    }

    companion object {
        /** CR-056 (U6): reintento de `pair_resume` cada 2 000 ms (el primer
         * intento es inmediato); la ventana de retención del servidor es de
         * 60 000 ms (SPEC-001 §8.2) — el pacing es de la VM, el límite lo
         * impone [PairingEvent.ResumeTick]. */
        const val RESUME_RETRY_MS: Long = 2_000L

        /** CR-128/CR-150: `game_id` del Plugin Cemu, que sólo consume el
         * `input_report` de la sesión (LAN o canal SPP), nunca el HID. */
        private const val CEMU_GAME_ID = "cemu"

        /** Factory de producción: colaboradores con descubrimiento real. */
        fun factory(application: Application): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    require(modelClass.isAssignableFrom(PairingViewModel::class.java)) {
                        "Clase de ViewModel no soportado: ${modelClass.name}"
                    }
                    // CR-057 (SPEC-009): resolver NsdManager real; IP literal directa.
                    val discovery =
                        com.twinpad.android.app.pairing.network.ServerDiscovery(application)
                    return modelClass.cast(
                        PairingViewModel(
                            application,
                            PairingCollaborators(
                                resolveServerHost = { host, port ->
                                    discovery.resolveServer(host, port)
                                },
                            ),
                        ),
                    )
                }
            }
    }
}

/** CR-120: una sola ruta por reporte. Además de BT, enviar el mismo reporte
 * por LAN duplicaba el mando: Steam/SO aplicaba el HID Bluetooth y Cemu el
 * snapshot del plugin (dos gamepads a la vez). */
private fun sendInputReport(
    switcher: GamepadBtSwitcher,
    network: TcpPairingClient,
    report: InputReport,
) {
    when (switcher.route()) {
        InputTransport.BT -> switcher.sendOverBt(report)
        InputTransport.LAN -> network.send(InputCodec.encode(report))
        InputTransport.NONE -> Unit
    }
}

/** Ruta rápida: extrae el valor de `"type"` sin parsear todo el JSON
 * (una línea de video puede medir 500 KB; parsearla dos veces —audio y
 * video— con kotlinx.serialization costaba el doble de CPU). */
private fun lineType(line: String): String? {
    val marker = "\"type\":\""
    val start = line.indexOf(marker)
    if (start < 0) return null
    val rest = line.substring(start + marker.length)
    return rest.substringBefore('"')
}
