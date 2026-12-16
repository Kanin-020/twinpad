//! Detección de juego con SDK Twinpad — SPEC-006 §4/§5 (ADR-008).
//!
//! Dos mensajes con codec estricto (desviación → E4):
//! - `game_announce`: juego → server por el canal IPC (TCP localhost, la
//!   conexión viva es el anuncio vivo — ADR-008).
//! - `game_frame`: juego → server por el canal IPC: un Framebuffer de su
//!   Segunda pantalla (REQ-006 AC-2) que alimenta el Stream de SPEC-003.
//! - `games_available`: server → app por la sesión de SPEC-001 (§5), cada
//!   vez que la lista de juegos vivos cambia.
//! - `virtual_pad_state`: server → app (CR-130), estado del DualSense
//!   virtual para que Android elija la ruta LAN y suspenda su HID local.
//!
//! Los parámetros del Framebuffer (`w`/`h`/`fmt`, 16–3840×16–2160, rgb8/gray8)
//! y su validación son los de SPEC-003 §4 (`core::stream`), sin duplicación:
//! este módulo solo define el sobre IPC y su orden por `gfn` (cfr. `fn` de
//! SPEC-003 §4: orden exclusivo del frame dentro del stream de la app).

use crate::error::{PairError, PairResult};
use crate::stream::{FrameFormat, validate_dims};
use base64::Engine as _;
use serde::Deserialize;
use serde::Serialize;

/// Capacidades declarables por un juego (SPEC-006 §4; subconjunto válido).
pub const CAPABILITIES: [&str; 4] = [
    "second_screen",
    "audio",
    "input_consumption",
    "touch_consumption",
];

/// Límites de los campos del anuncio (SPEC-006 §4).
pub const GAME_ID_MAX: usize = 64;
pub const GAME_NAME_MAX: usize = 128;

/// Límites de los Framebuffers del stream (SPEC-003 §4), aplicados también
/// a `game_frame` (el server los re-empaqueta como `video_frame`).
// CR-053: nombres canónicos de etapa/evento de `video_stage_stats`
// (specular al log `[TwinpadPerf]` de Cemu, DES-004 §7.4).
pub const VIDEO_STAGE_NAMES: [&str; 10] = [
    "readback_copy",
    "readback_ready",
    "pixel_convert",
    "scale",
    "i420_convert",
    "hardware_encoder",
    "openh264",
    "encode_pipeline",
    "base64_json",
    "ipc_send",
];

/// CR-053: nombres canónicos de evento del pipeline de video del Plugin.
pub const VIDEO_EVENT_NAMES: [&str; 8] = [
    "drc_callback",
    "capture_accepted",
    "readback_queued",
    "readback_completed",
    "readback_slot_busy",
    "frame_queued",
    "frame_encoded",
    "frame_sent",
];

/// Ventana de muestreo válida de `video_stage_stats` (CR-053): 10 s de
/// tope (el plugin muestrea cada 5 s) y 10 ms de piso (ventana degenerada).
pub const VIDEO_STAGE_WINDOW_MAX_MS: u32 = 10_000;
pub const VIDEO_STAGE_WINDOW_MIN_MS: u32 = 10;

/// CR-053: techo de muestras por etapa/evento en la ventana (60 fps × 10 s
/// con margen para etapas por-bytes como `readback_copy`).
pub const VIDEO_STAGE_COUNT_MAX: u32 = 100_000;

pub const GAME_FRAME_MIN_DIM: u16 = crate::stream::MIN_DIM;
pub const GAME_FRAME_MAX_WIDTH: u16 = crate::stream::MAX_WIDTH;

/// CR-075: par (w,h) opcional de `video_stage_stats` todo-o-nada dentro del
/// rango real de stream (CR-030/SPEC-003: 16–3840×16–2160) tanto para la
/// resolución de entrada como la de salida; la ausencia de ambas es válida
/// (plugins CR-053 sin detalles). Un 0 no es resolución reportable.
fn video_stats_dims_valid(w: Option<u16>, h: Option<u16>) -> bool {
    match (w, h) {
        (Some(w), Some(h)) => {
            (GAME_FRAME_MIN_DIM..=GAME_FRAME_MAX_WIDTH).contains(&w)
                && (GAME_FRAME_MIN_DIM..=GAME_FRAME_MAX_HEIGHT).contains(&h)
        }
        (None, None) => true,
        _ => false,
    }
}
pub const GAME_FRAME_MAX_HEIGHT: u16 = crate::stream::MAX_HEIGHT;

/// Un juego compatible vivo (SPEC-006 §4), tal como viaja en la lista.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct GameInfo {
    /// 1–64 chars `[a-z0-9_.-]`, único entre juegos vivos.
    pub game_id: String,
    /// 1–128 chars legibles.
    pub game_name: String,
    /// Subconjunto de [`CAPABILITIES`]; vacío válido (§10).
    #[serde(default)]
    pub capabilities: Vec<String>,
}

/// Mensajes de detección de juego (SPEC-006 §4/§5). `type` discriminante wire.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum GameMsg {
    /// juego → server (canal IPC, ADR-008): anuncio al arrancar (§7 paso 1).
    #[serde(rename = "game_announce")]
    GameAnnounce {
        /// Identificación del juego.
        #[serde(flatten)]
        game: GameInfo,
    },
    /// server → app (sesión SPEC-001): lista de juegos compatibles vivos
    /// (§5/§7 paso 3); se reenvía completa ante cada cambio.
    #[serde(rename = "games_available")]
    GamesAvailable {
        /// Juegos vivos ordenados por `game_id`.
        games: Vec<GameInfo>,
    },
    /// Android → server (sesión autenticada): selección por sesión.
    #[serde(rename = "game_select")]
    GameSelect { game_id: String },
    /// server → Android (sesión autenticada): confirmación de selección.
    #[serde(rename = "game_selected")]
    GameSelected { game_id: String },
    /// juego → server (canal IPC, ADR-008): Framebuffer del juego para la
    /// Segunda pantalla (REQ-006 AC-2). El server lo re-empaqueta como
    /// `video_frame` de SPEC-003 hacia la app con `fn` propio.
    #[serde(rename = "game_frame")]
    GameFrame {
        /// Número de frame: monotónico creciente desde 0 por conexión (§4
        /// de SPEC-003: "empieza en 0 en cada stream; nunca se repite").
        gfn: u64,
        /// Ancho en píxeles (16–3840, SPEC-003 §4).
        w: u16,
        /// Alto en píxeles (16–2160, SPEC-003 §4).
        h: u16,
        /// Formato del Framebuffer (SPEC-003 §4: `rgb8` v1).
        fmt: FrameFormat,
        /// Timestamp monotónico desde el inicio del encoder (solo H.264, CR-015).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        ts_capture_us: Option<u64>,
        /// Indica si la access unit H.264 es IDR (solo H.264, CR-015).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        idr: Option<bool>,
        /// Framebuffer crudo o access unit en base64url.
        data: String,
    },
    /// juego → server → Android (CR-033): patrón de vibración de
    /// `VPADControlMotor`. `length` = bytes del patrón (0 = parar); `data`
    /// es el patrón en base64url de exactamente `length` bytes.
    #[serde(rename = "rumble")]
    Rumble { length: u8, data: String },
    /// Android → server → Cemu (CR-034): access unit H.264 de la cámara
    /// frontal del teléfono, 320x240. `data` es base64url no vacío.
    #[serde(rename = "camera_frame")]
    CameraFrame {
        w: u16,
        h: u16,
        ts_capture_us: u64,
        idr: bool,
        data: String,
    },
    /// juego → server → Android (CR-038): demanda vigente del video de la
    /// cámara del teléfono. `on` true cuando el juego abrió instancias de
    /// cámara HLE y false al cerrarlas; el envío de `camera_frame` pasa a
    /// estar gobernado por este mensaje.
    #[serde(rename = "camera_request")]
    CameraRequest {
        /// true: abrir la cámara del teléfono; false: detenerla.
        on: bool,
    },
    /// Android → server → Cemu (CR-035): PCM s16le mono 32 kHz del
    /// micrófono del teléfono hacia la API de micrófono HLE `mic` del
    /// GamePad. `data` es base64url de exactamente 2·`samples` bytes,
    /// no vacío.
    #[serde(rename = "mic_chunk")]
    MicChunk {
        /// Muestras s16 de este chunk (2 bytes por muestra).
        samples: u16,
        /// PCM s16le little-endian mono en base64url.
        data: String,
    },
    /// juego → server → Android (CR-035): demanda vigente del micrófono
    /// del teléfono. `on` true cuando el juego abrió el micrófono HLE
    /// `mic` y false al cerrarlo; la captura del teléfono pasa a estar
    /// gobernada por este mensaje.
    #[serde(rename = "mic_request")]
    MicRequest {
        /// true: abrir el micrófono del teléfono; false: detenerlo.
        on: bool,
    },
    /// juego → server → Android (CR-044): demanda vigente del teclado
    /// de la pantalla (swkbd). `on` true cuando el teclado HLE apareció
    /// y false al desaparecer; `text` es el texto vigente en base64url
    /// UTF-8 (solo con `on` true) y `max_length` el techo de caracteres
    /// que acepta el juego (solo con `on` true, 1–4096).
    #[serde(rename = "keyboard_request")]
    KeyboardRequest {
        /// true: abrir el teclado del teléfono; false: desaparecer.
        on: bool,
        /// Texto vigente del form en base64url UTF-8 (vacío con `on` false).
        /// `None`/ausente equivale a texto vacío (campo admitido solo con `on` true).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        text: Option<String>,
        /// Techo de caracteres que acepta el juego (1–4096; solo con `on` true).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        max_length: Option<u16>,
    },
    /// Android → server → Cemu (CR-044): texto del teclado del teléfono.
    /// `action` es la transición pedida y `text` el texto completo del
    /// form en base64url UTF-8 (vacío permitido con `update` para borrar
    /// todo; `confirm`/`cancel` lo exigen exactamente vacío).
    #[serde(rename = "keyboard_input")]
    KeyboardInput {
        /// Transición pedida al teclado del juego.
        action: KeyboardAction,
        /// Texto completo del form en base64url UTF-8 (puede quedar vacío
        /// con `update` para dejar el form sin texto).
        text: String,
    },
    /// Android → server → Cemu (CR-126): lectura NFC de un Amiibo desde el
    /// teléfono. `present:true` monta el tag virtual; `present:false` lo
    /// retira. El teléfono solo lee: nunca escribe el tag físico.
    #[serde(rename = "amiibo_tag")]
    AmiiboTag {
        /// true: tag leído y presente; false: tag retirado.
        present: bool,
        /// UID NTAG215 de 7 bytes en 14 hex minúscula (solo con `present:true`).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        uid: Option<String>,
        /// Volcado NTAG215 completo (540 B) en base64url (solo con `present:true`).
        #[serde(skip_serializing_if = "Option::is_none", default)]
        data: Option<String>,
    },
    /// juego → server (canal media binario, CR-054): handshake que precede
    /// a todos los frames binarios de una conexión media del Plugin.
    /// Reemplaza en ese canal al primer `game_frame` NDJSON de ADR-008,
    /// que queda como fallback.
    #[serde(rename = "game_media_start")]
    GameMediaStart {
        /// Identificación del juego que abre el canal.
        game_id: String,
    },
    /// juego → server → Android (CR-053): métricas por etapa del pipeline
    /// de video del Plugin en la ventana de muestreo, para el HUD del
    /// teléfono. Consulta DES-004 §7.4: los promedios/máximos por etapa
    /// arrive al teléfono sin tocar el log de Cemu.
    #[serde(rename = "video_stage_stats")]
    VideoStageStats {
        /// Ventana cubierta en milisegundos (10–10000).
        window_ms: u32,
        /// Etapas con actividad en la ventana (a lo más las del catálogo).
        stages: Vec<VideoStageStat>,
        /// Eventos de flujo con actividad en la ventana.
        events: Vec<VideoStageEvent>,
        /// CR-075: backend del encoder activo en la ventana (`true` =
        /// hardware). Opcional: los plugins CR-053 no lo envían.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hw: Option<bool>,
        /// CR-075: resolución de entrada del pipeline (fuente del juego,
        /// pre-escala), en px. Par todo-o-nada (CR-030 techo 16–3840×16–2160).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        in_w: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        in_h: Option<u16>,
        /// CR-075: resolución de salida (post-escala, lo que viaja al stream).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        out_w: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        out_h: Option<u16>,
    },
    /// server → Android (CR-076 v2): consumo del HOST (la PC que corre el
    /// server) para los gauges de la ventana de espera del teléfono. La
    /// CPU/RAM vienen de `/proc`; la GPU del driver si el host la expone
    /// (`None` si no); `game_fps` es la tasa de publicación del juego
    /// seleccionado (gfn/segundo del Plugin vivo; `None` sin juego o sin
    /// frames frescos). Emisión periódica (2 s), no persistida.
    #[serde(rename = "host_metrics")]
    HostMetrics {
        /// % de uso total de CPU del host (0–100).
        cpu_percent: u8,
        /// % de busy del driver de GPU (0–100); ausente si no se conoce.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gpu_percent: Option<u8>,
        /// RAM usada del host en MB (≤ `ram_total_mb`).
        ram_used_mb: u32,
        /// RAM total del host en MB (≥1).
        ram_total_mb: u32,
        /// FPS de publicación del juego seleccionado (≥0); ausente si no
        /// hay juego vivo seleccionado o frames frescos.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        game_fps: Option<f32>,
        /// Temperatura del chip de CPU del host en °C enteros del hwmon
        /// (`k10temp`/`zenpower`/`coretemp`); ausente si el host no lo
        /// expone (CR-085).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cpu_temp_c: Option<u8>,
        /// Temperatura del chip de GPU del host en °C int (`amdgpu` u
        /// otro hwmon gráfico); ausente si el host no lo expone (CR-085).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gpu_temp_c: Option<u8>,
        /// VRAM usada del host en MiB; ausente junto con total si DRM no
        /// expone el par o la lectura es incoherente (CR-086).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vram_used_mb: Option<u32>,
        /// VRAM total del host en MiB; presente solo junto con usada y ≥1
        /// (CR-086).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        vram_total_mb: Option<u32>,
    },
    /// Server → Android (CR-130): estado vigente del DualSense virtual del Servidor.
    #[serde(rename = "virtual_pad_state")]
    VirtualPadState {
        /// true cuando el dispositivo HID virtual está creado y activo.
        on: bool,
    },
    /// Server → Android (CR-131): intensidades del rumble del DualSense
    /// virtual, leídas del output report USB del host. `strong` es el motor
    /// izquierdo y `weak` el derecho; `0/0` detiene la vibración.
    #[serde(rename = "rumble_motors")]
    RumbleMotors { strong: u8, weak: u8 },
    /// Plugin → Server (CR-218): estado de captura del táctil. Solo vale para
    /// Plugins que anunciaron `touch_consumption`; con `on:true` el Servidor
    /// no espeja el touchpad del DualSense virtual (lo consume el Plugin) y con
    /// `on:false` el espejo es completo (el toque vuelve a ser touchpad).
    #[serde(rename = "input_capture")]
    InputCapture { on: bool },
}

/// CR-053: métrica agregada de una etapa del pipeline de video del Plugin.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct VideoStageStat {
    /// Nombre canónico de [`VIDEO_STAGE_NAMES`].
    pub stage: String,
    /// Muestras de la etapa en la ventana (≥1). Cada muestra es una
    /// ejecución del tramo medido (por frame o por access unit).
    pub count: u32,
    /// Promedio de duración en µs (≥0, ≤ `max_us`).
    pub avg_us: u32,
    /// Máximo de la ventana en µs (≥ `avg_us`).
    pub max_us: u32,
}

/// CR-053: contador agregado de un evento de flujo del pipeline de video.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct VideoStageEvent {
    /// Nombre canónico de [`VIDEO_EVENT_NAMES`].
    pub event: String,
    /// Ocurrencias en la ventana (≥1).
    pub count: u32,
}

/// Transición pedida por un `keyboard_input` (CR-044).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyboardAction {
    /// Sustituir el texto del form (equivale a escribir y/o borrar).
    Update,
    /// Aceptar el texto (botón OK del juego).
    Confirm,
    /// Descartar el teclado sin aceptar.
    Cancel,
}

/// Techo de porcentaje de `host_metrics` (CR-076 v2): CPU y GPU son 0–100.
pub const HOST_METRICS_PERCENT_MAX: u8 = 100;

/// Geometría fija de la cámara del teléfono enviada a Cemu (CR-034).
pub const CAMERA_WIDTH: u16 = 320;
pub const CAMERA_HEIGHT: u16 = 240;

/// Techo de caracteres del form del teclado HLE (CR-044): igual que la
/// constante del buffer del swkbd de Cemu.
pub const KEYBOARD_MAX_LENGTH: u16 = 4096;

/// Máximo de bytes del texto UTF-8 en un `keyboard_input` (base64url).
pub const KEYBOARD_TEXT_MAX_BYTES: usize = 2048;

/// Máximo de bytes de un patrón de vibración (`VPADControlMotor`, CR-033).
pub const RUMBLE_MAX_BYTES: u8 = 120;

/// Muestras s16 máximo por chunk de micrófono: 1 s a 32 kHz (CR-035).
pub const MIC_MAX_SAMPLES: u16 = 32000;

/// Muestras s16 mínimo por chunk de micrófono: 1 ms a 32 kHz (CR-035).
pub const MIC_MIN_SAMPLES: u16 = 32;

/// Bytes del volcado NFC completo de un NTAG215 (135 páginas × 4 B, CR-126).
pub const AMIIBO_DUMP_BYTES: usize = 540;

/// Longitud en hex del UID NTAG215 de 7 bytes (CR-126).
pub const AMIIBO_UID_HEX_CHARS: usize = 14;

impl GameMsg {
    /// Serializa a su línea NDJSON canónica (sin `\n` final).
    pub fn encode(&self) -> PairResult<String> {
        serde_json::to_string(self).map_err(|_| PairError::MalformedMessage)
    }

    /// Decodifica y valida una línea NDJSON; desviación de §4 → E4.
    pub fn decode(line: &str) -> PairResult<Self> {
        let msg: Self = serde_json::from_str(line).map_err(|_| PairError::MalformedMessage)?;
        msg.validate()?;
        Ok(msg)
    }

    /// Valida rangos y formato de los campos (§4/§9).
    fn validate(&self) -> PairResult<()> {
        match self {
            // CR-054: el handshake del canal media solo declara el juego;
            // la pertenencia a una sesión viva la valida el server con su registro.
            GameMsg::GameMediaStart { game_id } => validate_game_id(game_id),
            GameMsg::GameAnnounce { game } => validate_game(game),
            GameMsg::GamesAvailable { games } => {
                for game in games {
                    validate_game(game)?;
                }
                Ok(())
            }
            GameMsg::GameSelect { game_id } | GameMsg::GameSelected { game_id } => {
                validate_game_id(game_id)
            }
            GameMsg::CameraFrame { w, h, data, .. } => {
                if *w != CAMERA_WIDTH || *h != CAMERA_HEIGHT || data.is_empty() {
                    return Err(PairError::MalformedMessage);
                }
                base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(data)
                    .map_err(|_| PairError::MalformedMessage)?;
                Ok(())
            }
            GameMsg::Rumble { length, data } => {
                if *length > RUMBLE_MAX_BYTES {
                    return Err(PairError::MalformedMessage);
                }
                let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(data)
                    .map_err(|_| PairError::MalformedMessage)?;
                if decoded.len() != usize::from(*length) {
                    return Err(PairError::MalformedMessage);
                }
                Ok(())
            }
            // CR-038/CR-130: flags wire booleanos estrictos.
            GameMsg::CameraRequest { .. }
            | GameMsg::MicRequest { .. }
            | GameMsg::VirtualPadState { .. }
            | GameMsg::RumbleMotors { .. }
            | GameMsg::InputCapture { .. } => Ok(()),
            // CR-053: HUD de etapas del pipeline de video del Plugin.
            GameMsg::VideoStageStats {
                window_ms,
                stages,
                events,
                hw,
                in_w,
                in_h,
                out_w,
                out_h,
            } => {
                if *window_ms < VIDEO_STAGE_WINDOW_MIN_MS
                    || *window_ms > VIDEO_STAGE_WINDOW_MAX_MS
                    || stages.len() > VIDEO_STAGE_NAMES.len()
                    || events.len() > VIDEO_EVENT_NAMES.len()
                    // CR-075: resolución de entrada/salida del HUD; par
                    // todo-o-nada (0 no es resolución reportable).
                    || !video_stats_dims_valid(*in_w, *in_h)
                    || !video_stats_dims_valid(*out_w, *out_h)
                {
                    return Err(PairError::MalformedMessage);
                }
                // CR-075: el flag `hw` ya llega como `Option<bool>` por
                // serde; no hay rango que validar.
                let _ = hw;
                for (position, stat) in stages.iter().enumerate() {
                    if !VIDEO_STAGE_NAMES.contains(&stat.stage.as_str())
                        || stat.count == 0
                        || stat.count > VIDEO_STAGE_COUNT_MAX
                        || stat.avg_us > stat.max_us
                        || stages[..position]
                            .iter()
                            .any(|seen| seen.stage == stat.stage)
                    {
                        return Err(PairError::MalformedMessage);
                    }
                }
                for (position, event) in events.iter().enumerate() {
                    if !VIDEO_EVENT_NAMES.contains(&event.event.as_str())
                        || event.count == 0
                        || event.count > VIDEO_STAGE_COUNT_MAX
                        || events[..position]
                            .iter()
                            .any(|seen| seen.event == event.event)
                    {
                        return Err(PairError::MalformedMessage);
                    }
                }
                Ok(())
            }
            // CR-076 v2: consumo del HOST para los gauges de la ventana de
            // espera; porcentajes 0–100, RAM coherente y fps no negativo.
            // CR-086: VRAM usada/total son un par opcional coherente.
            GameMsg::HostMetrics {
                cpu_percent,
                gpu_percent,
                ram_used_mb,
                ram_total_mb,
                game_fps,
                cpu_temp_c: _,
                gpu_temp_c: _,
                vram_used_mb,
                vram_total_mb,
            } => {
                let vram_valid = match (vram_used_mb, vram_total_mb) {
                    (None, None) => true,
                    (Some(used), Some(total)) => *total > 0 && *used <= *total,
                    _ => false,
                };
                if *cpu_percent > HOST_METRICS_PERCENT_MAX
                    || gpu_percent.is_some_and(|percent| percent > HOST_METRICS_PERCENT_MAX)
                    || *ram_total_mb == 0
                    || *ram_used_mb > *ram_total_mb
                    || game_fps.is_some_and(|fps| fps < 0.0)
                    || !vram_valid
                {
                    return Err(PairError::MalformedMessage);
                }
                Ok(())
            }
            // CR-044: teclado del juego bajo demanda.
            GameMsg::KeyboardRequest {
                on,
                text,
                max_length,
            } => {
                if *on {
                    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                        .decode(text.as_deref().unwrap_or(""))
                        .map_err(|_| PairError::MalformedMessage)?;
                    if decoded.len() > KEYBOARD_TEXT_MAX_BYTES
                        || decoded.len() >= usize::from(KEYBOARD_MAX_LENGTH)
                    {
                        return Err(PairError::MalformedMessage);
                    }
                    let max = max_length.unwrap_or(0);
                    if max == 0 || max > KEYBOARD_MAX_LENGTH {
                        return Err(PairError::MalformedMessage);
                    }
                } else {
                    // con `on` false el wire no lleva techo de caracteres ni texto
                    // vigente (solo la cadena vacía, que es el encode de “vacio”).
                    if max_length.is_some() {
                        return Err(PairError::MalformedMessage);
                    }
                    if !text.as_deref().unwrap_or("").is_empty() {
                        return Err(PairError::MalformedMessage);
                    }
                }
                Ok(())
            }
            GameMsg::KeyboardInput { action, text } => {
                let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(text)
                    .map_err(|_| PairError::MalformedMessage)?;
                if decoded.len() > KEYBOARD_TEXT_MAX_BYTES {
                    return Err(PairError::MalformedMessage);
                }
                match action {
                    // `update` vacío es válido: borra todo el texto del form
                    // (el TextWatcher de Android reporta el borrado completo).
                    KeyboardAction::Update => {}
                    KeyboardAction::Confirm | KeyboardAction::Cancel => {
                        if !decoded.is_empty() {
                            return Err(PairError::MalformedMessage);
                        }
                    }
                }
                Ok(())
            }
            // CR-126: lectura NFC del teléfono; `present:true` lleva UID y
            // volcado completo, `present:false` no lleva ninguno de los dos.
            GameMsg::AmiiboTag { present, uid, data } => {
                if !*present {
                    if uid.is_some() || data.is_some() {
                        return Err(PairError::MalformedMessage);
                    }
                    return Ok(());
                }
                let Some(uid) = uid else {
                    return Err(PairError::MalformedMessage);
                };
                if uid.len() != AMIIBO_UID_HEX_CHARS
                    || !uid
                        .chars()
                        .all(|c| c.is_ascii_digit() || matches!(c, 'a'..='f'))
                {
                    return Err(PairError::MalformedMessage);
                }
                let Some(data) = data else {
                    return Err(PairError::MalformedMessage);
                };
                let dump = base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(data)
                    .map_err(|_| PairError::MalformedMessage)?;
                if dump.len() != AMIIBO_DUMP_BYTES {
                    return Err(PairError::MalformedMessage);
                }
                Ok(())
            }
            GameMsg::MicChunk { samples, data } => {
                if *samples < MIC_MIN_SAMPLES || *samples > MIC_MAX_SAMPLES || data.is_empty() {
                    return Err(PairError::MalformedMessage);
                }
                // 2 bytes por muestra s16.
                let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(data)
                    .map_err(|_| PairError::MalformedMessage)?;
                if decoded.len() != usize::from(*samples) * 2 {
                    return Err(PairError::MalformedMessage);
                }
                Ok(())
            }
            GameMsg::GameFrame {
                w,
                h,
                fmt,
                ts_capture_us,
                idr,
                data,
                ..
            } => {
                if *fmt == FrameFormat::H264 {
                    validate_dims(*w, *h)?;
                    if data.is_empty() || ts_capture_us.is_none() || idr.is_none() {
                        return Err(PairError::MalformedMessage);
                    }
                    Ok(())
                } else if ts_capture_us.is_some() || idr.is_some() {
                    Err(PairError::MalformedMessage)
                } else {
                    crate::stream::validate_frame_params(*w, *h, *fmt, data)
                }
            }
        }
    }
}

/// Valida un [`GameInfo`] según SPEC-006 §4.
fn validate_game_id(game_id: &str) -> PairResult<()> {
    let id_ok = !game_id.is_empty()
        && game_id.len() <= GAME_ID_MAX
        && game_id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'));
    if !id_ok {
        return Err(PairError::MalformedMessage);
    }
    Ok(())
}

/// Valida un [`GameInfo`] según SPEC-006 §4.
fn validate_game(game: &GameInfo) -> PairResult<()> {
    validate_game_id(&game.game_id)?;
    if game.game_name.is_empty() || game.game_name.len() > GAME_NAME_MAX {
        return Err(PairError::MalformedMessage);
    }
    for cap in &game.capabilities {
        if !CAPABILITIES.contains(&cap.as_str()) {
            return Err(PairError::MalformedMessage);
        }
    }
    Ok(())
}

// ENG §6: unwrap/panic permitidos solo en tests (ámbito: este módulo).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    // TEST-021 — verifies SPEC-006 (§4: anuncio válido; §9: inválido → E4).
    fn announce(game_id: &str) -> GameMsg {
        GameMsg::GameAnnounce {
            game: GameInfo {
                game_id: game_id.into(),
                game_name: "Pac Demo".into(),
                capabilities: vec!["second_screen".into(), "audio".into()],
            },
        }
    }

    // TEST-0319 — verifies SPEC-006 §4/CR-218: `touch_consumption` is a valid
    // capability and `input_capture` is strict, boolean and round-trips.
    #[test]
    fn input_capture_roundtrips_and_touch_consumption_is_valid() {
        let game = GameInfo {
            game_id: "retroarch".into(),
            game_name: "RetroArch".into(),
            capabilities: vec!["second_screen".into(), "touch_consumption".into()],
        };
        assert_eq!(
            GameMsg::decode(&GameMsg::GameAnnounce { game }.encode().unwrap()).unwrap(),
            GameMsg::GameAnnounce {
                game: GameInfo {
                    game_id: "retroarch".into(),
                    game_name: "RetroArch".into(),
                    capabilities: vec!["second_screen".into(), "touch_consumption".into()],
                },
            }
        );
        for on in [false, true] {
            let message = GameMsg::InputCapture { on };
            let encoded = message.encode().unwrap();
            assert_eq!(GameMsg::decode(&encoded).unwrap(), message);
        }
        assert_eq!(
            GameMsg::decode(r#"{"type":"input_capture","on":true,"extra":1}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"input_capture","on":"true"}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"input_capture"}"#),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0226 — verifies SPEC-006/CR-130: virtual_pad_state is strict and round-trips.
    #[test]
    fn virtual_pad_state_roundtrips_and_rejects_extra_fields() {
        for on in [false, true] {
            let message = GameMsg::VirtualPadState { on };
            let encoded = message.encode().unwrap();
            assert_eq!(GameMsg::decode(&encoded).unwrap(), message);
        }
        assert_eq!(
            GameMsg::decode(r#"{"type":"virtual_pad_state","on":true,"extra":1}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"virtual_pad_state","on":"true"}"#),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0228 — verifies SPEC-006/CR-131: rumble_motors is strict and round-trips.
    #[test]
    fn rumble_motors_roundtrips_and_rejects_extra_or_out_of_range() {
        for (strong, weak) in [(0u8, 0u8), (255, 255), (128, 32)] {
            let message = GameMsg::RumbleMotors { strong, weak };
            let encoded = message.encode().unwrap();
            assert_eq!(GameMsg::decode(&encoded).unwrap(), message);
        }
        assert_eq!(
            GameMsg::decode(r#"{"type":"rumble_motors","strong":1,"weak":2,"extra":0}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"rumble_motors","strong":256,"weak":0}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"rumble_motors","strong":1}"#),
            Err(PairError::MalformedMessage)
        );
    }

    #[test]
    fn announce_roundtrip() {
        let line = announce("pacdemo").encode().unwrap();
        assert!(!line.contains('\n'));
        assert_eq!(GameMsg::decode(&line).unwrap(), announce("pacdemo"));
    }

    // TEST-051 — verifies SPEC-006: session source selection is strict NDJSON.
    #[test]
    fn game_selection_messages_roundtrip_and_validate_id() {
        let select = GameMsg::GameSelect {
            game_id: "cemu".into(),
        };
        assert_eq!(GameMsg::decode(&select.encode().unwrap()).unwrap(), select);
        let selected = GameMsg::GameSelected {
            game_id: "cemu".into(),
        };
        assert_eq!(
            GameMsg::decode(&selected.encode().unwrap()).unwrap(),
            selected
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"game_select","game_id":"Bad ID"}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"game_selected","game_id":"cemu","extra":true}"#),
            Err(PairError::MalformedMessage)
        );
    }

    #[test]
    fn wire_type_names_match_spec() {
        assert!(
            announce("pacdemo")
                .encode()
                .unwrap()
                .starts_with("{\"type\":\"game_announce\"")
        );
        let list = GameMsg::GamesAvailable { games: vec![] }.encode().unwrap();
        assert!(list.starts_with("{\"type\":\"games_available\""));
    }

    #[test]
    fn games_available_roundtrip() {
        let msg = GameMsg::GamesAvailable {
            games: vec![GameInfo {
                game_id: "pacdemo".into(),
                game_name: "Pac Demo".into(),
                capabilities: vec!["second_screen".into()],
            }],
        };
        assert_eq!(GameMsg::decode(&msg.encode().unwrap()).unwrap(), msg);
    }

    #[test]
    fn empty_capabilities_are_valid() {
        let msg = GameMsg::GameAnnounce {
            game: GameInfo {
                game_id: "solo".into(),
                game_name: "Solo".into(),
                capabilities: vec![],
            },
        };
        assert_eq!(msg.validate(), Ok(()));
    }

    #[test]
    fn bad_game_id_is_e4() {
        for bad in ["", "UPPER", "con espacio", "ñandu", &"a".repeat(65)] {
            assert_eq!(
                announce(bad).validate(),
                Err(PairError::MalformedMessage),
                "game_id {bad:?} debió rechazarse"
            );
        }
    }

    #[test]
    fn bad_game_name_is_e4() {
        let msg = GameMsg::GameAnnounce {
            game: GameInfo {
                game_id: "ok".into(),
                game_name: String::new(),
                capabilities: vec![],
            },
        };
        assert_eq!(msg.validate(), Err(PairError::MalformedMessage));
        let long = GameMsg::GameAnnounce {
            game: GameInfo {
                game_id: "ok".into(),
                game_name: "x".repeat(GAME_NAME_MAX + 1),
                capabilities: vec![],
            },
        };
        assert_eq!(long.validate(), Err(PairError::MalformedMessage));
    }

    #[test]
    fn unknown_capability_is_e4() {
        let msg = GameMsg::GameAnnounce {
            game: GameInfo {
                game_id: "ok".into(),
                game_name: "Ok".into(),
                capabilities: vec!["telepatia".into()],
            },
        };
        assert_eq!(msg.validate(), Err(PairError::MalformedMessage));
    }

    #[test]
    fn unknown_type_or_missing_field_is_e4() {
        assert_eq!(
            GameMsg::decode("{\"type\":\"game_quit\",\"game_id\":\"x\"}"),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode("{\"type\":\"game_announce\",\"game_id\":\"x\"}"),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-092 — verifies SPEC-006 (CR-033): `rumble` round-trip and strict validation.
    #[test]
    fn rumble_round_trips_and_rejects_bad_length_or_data() {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        let pattern = vec![0xAAu8, 0x55, 0x0F];
        let msg = GameMsg::Rumble {
            length: 3,
            data: engine.encode(&pattern),
        };
        assert_eq!(GameMsg::decode(&msg.encode().unwrap()).unwrap(), msg);

        // Parar: longitud 0 sin datos.
        let stop = GameMsg::Rumble {
            length: 0,
            data: String::new(),
        };
        assert_eq!(GameMsg::decode(&stop.encode().unwrap()).unwrap(), stop);

        // Longitud declarada distinta de los bytes decodificados.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"rumble","length":2,"data":"{}"}}"#,
                engine.encode(&pattern)
            )),
            Err(PairError::MalformedMessage)
        );
        // Longitud por encima del máximo de 120 bytes.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"rumble","length":121,"data":"{}"}}"#,
                engine.encode(vec![0u8; 121])
            )),
            Err(PairError::MalformedMessage)
        );
        // Base64 inválido.
        assert_eq!(
            GameMsg::decode(r#"{"type":"rumble","length":1,"data":"!!"}"#),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0101 — verifies SPEC-006 (CR-035): `mic_chunk` round-trip, strict sample
    // count/byte parity and `mic_request` boolean flag.
    #[test]
    fn mic_chunk_and_request_round_trip_and_reject_bad_shapes() {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        // Chunk mínimo válido: 32 muestras (1 ms a 32 kHz) = 64 bytes s16le.
        let pcm = vec![0x01u8, 0x00, 0xFF, 0xFF, 0x02, 0x00];
        let mut full = vec![0u8; 64];
        full.extend_from_slice(&pcm);
        let msg = GameMsg::MicChunk {
            samples: 35,
            data: engine.encode(&full),
        };
        assert_eq!(GameMsg::decode(&msg.encode().unwrap()).unwrap(), msg);

        // `samples` incoherente con los bytes decodificados.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"mic_chunk","samples":36,"data":"{}"}}"#,
                engine.encode(&full)
            )),
            Err(PairError::MalformedMessage)
        );
        // Bytes no pares (medias muestras).
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"mic_chunk","samples":32,"data":"{}"}}"#,
                engine.encode(&full[..65])
            )),
            Err(PairError::MalformedMessage)
        );
        // Vacío y por debajo del mínimo (32 muestras = 1 ms).
        assert_eq!(
            GameMsg::decode(r#"{"type":"mic_chunk","samples":0,"data":""}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"mic_chunk","samples":31,"data":"{}"}}"#,
                engine.encode(vec![0u8; 62])
            )),
            Err(PairError::MalformedMessage)
        );
        // Por encima del máximo (32000 muestras = 1 s).
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"mic_chunk","samples":32001,"data":"{}"}}"#,
                engine.encode(vec![0u8; 32001 * 2])
            )),
            Err(PairError::MalformedMessage)
        );
        // Base64 inválido.
        assert_eq!(
            GameMsg::decode(r#"{"type":"mic_chunk","samples":32,"data":"!!"}"#),
            Err(PairError::MalformedMessage)
        );

        // `mic_request`: ida y vuelta y flag estricto.
        let on = GameMsg::MicRequest { on: true };
        assert_eq!(GameMsg::decode(&on.encode().unwrap()).unwrap(), on);
        let off = GameMsg::MicRequest { on: false };
        assert_eq!(GameMsg::decode(&off.encode().unwrap()).unwrap(), off);
        // Flag faltante.
        assert_eq!(
            GameMsg::decode(r#"{"type":"mic_request"}"#),
            Err(PairError::MalformedMessage)
        );
        // Flag no booleano.
        assert_eq!(
            GameMsg::decode(r#"{"type":"mic_request","on":"no"}"#),
            Err(PairError::MalformedMessage)
        );
        // Campo desconocido.
        assert_eq!(
            GameMsg::decode(r#"{"type":"mic_request","on":true,"x":1}"#),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0220 — verifies SPEC-006 (CR-126): `amiibo_tag` round-trip and strict
    // NTAG215 dump/UID validation.
    #[test]
    fn amiibo_tag_round_trips_and_rejects_bad_shapes() {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        let dump = vec![0x5Au8; AMIIBO_DUMP_BYTES];
        let present = GameMsg::AmiiboTag {
            present: true,
            uid: Some("0415aabbccddee".into()),
            data: Some(engine.encode(&dump)),
        };
        let line = present.encode().unwrap();
        assert!(line.starts_with("{\"type\":\"amiibo_tag\""));
        assert_eq!(GameMsg::decode(&line).unwrap(), present);

        // Retirada: exactamente sin `uid` ni `data`.
        let removed = GameMsg::AmiiboTag {
            present: false,
            uid: None,
            data: None,
        };
        assert_eq!(
            GameMsg::decode(&removed.encode().unwrap()).unwrap(),
            removed
        );

        // present:false con datos es E4.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"amiibo_tag","present":false,"uid":"0415aabbccddee","data":"{}"}}"#,
                engine.encode(&dump)
            )),
            Err(PairError::MalformedMessage)
        );
        // Volcado de tamaño distinto de 540 B.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"amiibo_tag","present":true,"uid":"0415aabbccddee","data":"{}"}}"#,
                engine.encode(&dump[..AMIIBO_DUMP_BYTES - 1])
            )),
            Err(PairError::MalformedMessage)
        );
        // UID no hex, mayúsculas o longitud distinta de 14.
        for bad_uid in [
            "0415AABBCCDDEE",
            "0415aabbccdde",
            "0415aabbccddeeff",
            "no-hex-uid!!!!",
        ] {
            assert_eq!(
                GameMsg::decode(&format!(
                    r#"{{"type":"amiibo_tag","present":true,"uid":"{bad_uid}","data":"{}"}}"#,
                    engine.encode(&dump)
                )),
                Err(PairError::MalformedMessage),
                "uid {bad_uid:?} debió rechazarse"
            );
        }
        // Base64 inválido, campos ausentes y campo desconocido.
        assert_eq!(
            GameMsg::decode(
                r#"{"type":"amiibo_tag","present":true,"uid":"0415aabbccddee","data":"!!"}"#
            ),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"amiibo_tag","present":true,"uid":"0415aabbccddee"}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(r#"{"type":"amiibo_tag","present":true,"data":""}"#),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"amiibo_tag","present":true,"uid":"0415aabbccddee","data":"{}","x":1}}"#,
                engine.encode(&dump)
            )),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-097 — verifies SPEC-006 (CR-038): `camera_request` round-trip with a strict boolean flag.
    #[test]
    fn camera_request_round_trips_and_rejects_bad_flag() {
        let msg = GameMsg::CameraRequest { on: true };
        assert_eq!(GameMsg::decode(&msg.encode().unwrap()).unwrap(), msg);
        let off = GameMsg::CameraRequest { on: false };
        assert_eq!(GameMsg::decode(&off.encode().unwrap()).unwrap(), off);

        // Flag faltante.
        assert_eq!(
            GameMsg::decode(r#"{"type":"camera_request"}"#),
            Err(PairError::MalformedMessage)
        );
        // Flag no booleano.
        assert_eq!(
            GameMsg::decode(r#"{"type":"camera_request","on":"yes"}"#),
            Err(PairError::MalformedMessage)
        );
        // Campo desconocido (contrato NDJSON estricto).
        assert_eq!(
            GameMsg::decode(r#"{"type":"camera_request","on":true,"x":1}"#),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0106 — verifies SPEC-006 (CR-044): `keyboard_request`/`keyboard_input` round-trip and strict validation.
    #[test]
    fn keyboard_messages_round_trips_and_reject_bad_fields() {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        let text = engine.encode("hola");

        let on = GameMsg::KeyboardRequest {
            on: true,
            text: Some(text.clone()),
            max_length: Some(24),
        };
        assert_eq!(GameMsg::decode(&on.encode().unwrap()).unwrap(), on);
        // El “off” no lleva techo de caracteres ni texto distinto de vacío.
        let off = GameMsg::KeyboardRequest {
            on: false,
            text: None,
            max_length: None,
        };
        assert_eq!(GameMsg::decode(&off.encode().unwrap()).unwrap(), off);

        // max_length 0 o fuera de rango.
        assert_eq!(
            GameMsg::decode(
                r#"{"type":"keyboard_request","on":true,"text":"aG9sYQ==","max_length":0}"#
            ),
            Err(PairError::MalformedMessage)
        );
        // Texto no base64url.
        assert_eq!(
            GameMsg::decode(r#"{"type":"keyboard_request","on":true,"text":"!!","max_length":8}"#),
            Err(PairError::MalformedMessage)
        );
        // `on` false con texto no vacío.
        assert_eq!(
            GameMsg::decode(
                r#"{"type":"keyboard_request","on":false,"text":"aG9sYQ==","max_length":8}"#
            ),
            Err(PairError::MalformedMessage)
        );

        let upd = GameMsg::KeyboardInput {
            action: KeyboardAction::Update,
            text: text.clone(),
        };
        assert_eq!(GameMsg::decode(&upd.encode().unwrap()).unwrap(), upd);
        // `update` con texto vacío: borra todo el texto del form (válido).
        let upd_empty = GameMsg::KeyboardInput {
            action: KeyboardAction::Update,
            text: "".to_string(),
        };
        assert_eq!(
            GameMsg::decode(&upd_empty.encode().unwrap()).unwrap(),
            upd_empty
        );
        let confirm = GameMsg::KeyboardInput {
            action: KeyboardAction::Confirm,
            text: "".to_string(),
        };
        assert_eq!(
            GameMsg::decode(&confirm.encode().unwrap()).unwrap(),
            confirm
        );

        // `confirm` con texto.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"keyboard_input","action":"confirm","text":"{}"}}"#,
                text
            )),
            Err(PairError::MalformedMessage)
        );
        // Acción desconocida (serde enum).
        assert_eq!(
            GameMsg::decode(r#"{"type":"keyboard_input","action":"paste","text":""}"#),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-093 — verifies SPEC-006 (CR-034): `camera_frame` round-trip and strict geometry.
    #[test]
    fn camera_frame_round_trips_and_rejects_bad_geometry() {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        let au = vec![0x00u8, 0x00, 0x00, 0x01, 0x67];
        let msg = GameMsg::CameraFrame {
            w: CAMERA_WIDTH,
            h: CAMERA_HEIGHT,
            ts_capture_us: 33_000,
            idr: true,
            data: engine.encode(&au),
        };
        assert_eq!(GameMsg::decode(&msg.encode().unwrap()).unwrap(), msg);

        // Geometría distinta de 320x240.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"camera_frame","w":640,"h":480,"ts_capture_us":0,"idr":false,"data":"{}"}}"#,
                engine.encode(&au)
            )),
            Err(PairError::MalformedMessage)
        );
        // Datos vacíos.
        assert_eq!(
            GameMsg::decode(
                r#"{"type":"camera_frame","w":320,"h":240,"ts_capture_us":0,"idr":false,"data":""}"#
            ),
            Err(PairError::MalformedMessage)
        );
        // Campo obligatorio ausente.
        assert_eq!(
            GameMsg::decode(&format!(
                r#"{{"type":"camera_frame","w":320,"h":240,"ts_capture_us":0,"data":"{}"}}"#,
                engine.encode(&au)
            )),
            Err(PairError::MalformedMessage)
        );
        // Base64 inválido.
        assert_eq!(
            GameMsg::decode(
                r#"{"type":"camera_frame","w":320,"h":240,"ts_capture_us":0,"idr":true,"data":"!!"}"#
            ),
            Err(PairError::MalformedMessage)
        );
    }

    // AC-2 (REQ-006): `game_frame` valida los parámetros de SPEC-003 §4.
    fn frame(gfn: u64, w: u16, h: u16) -> GameMsg {
        GameMsg::GameFrame {
            gfn,
            w,
            h,
            fmt: FrameFormat::Rgb8,
            ts_capture_us: None,
            idr: None,
            data: rgb_data(w, h),
        }
    }

    fn rgb_data(w: u16, h: u16) -> String {
        use base64::Engine as _;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(vec![
            3u8;
            usize::from(w)
                * usize::from(h)
                * 3
        ])
    }

    #[test]
    fn game_frame_roundtrip() {
        let msg = frame(0, 32, 16);
        let line = msg.encode().unwrap();
        assert!(!line.contains('\n'));
        assert!(line.starts_with("{\"type\":\"game_frame\""));
        assert_eq!(GameMsg::decode(&line).unwrap(), msg);
    }

    #[test]
    fn game_frame_dims_out_of_range_is_e4() {
        assert_eq!(
            frame(0, 15, 16).validate(),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            frame(0, 16, 15).validate(),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            frame(0, GAME_FRAME_MAX_WIDTH + 1, 16).validate(),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            frame(0, 16, GAME_FRAME_MAX_HEIGHT + 1).validate(),
            Err(PairError::MalformedMessage)
        );
    }

    #[test]
    fn game_frame_with_wrong_data_size_is_e4() {
        use base64::Engine as _;
        let short =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(vec![1u8; 32 * 16 * 3 - 1]);
        let msg = GameMsg::GameFrame {
            gfn: 0,
            w: 32,
            h: 16,
            fmt: FrameFormat::Rgb8,
            ts_capture_us: None,
            idr: None,
            data: short,
        };
        assert_eq!(msg.validate(), Err(PairError::MalformedMessage));
    }

    #[test]
    fn game_frame_with_non_base64_data_is_e4() {
        let msg = GameMsg::GameFrame {
            gfn: 0,
            w: 16,
            h: 16,
            fmt: FrameFormat::Rgb8,
            ts_capture_us: None,
            idr: None,
            data: "¡no es base64!".into(),
        };
        assert_eq!(msg.validate(), Err(PairError::MalformedMessage));
    }

    #[test]
    fn game_frame_zero_is_valid() {
        assert_eq!(frame(0, 16, 16).validate(), Ok(()));
    }

    // TEST-0115 — verifies SPEC-006 (CR-053): `video_stage_stats` round-trip and strict validation.
    #[test]
    fn video_stage_stats_round_trips_and_rejects_bad_fields() {
        let msg = GameMsg::VideoStageStats {
            window_ms: 5_000,
            stages: vec![
                VideoStageStat {
                    stage: "pixel_convert".into(),
                    count: 120,
                    avg_us: 210,
                    max_us: 480,
                },
                VideoStageStat {
                    stage: "base64_json".into(),
                    count: 120,
                    avg_us: 55,
                    max_us: 90,
                },
            ],
            events: vec![
                VideoStageEvent {
                    event: "frame_encoded".into(),
                    count: 120,
                },
                VideoStageEvent {
                    event: "frame_sent".into(),
                    count: 120,
                },
            ],
            // CR-075: sin detalles (canonical CR-053 sin claves extra).
            hw: None,
            in_w: None,
            in_h: None,
            out_w: None,
            out_h: None,
        };
        let line = msg.encode().unwrap();
        assert!(line.starts_with("{\"type\":\"video_stage_stats\""));
        assert_eq!(GameMsg::decode(&line).unwrap(), msg);

        // Ventana fuera de rango (piso y techo).
        assert!(line.contains("\"window_ms\":5000"));
        assert_eq!(
            GameMsg::decode(&line.replace("\"window_ms\":5000", "\"window_ms\":4")),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(&line.replace("\"window_ms\":5000", "\"window_ms\":20000")),
            Err(PairError::MalformedMessage)
        );
        // Etapa fuera del catálogo (E4).
        assert_eq!(
            GameMsg::decode(&line.replace("pixel_convert", "pixel_convert_fake")),
            Err(PairError::MalformedMessage)
        );
        // Etapa repetida en la lista.
        assert_eq!(
            GameMsg::decode(&line.replace("base64_json", "pixel_convert")),
            Err(PairError::MalformedMessage)
        );
        // avg_us mayor que max_us.
        assert_eq!(
            GameMsg::decode(
                "{\"type\":\"video_stage_stats\",\"window_ms\":5000,\"stages\":[{\"stage\":\"scale\",\"count\":10,\"avg_us\":481,\"max_us\":480}],\"events\":[]}"
            ),
            Err(PairError::MalformedMessage)
        );
        // Evento fuera del catálogo.
        assert_eq!(
            GameMsg::decode(&line.replace("frame_encoded", "frame_x")),
            Err(PairError::MalformedMessage)
        );
        // Campo desconocido (contrato NDJSON estricto).
        assert_eq!(
            GameMsg::decode(&line.replace("\"window_ms\":5000,", "\"window_ms\":5000,\"x\":1,")),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0154 — verifies CR-075: `video_stage_stats` optional HUD details
    // (hardware encoder, input/output resolutions) survive the upstream
    // server decode and reject incomplete or out-of-range pairs.
    #[test]
    fn video_stage_stats_accepts_optional_details_and_rejects_bad_pairs() {
        // Línea EXACTA del Plugin Cemu (CR-075): orden libre + claves extras.
        let plugin_line = concat!(
            "{\"type\":\"video_stage_stats\",\"window_ms\":5000,\"hw\":false,",
            "\"in_w\":854,\"in_h\":480,\"out_w\":854,\"out_h\":480,",
            "\"stages\":[],\"events\":[]}"
        );
        let msg = GameMsg::decode(plugin_line).unwrap();
        match msg {
            GameMsg::VideoStageStats {
                hw,
                in_w,
                in_h,
                out_w,
                out_h,
                ..
            } => {
                assert_eq!(hw, Some(false));
                assert_eq!(in_w, Some(854));
                assert_eq!(in_h, Some(480));
                assert_eq!(out_w, Some(854));
                assert_eq!(out_h, Some(480));
            }
            other => panic!("variante inesperada: {:?}", other),
        }

        // El round-trip canónico preserva los detalles en re-encode.
        let msg_reencode = GameMsg::VideoStageStats {
            window_ms: 5_000,
            stages: Vec::new(),
            events: Vec::new(),
            hw: Some(true),
            in_w: Some(1_920),
            in_h: Some(1_080),
            out_w: Some(960),
            out_h: Some(540),
        };
        let line = msg_reencode.encode().unwrap();
        assert_eq!(GameMsg::decode(&line).unwrap(), msg_reencode);

        // Par incompleto (in_w sin in_h): E4.
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"video_stage_stats\",\"window_ms\":5000,\"hw\":true,",
                "\"in_w\":854,\"stages\":[],\"events\":[]}"
            )),
            Err(PairError::MalformedMessage)
        );
        // Dimensión 0 o fuera del techo CR-030: E4.
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"video_stage_stats\",\"window_ms\":5000,",
                "\"out_w\":0,\"out_h\":480,\"stages\":[],\"events\":[]}"
            )),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"video_stage_stats\",\"window_ms\":5000,",
                "\"in_w\":3841,\"in_h\":2160,\"stages\":[],\"events\":[]}"
            )),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0157 — verifies SPEC-006 (CR-076 v2): `host_metrics` round-trip,
    // campo gpu/fps omitibles y rechazos estrictos (porcentaje sobre 100,
    // RAM incoherente, fps negativo, campo desconocido).
    #[test]
    fn host_metrics_round_trips_and_rejects_bad_fields() {
        // Canónico completo: CPU/GPU/RAM, VRAM y fps del juego del host.
        let msg = GameMsg::HostMetrics {
            cpu_percent: 37,
            gpu_percent: Some(41),
            ram_used_mb: 10_737,
            ram_total_mb: 15_729,
            game_fps: Some(59.8),
            cpu_temp_c: Some(58),
            gpu_temp_c: Some(64),
            vram_used_mb: Some(465),
            vram_total_mb: Some(512),
        };
        let line = msg.encode().unwrap();
        assert_eq!(GameMsg::decode(&line).unwrap(), msg);

        // Sin gpu y sin fps (host sin datos): válidos (campos omitidos).
        let msg = GameMsg::HostMetrics {
            cpu_percent: 0,
            gpu_percent: None,
            ram_used_mb: 0,
            ram_total_mb: 1,
            game_fps: None,
            cpu_temp_c: None,
            gpu_temp_c: None,
            vram_used_mb: None,
            vram_total_mb: None,
        };
        assert_eq!(GameMsg::decode(&msg.encode().unwrap()).unwrap(), msg);

        // CPU/GPU sobre 100: E4.
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":101,",
                "\"ram_used_mb\":0,\"ram_total_mb\":1}"
            )),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":5,\"gpu_percent\":137,",
                "\"ram_used_mb\":0,\"ram_total_mb\":1}"
            )),
            Err(PairError::MalformedMessage)
        );
        // RAM usada sobre total / total 0: E4.
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":5,",
                "\"ram_used_mb\":2,\"ram_total_mb\":1}"
            )),
            Err(PairError::MalformedMessage)
        );
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":5,",
                "\"ram_used_mb\":0,\"ram_total_mb\":0}"
            )),
            Err(PairError::MalformedMessage)
        );
        // FPS negativo: E4.
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":5,",
                "\"ram_used_mb\":0,\"ram_total_mb\":1,\"game_fps\":-1.0}"
            )),
            Err(PairError::MalformedMessage)
        );
        // Campo desconocido: E4 (deny_unknown_fields).
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":5,\"cores\":8,",
                "\"ram_used_mb\":0,\"ram_total_mb\":1}"
            )),
            Err(PairError::MalformedMessage)
        );
    }

    // TEST-0180 — CR-086: temps y el par VRAM omitibles; pares
    // incompletos/incoherentes rechazados y líneas legacy siguen válidas.
    #[test]
    fn host_metrics_vram_pair_follows_the_wire_contract() {
        let msg = GameMsg::HostMetrics {
            cpu_percent: 12,
            gpu_percent: None,
            ram_used_mb: 512,
            ram_total_mb: 15_729,
            game_fps: None,
            cpu_temp_c: Some(58),
            gpu_temp_c: Some(64),
            vram_used_mb: Some(465),
            vram_total_mb: Some(512),
        };
        let line = msg.encode().unwrap();
        assert!(line.contains("cpu_temp_c") && line.contains("vram_used_mb"));
        assert_eq!(GameMsg::decode(&line).unwrap(), msg);

        // Par VRAM parcial, total 0 y uso mayor al total: E4.
        for invalid in [
            r#"{"type":"host_metrics","cpu_percent":5,"ram_used_mb":0,"ram_total_mb":1,"vram_used_mb":10}"#,
            r#"{"type":"host_metrics","cpu_percent":5,"ram_used_mb":0,"ram_total_mb":1,"vram_used_mb":10,"vram_total_mb":0}"#,
            r#"{"type":"host_metrics","cpu_percent":5,"ram_used_mb":0,"ram_total_mb":1,"vram_used_mb":11,"vram_total_mb":10}"#,
        ] {
            assert_eq!(GameMsg::decode(invalid), Err(PairError::MalformedMessage));
        }

        // Sin los campos nuevos (host de la v1): el decode sigue válido
        // (compatibilidad con el CR-076 v2).
        assert_eq!(
            GameMsg::decode(concat!(
                "{\"type\":\"host_metrics\",\"cpu_percent\":5,",
                "\"ram_used_mb\":0,\"ram_total_mb\":1}"
            ))
            .unwrap(),
            GameMsg::HostMetrics {
                cpu_percent: 5,
                gpu_percent: None,
                ram_used_mb: 0,
                ram_total_mb: 1,
                game_fps: None,
                cpu_temp_c: None,
                gpu_temp_c: None,
                vram_used_mb: None,
                vram_total_mb: None,
            }
        );
    }

    // TEST-073 — CR-015: H.264 IPC requires encoder timestamp and IDR flag.
    #[test]
    fn h264_game_frame_requires_capture_timestamp_and_idr_metadata() {
        let message = GameMsg::GameFrame {
            gfn: 0,
            w: 1280,
            h: 720,
            fmt: FrameFormat::H264,
            ts_capture_us: Some(10),
            idr: Some(true),
            data: "AAAA".into(),
        };
        let line = message.encode().unwrap();
        assert_eq!(GameMsg::decode(&line).unwrap(), message);

        let no_timestamp = line.replace(",\"ts_capture_us\":10", "");
        assert_eq!(
            GameMsg::decode(&no_timestamp),
            Err(PairError::MalformedMessage)
        );
        let no_idr = line.replace(",\"idr\":true", "");
        assert_eq!(GameMsg::decode(&no_idr), Err(PairError::MalformedMessage));
    }
}
