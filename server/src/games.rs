//! Detección de juegos con SDK Twinpad — SPEC-006 (REQ-006 AC-1) + ADR-008.
//!
//! El canal IPC es TCP localhost NDJSON (ADR-008): la **conexión viva es el
//! anuncio vivo** — al caer (cierre o crash del juego), el juego deja de estar
//! disponible (§6 D1→D0, R2). `GameRegistry` mantiene la lista exacta de los
//! anuncios vivos (invariante §14) y rechaza `game_id` duplicados (§9).
//!
//! Además retiene el **último `game_frame`** publicado por cada juego (REQ-006
//! AC-2: el juego publica su Segunda pantalla vía SDK): el emisor de
//! SPEC-003 (`server::video`) lo lee como fuente preferente del stream. El
//! invariant §14 se mantiene: sin anuncio vivo no hay frames ni stream.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::integrations::{Integration, IntegrationCatalog, MessageKind};
use crate::media::{AccessUnit, MediaHub, MediaSource};
use twinpad_core::game::{GameInfo, GameMsg};

/// Timeout para recibir el anuncio tras conectar (§9: el SDK anuncia al
/// arrancar; una conexión muda no queda viva).
pub const ANNOUNCE_TIMEOUT: Duration = Duration::from_secs(10);

/// Capability de SPEC-006 que declara que el Plugin aplica los `input_report`
/// al juego (CR-177).
const INPUT_CONSUMPTION: &str = "input_consumption";

/// CR-218: capability del Plugin que consume solo el puntero táctil mientras
/// su host está en primer plano; el resto del `input_report` se espeja en el
/// DualSense virtual.
const TOUCH_CONSUMPTION: &str = "touch_consumption";

/// Cómo se refleja el `input_report` del dueño en el DualSense virtual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualPadMirror {
    /// Espejo completo, incluido el touchpad.
    Full,
    /// Espejo de botones, sticks, gatillos, D-pad, inercia y click de
    /// `extra_2`, sin punto de contacto táctil (lo consume la integración).
    WithoutTouch,
    /// Mando en neutro: la integración consume todo el reporte.
    Neutral,
}

/// Un Framebuffer publicado por un juego (REQ-006 AC-2), ya decodificado y
/// listo para el emisor de SPEC-003 (contiene `w×h×bpp` bytes).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameFrame {
    /// `fn` del stream de la app: el server lo asigna al consumir (SPEC-003
    /// §4: monotónico desde 0 por stream, R2). Aquí viaja el `gfn` del juego.
    pub gfn: u64,
    pub w: u16,
    pub h: u16,
    pub fmt: twinpad_core::stream::FrameFormat,
    pub ts_capture_us: Option<u64>,
    pub idr: Option<bool>,
    /// Framebuffer crudo o access unit (sin base64).
    pub data: Arc<[u8]>,
}

/// Error de registro de un anuncio (§9).
#[derive(Debug)]
pub enum RegisterError {
    /// Ya hay un juego vivo con el mismo `game_id`.
    Duplicate,
}

struct GameEntry {
    info: GameInfo,
    /// CR-052: escritor del socket del plugin fuera del lock del mapa. El
    /// envío toma el `Arc` bajo el lock del mapa (casi gratuito), suelta el
    /// mapa y escribe bajo un lock por entrada: la escritura lenta de cámara/mic
    /// de una entrada no bloquea el registro completo (inputs de cualquier
    /// juego, listas y bajas siguen fluyendo).
    writer: Arc<Mutex<TcpStream>>,
    /// Último `game_frame` publicado (AC-2); `None` hasta que el juego
    /// publique el primero (§10: capacidades sin usar → sin stream).
    last_frame: Option<GameFrame>,
    audio_start: Option<(u32, u8)>,
    /// CR-174: el audio se difunde con un `seq` monotónico; cada sesión lleva
    /// su propio cursor y lee la misma cola sin consumirla.
    audio_chunks: std::collections::VecDeque<(u64, Vec<u8>)>,
    audio_next_seq: u64,
    audio_connection_active: bool,
    /// Patrones de vibración pendientes (CR-033), acotados como el audio.
    /// CR-174: también se difunden con `seq` por sesión.
    rumble_queue: std::collections::VecDeque<(u64, Vec<u8>)>,
    rumble_next_seq: u64,
    // CR-053: la última línea `video_stage_stats` validada del juego (HUD).
    // CR-174: con `seq` para que todas las sesiones la reciban.
    video_stage_line: Option<(u64, String)>,
    video_stage_seq: u64,
    /// Estados de demanda de cámara pendientes (CR-038), acotados como el audio.
    camera_request_queue: std::collections::VecDeque<bool>,
    /// Último estado de demanda de camera_request vigente (CR-038) para
    /// reenviarlo a una sesión que seleccione el Plugin.
    camera_request_last: Option<bool>,
    /// Estados de demanda de micrófono pendientes (CR-035), acotados como el audio.
    mic_request_queue: std::collections::VecDeque<bool>,
    /// Último estado de demanda de mic_request vigente (CR-035).
    mic_request_last: Option<bool>,
    /// Estados de demanda del teclado del juego pendientes (CR-044).
    keyboard_request_queue: std::collections::VecDeque<KeyboardDemand>,
    /// Último estado de demanda de keyboard_request vigente (CR-044).
    keyboard_request_last: Option<KeyboardDemand>,
    /// CR-218: el Plugin con `touch_consumption` está en primer plano y captura
    /// el puntero táctil; por defecto `false` (el toque va al touchpad).
    touch_capture: bool,
}

/// Estado vigente del teclado del juego (CR-044): texto y techo de
/// caracteres van con `on` true y vacíos con `on` false.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardDemand {
    pub on: bool,
    pub text: String,
    pub max_length: u16,
}

impl KeyboardDemand {
    #[cfg(test)]
    fn off() -> Self {
        Self {
            on: false,
            text: String::new(),
            max_length: 0,
        }
    }
}

/// Registro en memoria de juegos compatibles vivos (§6: D0/D1 por juego).
/// El diccionario de integraciones gobierna las rutas por `game_id`.
pub struct GameRegistry {
    games: Mutex<BTreeMap<String, GameEntry>>,
    integrations: Arc<IntegrationCatalog>,
}

impl Default for GameRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl GameRegistry {
    /// Registro vacío con el manifiesto embebido.
    pub fn new() -> Self {
        Self::with_catalog(Arc::new(IntegrationCatalog::builtin()))
    }

    /// Registro vacío con un diccionario inyectado (tests o manifiesto externo).
    pub fn with_catalog(integrations: Arc<IntegrationCatalog>) -> Self {
        Self {
            games: Mutex::new(BTreeMap::new()),
            integrations,
        }
    }

    fn integration(&self, game_id: &str) -> &Integration {
        self.integrations.for_game(game_id)
    }

    /// `true` conserva el modo histórico de un único dueño de inputs; `false`
    /// reparte un jugador por sesión y comparte los medios (CR-174).
    pub fn multigamepad(&self, game_id: &str) -> bool {
        self.integration(game_id).multigamepad
    }

    /// CR-177: `true` si el Plugin vivo anunció `input_consumption`, es decir,
    /// aplica el `input_report` al juego (`SPEC-006` §4), de modo que el
    /// Servidor no debe espejarlo además en el mando virtual del SO
    /// (`SPEC-004` §8.4).
    pub fn consumes_input(&self, game_id: &str) -> bool {
        let games = lock_or_reset(&self.games);
        games.get(game_id).is_some_and(|entry| {
            entry
                .info
                .capabilities
                .iter()
                .any(|declared| declared == INPUT_CONSUMPTION)
        })
    }

    /// CR-218: `true` si el Plugin vivo anunció `touch_consumption`.
    pub fn consumes_touch(&self, game_id: &str) -> bool {
        let games = lock_or_reset(&self.games);
        games.get(game_id).is_some_and(|entry| {
            entry
                .info
                .capabilities
                .iter()
                .any(|declared| declared == TOUCH_CONSUMPTION)
        })
    }

    /// CR-218: fija si el Plugin con `touch_consumption` captura el táctil.
    /// Devuelve `false` sin Plugin vivo o si no anunció la capability.
    pub fn set_touch_capture(&self, game_id: &str, on: bool) -> bool {
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        if !entry
            .info
            .capabilities
            .iter()
            .any(|declared| declared == TOUCH_CONSUMPTION)
        {
            return false;
        }
        entry.touch_capture = on;
        true
    }

    /// CR-218: política de espejo del DualSense virtual para el juego vivo.
    pub fn virtual_pad_mirror(&self, game_id: &str) -> VirtualPadMirror {
        let games = lock_or_reset(&self.games);
        let Some(entry) = games.get(game_id) else {
            return VirtualPadMirror::Full;
        };
        let has = |capability: &str| {
            entry
                .info
                .capabilities
                .iter()
                .any(|declared| declared == capability)
        };
        if has(INPUT_CONSUMPTION) {
            VirtualPadMirror::Neutral
        } else if has(TOUCH_CONSUMPTION) && entry.touch_capture {
            VirtualPadMirror::WithoutTouch
        } else {
            VirtualPadMirror::Full
        }
    }

    /// Registra un anuncio vivo. `Duplicate` si el `game_id` ya está vivo (§9).
    ///
    /// # Errors
    /// [`RegisterError::Duplicate`] si el id está tomado; el stream no queda
    /// registrado y el caller debe cerrar la conexión.
    pub fn register(&self, info: GameInfo, stream: TcpStream) -> Result<(), RegisterError> {
        let mut games = lock_or_reset(&self.games);
        if games.contains_key(&info.game_id) {
            return Err(RegisterError::Duplicate);
        }
        // CR-049: el servidor escribe input_report (y video_config/mic/camera
        // requests) sobre este socket con write_all+flush; `flush` es no-op en
        // TcpStream y sin TCP_NODELAY la línea queda retenida por Nagle hasta
        // el ACK diferido del segmento anterior (decenas de ms por tramo, peor
        // caso ~200 ms del stall clásico Nagle/ACK-diferido). El tramo con el
        // teléfono (stream de sesión) ya corre NODELAY (StreamSink).
        {
            use socket2::SockRef;
            let _ = SockRef::from(&stream).set_tcp_nodelay(true);
        }
        games.insert(
            info.game_id.clone(),
            GameEntry {
                info,
                writer: Arc::new(Mutex::new(stream)),
                last_frame: None,
                audio_start: None,
                audio_chunks: std::collections::VecDeque::new(),
                audio_next_seq: 0,
                audio_connection_active: false,
                rumble_queue: std::collections::VecDeque::new(),
                rumble_next_seq: 0,
                // CR-053: sin telemetría de etapas hasta el primer flush.
                video_stage_line: None,
                video_stage_seq: 0,
                camera_request_queue: std::collections::VecDeque::new(),
                camera_request_last: None,
                mic_request_queue: std::collections::VecDeque::new(),
                mic_request_last: None,
                keyboard_request_queue: std::collections::VecDeque::new(),
                keyboard_request_last: None,
                touch_capture: false,
            },
        );
        Ok(())
    }

    /// Retira un juego (cayó su conexión); `true` si estaba registrado.
    /// El invariante §14 es lo que garantiza que su último frame muere con él.
    pub fn unregister(&self, game_id: &str) -> bool {
        lock_or_reset(&self.games).remove(game_id).is_some()
    }

    /// Lista de juegos vivos ordenada por `game_id` (§5/§14).
    pub fn list(&self) -> Vec<GameInfo> {
        lock_or_reset(&self.games)
            .values()
            .map(|e| e.info.clone())
            .collect()
    }

    /// Indica si un juego sigue registrado aunque aún no haya publicado un frame.
    pub fn has_live_game(&self, game_id: &str) -> bool {
        lock_or_reset(&self.games).contains_key(game_id)
    }

    /// Juegos vivos (para logs).
    pub fn len(&self) -> usize {
        lock_or_reset(&self.games).len()
    }

    /// `true` si no hay juegos vivos.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Guarda el último frame publicado por un juego vivo (AC-2). Devuelve
    /// `false` si el juego no está vivo: el frame se descarta (invariante
    /// §14: sin anuncio vivo no hay contenido).
    pub fn store_frame(&self, game_id: &str, frame: GameFrame) -> bool {
        match lock_or_reset(&self.games).get_mut(game_id) {
            Some(entry) => {
                entry.last_frame = Some(frame);
                true
            }
            None => false,
        }
    }

    /// Guarda la AU del canal binario (CR-054): solo AU canónicas del
    /// Plugin (H.264, `idr` y `ts_capture_us` definidos, payload no vacío)
    /// alimentan el relay media; el resto se descarta (§14).
    pub fn store_access_unit(&self, game_id: &str, frame: GameFrame) -> bool {
        if frame.fmt != twinpad_core::stream::FrameFormat::H264
            || frame.data.is_empty()
            || frame.ts_capture_us.is_none()
            || frame.idr.is_none()
        {
            return false;
        }
        self.store_frame(game_id, frame)
    }

    /// Último frame del Plugin vivo indicado (AC-2), o `None` si no ha publicado.
    pub fn latest_frame(&self, game_id: &str) -> Option<GameFrame> {
        lock_or_reset(&self.games)
            .get(game_id)
            .and_then(|e| e.last_frame.clone())
    }

    /// Registra el inicio de una fuente PCM solo para juego vivo con capability audio.
    pub fn start_audio(&self, game_id: &str, rate: u32, channels: u8) -> bool {
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        if !entry.info.capabilities.iter().any(|cap| cap == "audio")
            || !self
                .integration(game_id)
                .supports_message(MessageKind::Audio)
            || entry.audio_connection_active
        {
            return false;
        }
        entry.audio_start = Some((rate, channels));
        entry.audio_chunks.clear();
        entry.audio_connection_active = true;
        true
    }

    /// Encola PCM recibido para todas las sesiones del juego; al saturar
    /// descarta los chunks antiguos (CR-003/CR-174).
    pub fn push_audio(&self, game_id: &str, pcm: Vec<u8>) -> bool {
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        if !entry.audio_connection_active {
            return false;
        }
        while entry.audio_chunks.len() >= 8 {
            entry.audio_chunks.pop_front();
        }
        let seq = entry.audio_next_seq;
        entry.audio_next_seq = entry.audio_next_seq.wrapping_add(1);
        entry.audio_chunks.push_back((seq, pcm));
        true
    }

    /// Cursor inicial de audio de una sesión: los chunks anteriores al
    /// momento de seleccionar no se reproducen (audio en vivo, CR-174).
    pub fn audio_cursor(&self, game_id: &str) -> u64 {
        lock_or_reset(&self.games)
            .get(game_id)
            .map_or(0, |entry| entry.audio_next_seq)
    }

    /// Siguiente chunk de audio para el cursor de la sesión, sin consumirlo
    /// (las demás sesiones leen los mismos chunks).
    pub fn pop_audio_after(&self, game_id: &str, cursor: &mut u64) -> Option<((u32, u8), Vec<u8>)> {
        let mut games = lock_or_reset(&self.games);
        let entry = games.get_mut(game_id)?;
        let (rate, channels) = entry.audio_start?;
        if entry.audio_chunks.is_empty() {
            return None;
        }
        if *cursor < entry.audio_chunks.front()?.0 {
            // La sesión se atrasó más que la ventana de 8 chunks: salta al
            // más antiguo disponible en vez de quedarse muda para siempre.
            *cursor = entry.audio_chunks.front()?.0;
        }
        let (seq, pcm) = entry
            .audio_chunks
            .iter()
            .find(|(seq, _)| *seq >= *cursor)?
            .clone();
        *cursor = seq.wrapping_add(1);
        Some(((rate, channels), pcm))
    }

    /// Encola un patrón de vibración de un juego vivo (CR-033). Al
    /// saturar descarta los más antiguos: solo importa el último estado.
    pub fn push_rumble(&self, game_id: &str, pattern: Vec<u8>) -> bool {
        if !self
            .integration(game_id)
            .supports_message(MessageKind::Rumble)
        {
            return false;
        }
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        while entry.rumble_queue.len() >= 8 {
            entry.rumble_queue.pop_front();
        }
        let seq = entry.rumble_next_seq;
        entry.rumble_next_seq = entry.rumble_next_seq.wrapping_add(1);
        entry.rumble_queue.push_back((seq, pattern));
        true
    }

    /// Cursor inicial de rumble de una sesión (solo patrones posteriores).
    pub fn rumble_cursor(&self, game_id: &str) -> u64 {
        lock_or_reset(&self.games)
            .get(game_id)
            .map_or(0, |entry| entry.rumble_next_seq)
    }

    /// Siguiente patrón de vibración para el cursor de la sesión, sin
    /// consumirlo (CR-033/CR-174).
    pub fn pop_rumble_after(&self, game_id: &str, cursor: &mut u64) -> Option<Vec<u8>> {
        let mut games = lock_or_reset(&self.games);
        let entry = games.get_mut(game_id)?;
        if entry.rumble_queue.is_empty() {
            return None;
        }
        if *cursor < entry.rumble_queue.front()?.0 {
            *cursor = entry.rumble_queue.front()?.0;
        }
        let (seq, pattern) = entry
            .rumble_queue
            .iter()
            .find(|(seq, _)| *seq >= *cursor)?
            .clone();
        *cursor = seq.wrapping_add(1);
        Some(pattern)
    }

    /// CR-053: guarda la última línea `video_stage_stats` del juego vivo
    /// (ya validada por `GameMsg::decode` en la recepción). La de la sesión
    /// drena con `pop_video_stage_stats`: una por juego y ventana.
    pub fn push_video_stage_stats(&self, game_id: &str, line: String) -> bool {
        if !self
            .integration(game_id)
            .supports_message(MessageKind::VideoStageStats)
        {
            return false;
        }
        match lock_or_reset(&self.games).get_mut(game_id) {
            Some(entry) => {
                let seq = entry.video_stage_seq;
                entry.video_stage_seq = entry.video_stage_seq.wrapping_add(1);
                entry.video_stage_line = Some((seq, line));
                true
            }
            None => false,
        }
    }

    /// CR-053: toma la línea vigente de etapas del juego (el drenado la
    /// consume; sin actividad la entrada queda vacía hasta el flush
    /// siguiente, nada se reencola).
    pub fn pop_video_stage_stats(&self, game_id: &str) -> Option<String> {
        lock_or_reset(&self.games)
            .get_mut(game_id)?
            .video_stage_line
            .take()
            .map(|(_, line)| line)
    }

    /// CR-174: línea de etapas con `seq` para difundirla a todas las
    /// sesiones sin que una se la lleve.
    pub fn latest_video_stage_stats(&self, game_id: &str) -> Option<(u64, String)> {
        lock_or_reset(&self.games)
            .get(game_id)?
            .video_stage_line
            .clone()
    }

    /// Registra un cambio de demanda de cámara (CR-038): actualiza el
    /// último estado vigente y encola la entrega a la sesión.
    pub fn push_camera_request(&self, game_id: &str, on: bool) -> bool {
        if !self
            .integration(game_id)
            .supports_message(MessageKind::CameraRequest)
        {
            return false;
        }
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        while entry.camera_request_queue.len() >= 8 {
            entry.camera_request_queue.pop_front();
        }
        entry.camera_request_last = Some(on);
        entry.camera_request_queue.push_back(on);
        true
    }

    /// Reencola el último estado vigente de cámara (CR-038) para una sesión
    /// que acaba de seleccionar el juego; no altera `camera_request_last`.
    pub fn requeue_camera_request(&self, game_id: &str) -> bool {
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        let Some(on) = entry.camera_request_last else {
            return false;
        };
        while entry.camera_request_queue.len() >= 8 {
            entry.camera_request_queue.pop_front();
        }
        entry.camera_request_queue.push_back(on);
        true
    }

    /// Siguiente estado de camera_request pendiente (CR-038).
    pub fn pop_camera_request(&self, game_id: &str) -> Option<bool> {
        lock_or_reset(&self.games)
            .get_mut(game_id)?
            .camera_request_queue
            .pop_front()
    }

    /// Último estado de camera_request para difundirlo a todas las sesiones
    /// (CR-174).
    pub fn camera_request(&self, game_id: &str) -> Option<bool> {
        lock_or_reset(&self.games).get(game_id)?.camera_request_last
    }

    /// Registra un cambio de demanda de micrófono (CR-035): actualiza el
    /// último estado vigente y encola la entrega a la sesión.
    pub fn push_mic_request(&self, game_id: &str, on: bool) -> bool {
        if !self
            .integration(game_id)
            .supports_message(MessageKind::MicRequest)
        {
            return false;
        }
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        while entry.mic_request_queue.len() >= 8 {
            entry.mic_request_queue.pop_front();
        }
        entry.mic_request_last = Some(on);
        entry.mic_request_queue.push_back(on);
        true
    }

    /// Reencola el último estado vigente de micrófono (CR-035) para una
    /// sesión que acaba de seleccionar el juego.
    pub fn requeue_mic_request(&self, game_id: &str) -> bool {
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        let Some(on) = entry.mic_request_last else {
            return false;
        };
        while entry.mic_request_queue.len() >= 8 {
            entry.mic_request_queue.pop_front();
        }
        entry.mic_request_queue.push_back(on);
        true
    }

    /// Siguiente estado de mic_request pendiente (CR-035).
    pub fn pop_mic_request(&self, game_id: &str) -> Option<bool> {
        lock_or_reset(&self.games)
            .get_mut(game_id)?
            .mic_request_queue
            .pop_front()
    }

    /// Último estado de mic_request para difundirlo a todas las sesiones
    /// (CR-174).
    pub fn mic_request(&self, game_id: &str) -> Option<bool> {
        lock_or_reset(&self.games).get(game_id)?.mic_request_last
    }

    /// Registra un cambio de demanda del teclado del juego (CR-044):
    /// actualiza el último estado vigente y encola la entrega a la sesión.
    pub fn push_keyboard_request(&self, game_id: &str, demand: KeyboardDemand) -> bool {
        if !self
            .integration(game_id)
            .supports_message(MessageKind::KeyboardRequest)
        {
            return false;
        }
        if demand.on && demand.max_length == 0 {
            return false;
        }
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        while entry.keyboard_request_queue.len() >= 8 {
            entry.keyboard_request_queue.pop_front();
        }
        entry.keyboard_request_last = Some(demand.clone());
        entry.keyboard_request_queue.push_back(demand);
        true
    }

    /// Reencola el último estado vigente del teclado (CR-044) para una
    /// sesión que acaba de seleccionar el juego.
    pub fn requeue_keyboard_request(&self, game_id: &str) -> bool {
        let mut games = lock_or_reset(&self.games);
        let Some(entry) = games.get_mut(game_id) else {
            return false;
        };
        let Some(demand) = entry.keyboard_request_last.clone() else {
            return false;
        };
        while entry.keyboard_request_queue.len() >= 8 {
            entry.keyboard_request_queue.pop_front();
        }
        entry.keyboard_request_queue.push_back(demand);
        true
    }

    /// Siguiente estado de keyboard_request pendiente (CR-044).
    pub fn pop_keyboard_request(&self, game_id: &str) -> Option<KeyboardDemand> {
        lock_or_reset(&self.games)
            .get_mut(game_id)?
            .keyboard_request_queue
            .pop_front()
    }

    /// Último estado del teclado para difundirlo a todas las sesiones
    /// (CR-174).
    pub fn keyboard_request(&self, game_id: &str) -> Option<KeyboardDemand> {
        lock_or_reset(&self.games)
            .get(game_id)?
            .keyboard_request_last
            .clone()
    }

    /// Retira una fuente de audio al recibir stop o perder su conexión.
    pub fn stop_audio(&self, game_id: &str) -> Option<(u32, u8)> {
        let mut games = lock_or_reset(&self.games);
        let entry = games.get_mut(game_id)?;
        entry.audio_connection_active = false;
        entry.audio_chunks.clear();
        entry.audio_start.take()
    }

    /// Indica si el juego mantiene una fuente PCM activa.
    pub fn audio_active(&self, game_id: &str) -> bool {
        lock_or_reset(&self.games)
            .get(game_id)
            .is_some_and(|entry| entry.audio_start.is_some())
    }

    /// Audio pendiente para consumo destructivo heredado (tests). La
    /// producción usa `pop_audio_after` para difundir a todas las sesiones.
    pub fn pop_audio(&self, game_id: &str) -> Option<((u32, u8), Vec<u8>)> {
        let mut games = lock_or_reset(&self.games);
        let entry = games.get_mut(game_id)?;
        let start = entry.audio_start?;
        let (_, pcm) = entry.audio_chunks.pop_front()?;
        Some((start, pcm))
    }

    /// Formato vigente de una fuente de audio activa.
    pub fn audio_params(&self, game_id: &str) -> Option<(u32, u8)> {
        lock_or_reset(&self.games)
            .get(game_id)
            .and_then(|entry| entry.audio_start)
    }

    /// Indica si un juego tiene una fuente PCM activa.
    pub fn has_audio_source(&self, game_id: &str) -> bool {
        lock_or_reset(&self.games)
            .get(game_id)
            .is_some_and(|entry| entry.audio_start.is_some())
    }

    /// Fuente preferente heredada para pruebas/compatibilidad interna.
    pub fn preferred_source(&self) -> Option<(String, GameFrame)> {
        lock_or_reset(&self.games)
            .iter()
            .find_map(|(id, entry)| entry.last_frame.clone().map(|frame| (id.clone(), frame)))
    }

    /// Conserva el último `input_report` aceptado para la sesión y lo reenvía
    /// únicamente al Plugin seleccionado si el manifiesto habilita la ruta.
    /// Devuelve false si no hay destino vivo o la integración no la soporta.
    pub fn retain_and_send_input(&self, game_id: Option<&str>, line: &str) -> bool {
        let Some(game_id) = game_id else {
            return false;
        };
        self.send_message(game_id, MessageKind::InputReport, line)
    }

    /// CR-052: toma el escritor de una entrada bajo el lock del mapa y lo
    /// devuelve SUELTO del mapa: la escritura al socket ocurre fuera del
    /// lock global, así que un envío lento de una entrada no retiene las
    /// escrituras de las demás ni las ops del registro (inputs, listas, bajas).
    /// El `Arc` clonado se vuelve inválido solo cuando la entrada muere; el
    /// bloqueo del escritor por entrada garantiza atomicidad NDJSON sin el mapa.
    fn game_writer(&self, game_id: Option<&str>) -> Option<Arc<Mutex<TcpStream>>> {
        let game_id = game_id?;
        let games = lock_or_reset(&self.games);
        games.get(game_id).map(|entry| Arc::clone(&entry.writer))
    }

    /// Envía al Plugin seleccionado la resolución y el bitrate configurados en
    /// la sesión Android (CR-027/CR-030). El framerate ya no viaja ni se
    /// reenvía: sin tope ni pacing (CR-029), la tasa es la que sostenga
    /// captura+encoder. El adaptador aplica w/h SOLO al framebuffer del
    /// GamePad (DRC); la resolución del juego en TV no cambia.
    pub fn send_video_config(
        &self,
        game_id: &str,
        width: u16,
        height: u16,
        bitrate_kbps: u32,
    ) -> bool {
        if !self
            .integration(game_id)
            .supports_message(MessageKind::VideoConfig)
        {
            return false;
        }
        // CR-074: el 0 atraviesa como centinela de nativo (el adaptador
        // reinicia ambos ejes ante cualquier 0); el resto se clampcea.
        let clamp_or_native = |dim: u16, max: u16| {
            if dim == 0 {
                0
            } else {
                dim.clamp(twinpad_core::stream::MIN_DIM, max)
            }
        };
        let (width, height) = (
            clamp_or_native(width, twinpad_core::stream::MAX_WIDTH),
            clamp_or_native(height, twinpad_core::stream::MAX_HEIGHT),
        );
        // SPEC-003 §4.1 (CR-146): el bitrate del encoder vive en
        // 1 000–30 000 kbps; el mismo rango acota lo que se reenvía.
        let bitrate_kbps = bitrate_kbps.clamp(1_000, 30_000);
        let line = format!(
            "{{\"type\":\"video_config\",\"w\":{width},\"h\":{height},\"bitrate_kbps\":{bitrate_kbps}}}"
        );
        Self::write_line_to(self.game_writer(Some(game_id)), &line)
    }

    /// Envía `video_config` a todos los hosts vivos que lo soportan. La
    /// escalera de bitrate es global y no conoce una sesión concreta.
    pub fn send_video_config_to_supported(
        &self,
        width: u16,
        height: u16,
        bitrate_kbps: u32,
    ) -> bool {
        let mut sent = false;
        for game_id in self.live_ids_where(MessageKind::VideoConfig) {
            sent |= self.send_video_config(&game_id, width, height, bitrate_kbps);
        }
        sent
    }

    /// Reenvía una access unit de la cámara frontal (CR-034). No se persiste:
    /// si el Plugin no está vivo o su integración no la soporta, se descarta.
    pub fn send_camera_frame(&self, game_id: &str, line: &str) -> bool {
        self.send_message(game_id, MessageKind::CameraFrame, line)
    }

    /// Reenvía un chunk de PCM del micrófono del teléfono (CR-035).
    /// No se persiste: si el Plugin no está vivo, el chunk se descarta.
    pub fn send_mic_chunk(&self, game_id: &str, line: &str) -> bool {
        self.send_message(game_id, MessageKind::MicChunk, line)
    }

    /// Reenvía el texto tecleado desde el teléfono (CR-044).
    /// No se persiste: si el Plugin no está vivo, el texto se descarta.
    pub fn send_keyboard_input(&self, game_id: &str, line: &str) -> bool {
        self.send_message(game_id, MessageKind::KeyboardInput, line)
    }

    /// Reenvía la lectura NFC de un Amiibo del teléfono (CR-126).
    /// Solo con el Plugin vivo Y seleccionado; no se persiste en el Servidor.
    pub fn send_amiibo_tag(&self, game_id: &str, line: &str, selected: bool) -> bool {
        selected && self.send_message(game_id, MessageKind::AmiiboTag, line)
    }

    /// Solicita una IDR inmediata (CR-051, SPEC-003 §8.2). Se dispara cuando
    /// un cliente media se (re)autentica: el teléfono recupera la imagen en el
    /// siguiente frame sin esperar la cadencia periódica de IDR (~1 s) del
    /// encoder. No se persiste: sin Plugin vivo no hay efecto.
    pub fn send_video_force_idr(&self, game_id: &str) -> bool {
        self.send_message(
            game_id,
            MessageKind::VideoForceIdr,
            "{\"type\":\"video_force_idr\"}",
        )
    }

    /// Solicita IDR a todos los hosts vivos que lo soportan (hooks media sin
    /// sesión asociada).
    pub fn send_video_force_idr_to_supported(&self) -> bool {
        let mut sent = false;
        for game_id in self.live_ids_where(MessageKind::VideoForceIdr) {
            sent |= self.send_video_force_idr(&game_id);
        }
        sent
    }

    /// CR-106: reinicia el filtro de `seq` de input del Plugin al seleccionar
    /// el juego. No se persiste: sin Plugin vivo no hay efecto.
    pub fn send_input_reset(&self, game_id: &str) -> bool {
        self.send_message(
            game_id,
            MessageKind::InputReset,
            "{\"type\":\"input_reset\"}",
        )
    }

    /// Entrega el snapshot inicial a un Plugin recién seleccionado.
    pub fn send_input_snapshot(&self, game_id: &str, snapshot: &str) -> bool {
        self.send_message(game_id, MessageKind::InputReport, snapshot)
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_video_config(&self, width: u16, height: u16, bitrate_kbps: u32) -> bool {
        self.send_video_config("cemu", width, height, bitrate_kbps)
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_camera_frame(&self, line: &str) -> bool {
        self.send_camera_frame("cemu", line)
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_mic_chunk(&self, line: &str) -> bool {
        self.send_mic_chunk("cemu", line)
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_keyboard_input(&self, line: &str) -> bool {
        self.send_keyboard_input("cemu", line)
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_amiibo_tag(&self, line: &str, cemu_selected: bool) -> bool {
        self.send_amiibo_tag("cemu", line, cemu_selected)
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_video_force_idr(&self) -> bool {
        self.send_video_force_idr("cemu")
    }

    /// Compatibilidad interna de los tests existentes centrados en Cemu.
    #[cfg(test)]
    pub fn send_cemu_input_reset(&self) -> bool {
        self.send_input_reset("cemu")
    }

    /// Mantiene el test de forwarding legacy centrado en Cemu.
    #[cfg(test)]
    pub fn send_cemu_input(&self, line: &str) -> bool {
        self.retain_and_send_input(Some("cemu"), line)
    }

    /// Entrega un mensaje al Plugin si el manifiesto lo habilita.
    fn send_message(&self, game_id: &str, message: MessageKind, line: &str) -> bool {
        self.integration(game_id).supports_message(message)
            && Self::write_line_to(self.game_writer(Some(game_id)), line)
    }

    /// Snapshot de los `game_id` vivos que habilitan un mensaje.
    fn live_ids_where(&self, message: MessageKind) -> Vec<String> {
        let ids: Vec<String> = lock_or_reset(&self.games).keys().cloned().collect();
        ids.into_iter()
            .filter(|game_id| self.integration(game_id).supports_message(message))
            .collect()
    }

    /// CR-052: escribe la línea completa (con '\n' y flush) bajo el lock del
    /// escritor de la entrada — sin el lock del registro. Sin destino o con
    /// mutex envenenado devuelve false.
    fn write_line_to(writer: Option<Arc<Mutex<TcpStream>>>, line: &str) -> bool {
        use std::io::Write;
        let Some(writer) = writer else { return false };
        let mut stream = writer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        stream
            .write_all(line.as_bytes())
            .and_then(|_| stream.write_all(b"\n"))
            .and_then(|_| stream.flush())
            .is_ok()
    }
}

/// Toma el lock; envenenado → degrada a registro vacío (seguro: los juegos
/// "perdidos" re-anuncian o se detectan al caer sus conexiones).
fn lock_or_reset<'a>(
    mutex: &'a Mutex<BTreeMap<String, GameEntry>>,
) -> std::sync::MutexGuard<'a, BTreeMap<String, GameEntry>> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Callback de publicación: se invoca con la lista vigente cada vez que el
/// registro cambia (§7 paso 3: el server publica a las sesiones activas).
pub type Publisher = dyn Fn(&[GameInfo]) + Send + Sync;

/// Bucle del listener IPC (ADR-008): un hilo por conexión de juego; al caer,
/// retira el juego y publica la lista nueva. Bloquea el hilo caller.
pub fn run_ipc_listener(
    listener: TcpListener,
    registry: std::sync::Arc<GameRegistry>,
    publish: std::sync::Arc<Publisher>,
) {
    run_ipc_listener_with_media(listener, registry, publish, None);
}

/// Variante de [`run_ipc_listener`] que, con hub media presente (CR-051),
/// también alimenta el canal binario con los `game_frame` del SDK.
pub fn run_ipc_listener_with_media(
    listener: TcpListener,
    registry: std::sync::Arc<GameRegistry>,
    publish: std::sync::Arc<Publisher>,
    media_hub: Option<Arc<MediaHub>>,
) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let registry = std::sync::Arc::clone(&registry);
        let publish = std::sync::Arc::clone(&publish);
        let media_hub = media_hub.clone();
        std::thread::spawn(move || {
            handle_game_connection(stream, &registry, publish.as_ref(), media_hub.as_deref())
        });
    }
}

/// Listener de PCM: valida anuncio/capability y mantiene una sola fuente por juego.
pub fn run_audio_ipc_listener(listener: TcpListener, registry: Arc<GameRegistry>) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let registry = Arc::clone(&registry);
        std::thread::spawn(move || handle_audio_connection(stream, &registry));
    }
}

fn handle_audio_connection(stream: TcpStream, registry: &GameRegistry) {
    let Ok(reader_stream) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader_stream);
    let Some(line) = read_line_with_timeout(&mut reader, ANNOUNCE_TIMEOUT) else {
        return;
    };
    let Ok(twinpad_core::game_audio::GameAudioMsg::Start {
        game_id,
        rate,
        channels,
        ..
    }) = twinpad_core::game_audio::GameAudioMsg::decode(&line)
    else {
        return;
    };
    if !registry.start_audio(&game_id, rate, channels) {
        return;
    }
    while let Some(line) = read_line(&mut reader) {
        match twinpad_core::game_audio::GameAudioMsg::decode(&line) {
            Ok(twinpad_core::game_audio::GameAudioMsg::Chunk {
                game_id: id, data, ..
            }) if id == game_id => {
                use base64::Engine as _;
                if let Ok(pcm) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(data) {
                    registry.push_audio(&game_id, pcm);
                }
            }
            Ok(twinpad_core::game_audio::GameAudioMsg::Stop { game_id: id }) if id == game_id => {
                break;
            }
            _ => break,
        }
    }
    registry.stop_audio(&game_id);
}

/// Ciclo de vida de una conexión de juego: anuncio → registro → espera → baja.
fn handle_game_connection(
    stream: TcpStream,
    registry: &GameRegistry,
    publish: &Publisher,
    media_hub: Option<&MediaHub>,
) {
    let Ok(reader_stream) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader_stream);
    let Some(line) = read_line_with_timeout(&mut reader, ANNOUNCE_TIMEOUT) else {
        return; // conexión muda o caída: nunca estuvo disponible
    };
    let Ok(GameMsg::GameAnnounce { game }) = GameMsg::decode(&line) else {
        println!("Anuncio de juego inválido descartado.");
        return;
    };

    match registry.register(game.clone(), stream) {
        Ok(()) => {}
        Err(RegisterError::Duplicate) => {
            println!(
                "Anuncio rechazado: game_id '{}' duplicado (§9).",
                game.game_id
            );
            return;
        }
    }
    println!(
        "Juego compatible disponible: {} ({}) — {} en total.",
        game.game_name,
        game.game_id,
        registry.len()
    );
    publish(&registry.list());

    // Liveness: la conexión viva es el anuncio vivo (ADR-008). EOF = fin.
    // REQ-006 AC-2: además de mantener viva la conexión, cada línea puede
    // ser un `game_frame` con el contenido de la Segunda pantalla del juego;
    // se decodifica estrictamente (E4 en la frontera) y se retiene el
    // último para el emisor de SPEC-003.
    loop {
        let Some(line) = read_line(&mut reader) else {
            if registry.unregister(&game.game_id) {
                println!(
                    "Juego compatible fuera de línea: {} ({}).",
                    game.game_name, game.game_id
                );
                publish(&registry.list());
            }
            if let Some(hub) = media_hub {
                hub.clear_game(&game.game_id);
            }
            return;
        };
        if line.is_empty() {
            continue;
        }
        match GameMsg::decode(&line) {
            Ok(GameMsg::GameFrame {
                gfn,
                w,
                h,
                fmt,
                ts_capture_us,
                idr,
                data,
            }) => match decode_frame_data(&data, w, h, fmt) {
                Ok(bytes) => {
                    let frame = GameFrame {
                        gfn,
                        w,
                        h,
                        fmt,
                        ts_capture_us,
                        idr,
                        data: bytes.into(),
                    };
                    if fmt == twinpad_core::stream::FrameFormat::H264 {
                        if registry.store_access_unit(&game.game_id, frame.clone()) {
                            if let (Some(hub), Some(timestamp_us), Some(is_idr)) =
                                (media_hub, ts_capture_us, idr)
                            {
                                hub.publish(MediaSource {
                                    game_id: game.game_id.clone(),
                                    width: w,
                                    height: h,
                                    latest: AccessUnit {
                                        fn_: gfn,
                                        timestamp_us,
                                        idr: is_idr,
                                        annex_b: frame.data,
                                    },
                                });
                            }
                        }
                    } else {
                        registry.store_frame(&game.game_id, frame);
                    }
                }
                Err(_) => println!("game_frame inválido de '{}' descartado.", game.game_id),
            },
            Ok(GameMsg::Rumble { length, data }) => {
                use base64::Engine as _;
                if let Ok(pattern) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(&data)
                {
                    if pattern.len() == usize::from(length) {
                        registry.push_rumble(&game.game_id, pattern);
                    }
                }
            }
            // CR-038: demanda vigente de la cámara; el drenaje por sesión en
            // `spawn_game_audio_forwarding` la entrega al teléfono.
            Ok(GameMsg::CameraRequest { on }) => {
                registry.push_camera_request(&game.game_id, on);
            }
            // CR-053: telemetría de etapas del pipeline de video; la última
            // de cada ventana de 5 s drena a la sesión seleccionada.
            Ok(GameMsg::VideoStageStats { .. }) => {
                registry.push_video_stage_stats(&game.game_id, line.clone());
            }
            // CR-035: demanda vigente del micrófono; el drenaje por sesión
            // la entrega al teléfono.
            Ok(GameMsg::MicRequest { on }) => {
                registry.push_mic_request(&game.game_id, on);
            }
            // CR-044: demanda vigente del teclado del juego; el drenaje
            // por sesión la entrega al teléfono. El texto ya llega en
            // base64url validado por GameMsg::decode y viaja bit a bit.
            Ok(GameMsg::KeyboardRequest {
                on,
                text,
                max_length,
            }) => {
                registry.push_keyboard_request(
                    &game.game_id,
                    KeyboardDemand {
                        on,
                        text: text.unwrap_or_default(),
                        max_length: max_length.unwrap_or(0),
                    },
                );
            }
            // CR-218: captura del táctil de un Plugin con `touch_consumption`.
            Ok(GameMsg::InputCapture { on }) => {
                registry.set_touch_capture(&game.game_id, on);
            }
            Ok(_) => {} // otro mensaje sobre la conexión viva: ignorado en v1
            Err(_) => println!("Línea inválida de '{}' descartada (E4).", game.game_id),
        }
    }
}

/// Decodifica el base64url de un `game_frame` (ya validado en rangos por
/// [`GameMsg::decode`]); error si la longitud no es `w×h×bpp`.
fn decode_frame_data(
    data: &str,
    w: u16,
    h: u16,
    fmt: twinpad_core::stream::FrameFormat,
) -> Result<Vec<u8>, ()> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(data)
        .map_err(|_| ())?;
    // `h264` tiene tamaño libre (access unit): solo los formatos crudos
    // deben medir exactamente w×h×bpp.
    match fmt.bytes_per_pixel() {
        Some(bpp) if bytes.len() == usize::from(w) * usize::from(h) * bpp => Ok(bytes),
        Some(_) => Err(()),
        None => Ok(bytes),
    }
}

fn read_line_with_timeout(reader: &mut BufReader<TcpStream>, timeout: Duration) -> Option<String> {
    reader.get_ref().set_read_timeout(Some(timeout)).ok()?;
    let line = read_line(reader);
    // SPEC-006 §5 R2: el timeout solo cubre la espera del anuncio. La conexión
    // viva debe quedar sin deadline: un Plugin puede no escribir más líneas por
    // el canal primario y seguir enviando vídeo por el canal media.
    let _ = reader.get_ref().set_read_timeout(None);
    line
}

fn read_line(reader: &mut BufReader<TcpStream>) -> Option<String> {
    let mut buf = String::new();
    match reader.read_line(&mut buf) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(buf.trim_end_matches('\n').to_string()),
    }
}

// ENG §6: unwrap permitido solo en tests.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn loopback_pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let client = TcpStream::connect(addr).unwrap();
        let (server_side, _) = listener.accept().unwrap();
        (server_side, client)
    }

    fn info(id: &str) -> GameInfo {
        GameInfo {
            game_id: id.into(),
            game_name: format!("Juego {id}"),
            capabilities: vec!["second_screen".into()],
        }
    }

    // TEST-0316 — verifies SPEC-006 §5 R2: leer el anuncio con timeout deja
    // la conexión viva sin ese timeout, para que un Plugin que no escribe más
    // líneas por el canal primario no se desregistre a los 10 s.
    #[test]
    fn announce_read_clears_socket_timeout() {
        use std::io::Write;

        let (server_side, mut client_side) = loopback_pair();
        client_side
            .write_all(b"{\"type\":\"game_announce\"}\n")
            .unwrap();

        let mut reader = BufReader::new(server_side);
        let line = read_line_with_timeout(&mut reader, Duration::from_millis(100));
        assert_eq!(line.as_deref(), Some("{\"type\":\"game_announce\"}"));
        assert_eq!(
            reader.get_ref().read_timeout().unwrap(),
            None,
            "el timeout del anuncio no debe quedar fijado en la conexión viva"
        );

        client_side
            .write_all(b"{\"type\":\"input_reset\"}\n")
            .unwrap();
        assert_eq!(
            read_line(&mut reader).as_deref(),
            Some("{\"type\":\"input_reset\"}")
        );
    }

    // TEST-033 — verifies SPEC-006: preferred-source snapshots share frame bytes without copying.
    #[test]
    fn preferred_source_shares_rgb_frame_storage() {
        let registry = GameRegistry::new();
        let (stream, _peer) = loopback_pair();
        registry.register(info("pacdemo"), stream).unwrap();
        let pixels: Arc<[u8]> = vec![9; 16 * 16 * 3].into();
        let original_ptr = pixels.as_ptr();
        assert!(registry.store_frame(
            "pacdemo",
            GameFrame {
                gfn: 0,
                w: 16,
                h: 16,
                fmt: twinpad_core::stream::FrameFormat::Rgb8,
                ts_capture_us: None,
                idr: None,
                data: Arc::clone(&pixels),
            },
        ));

        let (_, shared) = registry.preferred_source().unwrap();
        assert_eq!(shared.data.as_ptr(), original_ptr);
    }

    #[test]
    fn registered_game_is_listed_sorted() {
        let registry = GameRegistry::new();
        let (s1, _c1) = loopback_pair();
        let (s2, _c2) = loopback_pair();
        registry.register(info("zeta"), s1).unwrap();
        registry.register(info("alfa"), s2).unwrap();
        let list = registry.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].game_id, "alfa"); // §5: orden por game_id
        assert_eq!(registry.len(), 2);
    }

    // TEST-0288 — verifies SPEC-004 §8.4 (CR-177): solo la integración viva
    // que anunció `input_consumption` suprime el espejo del `input_report` en
    // el DualSense virtual, porque su Plugin ya lo aplica al juego. Un host que
    // no la anuncia —Cemu, o uno sin Plugin vivo— conserva el espejo: es su
    // única vía para que el juego reciba el mando.
    #[test]
    fn announced_input_consumption_suppresses_the_virtual_pad_mirror() {
        let registry = GameRegistry::new();
        let (plugin, _peer) = loopback_pair();
        let mut consumer = info("retroarch");
        consumer.capabilities = vec!["second_screen".into(), "input_consumption".into()];
        registry.register(consumer, plugin).unwrap();
        let (other, _peer) = loopback_pair();
        registry.register(info("cemu"), other).unwrap();

        assert!(registry.consumes_input("retroarch"));
        assert!(!registry.consumes_input("cemu")); // anuncia solo second_screen
        assert!(!registry.consumes_input("sin-anuncio"));
    }

    // TEST-0320 — verifies SPEC-004 §8.4/SPEC-006 §4 (CR-218): con
    // `touch_consumption` el espejo es completo por defecto y deja de llevar
    // el punto táctil solo mientras el Plugin captura; `input_consumption`
    // sigue dejando el mando en neutro.
    #[test]
    fn touch_consumption_only_removes_touch_while_capture_is_on() {
        let registry = GameRegistry::new();
        let (touch, _peer) = loopback_pair();
        let mut touch_game = info("retroarch");
        touch_game.capabilities = vec!["second_screen".into(), "touch_consumption".into()];
        registry.register(touch_game, touch).unwrap();
        let (full, _peer) = loopback_pair();
        let mut full_game = info("dusklight");
        full_game.capabilities = vec!["second_screen".into(), "input_consumption".into()];
        registry.register(full_game, full).unwrap();
        let (plain, _peer) = loopback_pair();
        registry.register(info("cemu"), plain).unwrap();

        assert!(registry.consumes_touch("retroarch"));
        assert!(!registry.consumes_input("retroarch"));
        assert_eq!(
            registry.virtual_pad_mirror("retroarch"),
            VirtualPadMirror::Full
        );
        assert!(registry.set_touch_capture("retroarch", true));
        assert_eq!(
            registry.virtual_pad_mirror("retroarch"),
            VirtualPadMirror::WithoutTouch
        );
        assert!(registry.set_touch_capture("retroarch", false));
        assert_eq!(
            registry.virtual_pad_mirror("retroarch"),
            VirtualPadMirror::Full
        );

        assert!(!registry.set_touch_capture("cemu", true));
        assert_eq!(registry.virtual_pad_mirror("cemu"), VirtualPadMirror::Full);
        assert!(!registry.set_touch_capture("dusklight", true));
        assert_eq!(
            registry.virtual_pad_mirror("dusklight"),
            VirtualPadMirror::Neutral
        );
        assert_eq!(
            registry.virtual_pad_mirror("sin-anuncio"),
            VirtualPadMirror::Full
        );
    }

    // TEST-044 — verifies SPEC-006/CR-005: NDJSON input is forwarded to a live Cemu adapter.
    #[test]
    fn cemu_input_is_forwarded_to_live_adapter_only() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into(), "audio".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.send_cemu_input(r#"{"type":"input_report","seq":1}"#));
        let mut line = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(line, "{\"type\":\"input_report\",\"seq\":1}\n");
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_input("{}"));
    }

    // TEST-094 — verifies SPEC-006 (CR-034): `camera_frame` reaches only the live Cemu
    // Plugin, is forwarded as-is, and is dropped (not stored) when Cemu is not live.    // TEST-0116 — verifies DES-004 §7.4 (CR-053): `video_stage_stats` drain per
    // install game returns the latest line once and ignores dead games.
    #[test]
    fn video_stage_stats_drains_latest_line_per_live_game() {
        let registry = GameRegistry::new();
        let stale = r#"{"type":"video_stage_stats","window_ms":5000,"stages":[],"events":[]}"#;
        let fresh = r#"{"type":"video_stage_stats","window_ms":5000,"stages":[{"stage":"pixel_convert","count":120,"avg_us":210,"max_us":480}],"events":[]}"#;
        assert!(!registry.push_video_stage_stats("cemu", stale.to_string()));

        let (server_side, _client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();

        // La última ventana gana: la «stale» queda reemplazada.
        assert!(registry.push_video_stage_stats("cemu", stale.to_string()));
        assert!(registry.push_video_stage_stats("cemu", fresh.to_string()));
        assert_eq!(
            registry.pop_video_stage_stats("cemu").as_deref(),
            Some(fresh)
        );
        // Consumida una vez: nada queda pendiente hasta el siguiente flush.
        assert_eq!(registry.pop_video_stage_stats("cemu"), None);
        // Sólo el juego indicado.
        assert_eq!(registry.pop_video_stage_stats("other"), None);
        registry.unregister("cemu");
        assert!(!registry.push_video_stage_stats("cemu", fresh.to_string()));
    }

    #[test]
    fn camera_frame_routes_only_to_selected_cemu() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        let line =
            r#"{"type":"camera_frame","w":320,"h":240,"ts_capture_us":0,"idr":true,"data":"AAEC"}"#;
        assert!(!registry.send_cemu_camera_frame(line));

        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.send_cemu_camera_frame(line));
        let mut received = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut received)
            .unwrap();
        assert_eq!(received, format!("{line}\n"));
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_camera_frame(line));
    }

    // TEST-0221 — verifies SPEC-006 (CR-126): `amiibo_tag` reaches only the live,
    // selected Cemu Plugin, as a single exact line, and is discarded otherwise.
    #[test]
    fn amiibo_tag_routes_only_to_selected_cemu() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        let line = r#"{"type":"amiibo_tag","present":false}"#;
        // Sin Cemu vivo no hay destino aunque esté seleccionado.
        assert!(!registry.send_cemu_amiibo_tag(line, true));

        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        // Cemu vivo pero no seleccionado: se descarta.
        assert!(!registry.send_cemu_amiibo_tag(line, false));
        // Cemu vivo y seleccionado: llega exactamente una línea.
        assert!(registry.send_cemu_amiibo_tag(line, true));
        let mut received = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut received)
            .unwrap();
        assert_eq!(received, format!("{line}\n"));
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_amiibo_tag(line, true));
    }

    // TEST-0202 — verifies CR-106: the input reset reaches only the live Cemu Plugin,
    // as a single exact line, and is a no-op without it.
    #[test]
    fn input_reset_reaches_only_live_cemu() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        assert!(!registry.send_cemu_input_reset());

        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.send_cemu_input_reset());
        let mut received = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut received)
            .unwrap();
        assert_eq!(received, "{\"type\":\"input_reset\"}\n");
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_input_reset());
    }

    // TEST-0113 — verifies SPEC-003 §8.2 (CR-051): the IDR request reaches only the
    // live Cemu Plugin, as a single exact line, and is a no-op without it.
    #[test]
    fn video_force_idr_reaches_only_live_cemu() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        assert!(!registry.send_cemu_video_force_idr());

        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.send_cemu_video_force_idr());
        let mut received = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut received)
            .unwrap();
        assert_eq!(received, "{\"type\":\"video_force_idr\"}\n");
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_video_force_idr());
    }

    // TEST-0114 — verifies CR-052: a blocked write on one entry's socket (peer not
    // draining) does not block registry operations; the map lock is released
    // before the socket write happens.
    #[test]
    fn slow_entry_write_does_not_block_registry_operations() {
        use std::io::Read;
        use std::sync::atomic::AtomicBool;

        let registry = GameRegistry::new();
        let (server_side, mut peer) = loopback_pair();
        // Un SNDBUF mínimo hace que una línea grande bloquee de forma
        // determinista sin depender del buffer default del kernel.
        socket2::SockRef::from(&server_side)
            .set_send_buffer_size(4096)
            .unwrap();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();

        let writer = registry.game_writer(Some("cemu")).unwrap();
        let payload = "x".repeat(8 * 1024 * 1024);
        let write_done = Arc::new(AtomicBool::new(false));
        let done_for_thread = Arc::clone(&write_done);
        let payload_len = payload.len();
        let write_thread = std::thread::spawn(move || {
            let sent = GameRegistry::write_line_to(Some(writer), &payload);
            done_for_thread.store(true, std::sync::atomic::Ordering::Release);
            sent
        });

        std::thread::sleep(Duration::from_millis(100));
        // Mientras el escritor está bloqueado (SNDBUF lleno, el par no lee),
        // el registro sigue atendiendo operaciones sin el mapa retenido.
        for _ in 0..25 {
            assert!(registry.has_live_game("cemu"));
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!write_done.load(std::sync::atomic::Ordering::Acquire));

        peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut total = 0_usize;
        let mut buffer = [0_u8; 16 * 1024];
        while total <= payload_len {
            match peer.read(&mut buffer) {
                Ok(n) if n > 0 => total += n,
                Ok(_) => break,
                Err(_) => break,
            }
        }
        assert!(total > payload_len);
        assert!(write_thread.join().unwrap());
        assert!(write_done.load(std::sync::atomic::Ordering::Acquire));
    }

    // TEST-0107 — verifies SPEC-006 (CR-044): `keyboard_input` reaches only the live Cemu
    #[test]
    fn keyboard_input_routes_only_to_selected_cemu() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        let line = r#"{"type":"keyboard_input","action":"update","text":"aG9sYQ=="}"#;
        assert!(!registry.send_cemu_keyboard_input(line));

        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.send_cemu_keyboard_input(line));
        let mut received = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut received)
            .unwrap();
        assert_eq!(received, format!("{line}\n"));
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_keyboard_input(line));
    }

    // TEST-0108 — verifies SPEC-006 (CR-044): `keyboard_request` queue keeps the last
    // demand (with text/max_length) and requeues it for a newly selected session.
    #[test]
    fn keyboard_request_queue_requeues_last_demand_for_new_selection() {
        let registry = GameRegistry::new();
        // Sin juego vivo: push rechazado.
        assert!(!registry.push_keyboard_request(
            "cemu",
            KeyboardDemand {
                on: true,
                text: "aG9sYQ==".into(),
                max_length: 24,
            },
        ));

        let (server_side, _client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();

        // Transiciones encoladas en orden (misma semántica FIFO que cámara/micrófono).
        assert!(registry.push_keyboard_request(
            "cemu",
            KeyboardDemand {
                on: true,
                text: "aG9sYQ==".into(),
                max_length: 24,
            },
        ));
        assert!(registry.push_keyboard_request("cemu", KeyboardDemand::off(),));
        assert_eq!(
            registry.pop_keyboard_request("cemu"),
            Some(KeyboardDemand {
                on: true,
                text: "aG9sYQ==".into(),
                max_length: 24,
            })
        );
        assert_eq!(
            registry.pop_keyboard_request("cemu"),
            Some(KeyboardDemand::off())
        );
        assert_eq!(registry.pop_keyboard_request("cemu"), None);

        // Requeue entrega el último estado vigente (off) a la nueva sesión.
        assert!(registry.requeue_keyboard_request("cemu"));
        assert_eq!(
            registry.pop_keyboard_request("cemu"),
            Some(KeyboardDemand::off())
        );
        assert_eq!(registry.pop_keyboard_request("cemu"), None);

        // Un push único acarrea texto y techo completos.
        assert!(registry.push_keyboard_request(
            "cemu",
            KeyboardDemand {
                on: true,
                text: "aG9sYQ==".into(),
                max_length: 24,
            },
        ));
        assert!(registry.requeue_keyboard_request("cemu"));
        assert_eq!(
            registry.pop_keyboard_request("cemu"),
            Some(KeyboardDemand {
                on: true,
                text: "aG9sYQ==".into(),
                max_length: 24,
            })
        );

        // Techo 0 con on=true es inválido en la entrada.
        assert!(registry.unregister("cemu"));
    }
    // carries the configured resolution and bitrate (resolution applies to the GamePad
    // screen only); values outside SPEC-003 ranges are clamped before forwarding.
    #[test]
    fn cemu_video_config_forwarding_includes_resolution_and_bitrate() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into(), "audio".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.send_cemu_video_config(1280, 720, 8_000));
        let mut line = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(
            line,
            "{\"type\":\"video_config\",\"w\":1280,\"h\":720,\"bitrate_kbps\":8000}\n"
        );
        assert!(registry.send_cemu_video_config(5000, 4000, 500));
        let mut line = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(
            line,
            "{\"type\":\"video_config\",\"w\":3840,\"h\":2160,\"bitrate_kbps\":1000}\n"
        );
        assert!(registry.unregister("cemu"));
        assert!(!registry.send_cemu_video_config(1280, 720, 8_000));
    }

    // TEST-098 — verifies SPEC-006 (CR-038): camera_request transitions are
    // queued in order, the last state survives for a re-selection, and an
    // unknown game has nothing to deliver.
    #[test]
    fn camera_request_queues_transitions_and_keeps_last_state() {
        let registry = GameRegistry::new();
        let (server_side, _client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(!registry.push_camera_request("otro-juego", true));

        registry.push_camera_request("cemu", true); // 0 → 1 instancias HLE
        registry.push_camera_request("cemu", false); // de vuelta a 0
        registry.push_camera_request("cemu", true);
        assert_eq!(registry.pop_camera_request("cemu"), Some(true));
        assert_eq!(registry.pop_camera_request("cemu"), Some(false));
        assert_eq!(registry.pop_camera_request("cemu"), Some(true));
        assert_eq!(registry.pop_camera_request("cemu"), None);

        // El último estado vigente se reencola para una nueva sesión.
        assert!(registry.requeue_camera_request("cemu"));
        assert_eq!(registry.pop_camera_request("cemu"), Some(true));
        assert!(registry.unregister("cemu"));
        assert_eq!(registry.pop_camera_request("cemu"), None);
    }

    // TEST-0102 — verifies SPEC-006 (CR-035): mic_request transitions are
    // queued in order with the same last-state requeue, and a live plugin
    // receives mic_chunk lines only while it stays selected.
    #[test]
    fn mic_request_queues_and_mic_chunk_reaches_selected_cemu() {
        let registry = GameRegistry::new();
        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(!registry.push_mic_request("otro-juego", true));

        registry.push_mic_request("cemu", true);
        registry.push_mic_request("cemu", false);
        assert_eq!(registry.pop_mic_request("cemu"), Some(true));
        assert_eq!(registry.pop_mic_request("cemu"), Some(false));
        assert_eq!(registry.pop_mic_request("cemu"), None);
        assert!(registry.requeue_mic_request("cemu"));
        assert_eq!(registry.pop_mic_request("cemu"), Some(false));

        // El chunk vivo llega al plugin seleccionado por la conexión real.
        assert!(
            registry.send_cemu_mic_chunk(r#"{"type":"mic_chunk","samples":32,"data":"AAECAwQ"}"#)
        );
        let mut line = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(&client), &mut line).unwrap();
        assert_eq!(
            line.trim(),
            r#"{"type":"mic_chunk","samples":32,"data":"AAECAwQ"}"#
        );

        // Sin plugin vivo se descarta sin persistencia.
        assert!(registry.unregister("cemu"));
        assert!(
            !registry.send_cemu_mic_chunk(r#"{"type":"mic_chunk","samples":32,"data":"AAECAwQ"}"#)
        );
        assert_eq!(registry.pop_mic_request("cemu"), None);
    }

    // TEST-049 — verifies SPEC-006/CR-008: a live Cemu adapter is discoverable before its first DRC frame.
    #[test]
    fn live_cemu_is_detected_before_first_frame() {
        let registry = GameRegistry::new();
        let (server_side, _client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into(), "audio".into()],
                },
                server_side,
            )
            .unwrap();
        assert!(registry.has_live_game("cemu"));
        assert!(registry.preferred_source().is_none());
        assert!(registry.latest_frame("cemu").is_none());
        assert!(registry.unregister("cemu"));
        assert!(!registry.has_live_game("cemu"));
    }

    #[test]
    fn duplicate_game_id_is_rejected() {
        let registry = GameRegistry::new();
        let (s1, _c1) = loopback_pair();
        let (s2, _c2) = loopback_pair();
        registry.register(info("pacdemo"), s1).unwrap();
        assert!(matches!(
            registry.register(info("pacdemo"), s2),
            Err(RegisterError::Duplicate)
        ));
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn unregister_removes_and_reports() {
        let registry = GameRegistry::new();
        let (s, _c) = loopback_pair();
        registry.register(info("pacdemo"), s).unwrap();
        assert!(registry.unregister("pacdemo"));
        assert!(!registry.unregister("pacdemo"));
        assert!(registry.is_empty());
    }

    // TEST-0281 — verifies SPEC-006: the integration manifest gates routes by
    // `game_id`; Dusklight accepts video_config but not audio, camera or reset.
    #[test]
    fn manifest_gates_routes_per_integration() {
        use std::io::{BufRead, BufReader};

        let registry = GameRegistry::new();
        let (server_side, client) = loopback_pair();
        registry
            .register(
                GameInfo {
                    game_id: "dusklight".into(),
                    game_name: "Dusklight".into(),
                    // El anuncio declara audio, pero el manifiesto lo bloquea.
                    capabilities: vec![
                        "second_screen".into(),
                        "input_consumption".into(),
                        "audio".into(),
                    ],
                },
                server_side,
            )
            .unwrap();

        assert!(!registry.start_audio("dusklight", 48_000, 2));
        assert!(registry.send_video_config("dusklight", 1280, 720, 8_000));
        let mut line = String::new();
        BufReader::new(client.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(
            line,
            "{\"type\":\"video_config\",\"w\":1280,\"h\":720,\"bitrate_kbps\":8000}\n"
        );
        assert!(!registry.send_camera_frame(
            "dusklight",
            r#"{"type":"camera_frame","w":320,"h":240,"ts_capture_us":0,"idr":true,"data":"AAEC"}"#
        ));
        assert!(!registry.send_input_reset("dusklight"));
        assert!(registry.unregister("dusklight"));
    }

    // TEST-0283 — verifies SPEC-006/CR-174: two sessions of the same game
    // share media and demand state instead of consuming one another's queue.
    #[test]
    fn two_sessions_share_audio_rumble_demands_and_stats() {
        let registry = GameRegistry::new();
        let (stream, _peer) = loopback_pair();
        let mut game = info("cemu");
        game.capabilities = vec!["second_screen".into(), "audio".into()];
        registry.register(game, stream).unwrap();
        assert!(registry.start_audio("cemu", 48_000, 2));

        // Cada sesión tiene su cursor; ninguna agota la cola de la otra.
        let mut first = registry.audio_cursor("cemu");
        let mut second = registry.audio_cursor("cemu");
        assert!(registry.push_audio("cemu", vec![1, 2]));
        assert!(registry.push_audio("cemu", vec![3, 4]));
        assert_eq!(
            registry.pop_audio_after("cemu", &mut first).unwrap().1,
            vec![1, 2]
        );
        assert_eq!(
            registry.pop_audio_after("cemu", &mut second).unwrap().1,
            vec![1, 2]
        );
        assert_eq!(
            registry.pop_audio_after("cemu", &mut first).unwrap().1,
            vec![3, 4]
        );
        assert_eq!(
            registry.pop_audio_after("cemu", &mut second).unwrap().1,
            vec![3, 4]
        );

        let mut first_rumble = registry.rumble_cursor("cemu");
        let mut second_rumble = registry.rumble_cursor("cemu");
        assert!(registry.push_rumble("cemu", vec![7, 8]));
        assert_eq!(
            registry.pop_rumble_after("cemu", &mut first_rumble),
            Some(vec![7, 8])
        );
        assert_eq!(
            registry.pop_rumble_after("cemu", &mut second_rumble),
            Some(vec![7, 8])
        );

        assert!(registry.push_camera_request("cemu", true));
        assert!(registry.push_mic_request("cemu", false));
        assert!(registry.push_keyboard_request(
            "cemu",
            KeyboardDemand {
                on: true,
                text: "hola".into(),
                max_length: 8,
            }
        ));
        assert!(registry.push_video_stage_stats("cemu", "stats-a".into()));
        assert_eq!(registry.camera_request("cemu"), Some(true));
        assert_eq!(registry.mic_request("cemu"), Some(false));
        assert_eq!(registry.keyboard_request("cemu").unwrap().text, "hola");
        assert_eq!(
            registry.latest_video_stage_stats("cemu").unwrap().1,
            "stats-a"
        );
    }
}
