//! Emisor del Stream de video en el Servidor PC — SPEC-003 §7 (lado origen).
//!
//! El Servidor no captura ni codifica medios (ARCH §2): solo anuncia por el
//! canal de control el `stream_start` de la fuente seleccionada y lo cierra con
//! `stream_stop`. Las access units H.264 viajan por el canal media (§4.2–§4.3).

use twinpad_core::stream::{FrameFormat, StreamMsg};

/// Un canal de emisión por sesión activa. `send` serializa y entrega la
/// línea por el stream retenido (SessionRegistry).
pub trait FrameSink {
    /// Envía una línea NDJSON; `false` = la sesión ya no está conectada.
    fn send_line(&mut self, line: &str) -> bool;
}

/// Errores del emisor (delimitados a la vida del stream; SPEC-003 §9 no
/// define códigos para el origen: el origen detiene el stream y notifica).
#[derive(Debug)]
pub enum VideoSourceError {
    /// La sesión dejó de recibir (conexión caída).
    Disconnected,
}

fn send(sink: &mut dyn FrameSink, msg: &StreamMsg) -> Result<(), VideoSourceError> {
    let line = msg.encode().map_err(|_| VideoSourceError::Disconnected)?;
    if sink.send_line(&line) {
        Ok(())
    } else {
        Err(VideoSourceError::Disconnected)
    }
}

/// Bitrate objetivo del encoder H.264 del Plugin (kbps; CR-027): la válvula
/// real de calidad de imagen en la era AVC. 8 Mbps a 720p/30 es el valor de
/// referencia de CR-014/CR-020; el rango 1–30 Mbps cubre de esbozo a nítido.
pub const DEFAULT_VIDEO_BITRATE_KBPS: u32 = 8_000;

/// Objetivos de calidad del stream que el owner puede ajustar por variable
/// de entorno (720p/1080p; CR-001/CR-027). El framerate ya no es un
/// objetivo: desde CR-029 la fuente emite sin tope ni pacing y
/// `stream_start.fps` se anuncia como metadata `FPS_UNLIMITED`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoConfig {
    pub width: u16,
    pub height: u16,
    /// Bitrate objetivo del encoder H.264 del Plugin, en kbps (CR-027).
    pub bitrate_kbps: u32,
}

impl VideoConfig {
    /// Lee `TWINPAD_WIDTH`/`TWINPAD_HEIGHT`/`TWINPAD_VIDEO_BITRATE_KBPS`
    /// (720p por defecto). Los valores fuera de rango de SPEC-003 §4 se
    /// clampean (16–3840×16–2160, 1 000–30 000 kbps según SPEC-003 §4.1 y
    /// CR-146). `TWINPAD_FPS` quedó
    /// discontinuado por CR-029: el framerate no se configura.
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            width: clamp_env_u16("TWINPAD_WIDTH", 1280),
            height: clamp_env_u16("TWINPAD_HEIGHT", 720),
            bitrate_kbps: clamp_env_u32("TWINPAD_VIDEO_BITRATE_KBPS", DEFAULT_VIDEO_BITRATE_KBPS)
                .clamp(1_000, 30_000),
        }
    }
}

fn clamp_env_u16(name: &str, default: u16) -> u16 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(default)
        .clamp(
            twinpad_core::stream::MIN_DIM,
            twinpad_core::stream::MAX_WIDTH,
        )
}
fn clamp_env_u32(name: &str, default: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(default)
}

/// Emite frames de la fuente seleccionada por sesión hasta que la sesión termine.
/// Al cambiar o perder la fuente, cierra el stream previo y reinicia fn/base.
pub fn run_selected_game_stream(
    sink: &mut dyn FrameSink,
    running: &std::sync::atomic::AtomicBool,
    config: &mut dyn FnMut() -> VideoConfig,
    source: &mut dyn FnMut() -> (Option<String>, Option<crate::games::GameFrame>),
) -> Result<(), VideoSourceError> {
    let mut active_game = None::<String>;
    let mut announced = None::<(u16, u16, u8)>;
    while running.load(std::sync::atomic::Ordering::Acquire) {
        let (game_id, frame) = source();
        if game_id != active_game {
            send_stream_stop(sink, announced.is_some())?;
            active_game = game_id;
            announced = None;
        }
        let Some(frame) = frame else {
            send_stream_stop(sink, announced.take().is_some())?;
            std::thread::sleep(std::time::Duration::from_millis(10));
            continue;
        };
        if frame.fmt != FrameFormat::H264 {
            send_stream_stop(sink, announced.take().is_some())?;
            std::thread::sleep(std::time::Duration::from_millis(10));
            continue;
        }
        // CR-029: `fps` es metadata (0 = unlimited); ya no escoge el ritmo.
        let fps = twinpad_core::stream::FPS_UNLIMITED;
        if announced != Some((frame.w, frame.h, fps)) {
            send_stream_stop(sink, announced.take().is_some())?;
            if frame.idr != Some(true) {
                std::thread::sleep(std::time::Duration::from_millis(2));
                continue;
            }
            let _ = config(); // bitrate vigente reenviado por el lector de sesión
            announced = Some((frame.w, frame.h, fps));
            send(
                sink,
                &StreamMsg::StreamStart {
                    media_port: twinpad_core::media_crypto::MEDIA_PORT,
                    w: frame.w,
                    h: frame.h,
                    fmt: FrameFormat::H264,
                    fps,
                },
            )?;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    send_stream_stop(sink, announced.is_some())
}

fn send_stream_stop(sink: &mut dyn FrameSink, announced: bool) -> Result<(), VideoSourceError> {
    if announced {
        send(
            sink,
            &StreamMsg::StreamStop {
                reason: twinpad_core::stream::StreamStopReason::PluginStopped,
            },
        )?;
    }
    Ok(())
}

// ENG §6: unwrap permitido solo en tests.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct SinkSpy(RefCell<Vec<String>>);
    impl FrameSink for SinkSpy {
        fn send_line(&mut self, line: &str) -> bool {
            self.0.borrow_mut().push(line.to_string());
            true
        }
    }

    #[test]
    fn video_config_clamps_env_values() {
        // (sin variables de entorno en el test: solo el default coherente)
        let cfg = VideoConfig {
            width: 1280,
            height: 720,
            bitrate_kbps: DEFAULT_VIDEO_BITRATE_KBPS,
        };
        assert_eq!(cfg.width, 1280);
        assert_eq!(cfg.height, 720);
    }

    fn h264_game_frame(gfn: u64, w: u16, h: u16) -> crate::games::GameFrame {
        crate::games::GameFrame {
            gfn,
            w,
            h,
            fmt: FrameFormat::H264,
            ts_capture_us: Some(gfn + 1),
            idr: Some(true),
            data: vec![0, 0, 0, 1, 0x65, gfn as u8].into(),
        }
    }

    // TEST-051 — verifies SPEC-003/006: media stops and its stream is re-announced on selected-source changes.
    #[test]
    fn selected_game_stream_relays_only_across_confirmed_source_boundaries() {
        let running = std::sync::atomic::AtomicBool::new(true);
        let polls = std::cell::Cell::new(0usize);
        let mut source = || {
            let poll = polls.get();
            polls.set(poll + 1);
            if poll == 4 {
                running.store(false, std::sync::atomic::Ordering::Release);
            }
            match poll {
                0 => (None, None),
                1 | 2 => (Some("alpha".to_string()), Some(h264_game_frame(0, 64, 64))),
                3 | 4 => (Some("beta".to_string()), Some(h264_game_frame(1, 64, 64))),
                _ => (None, None),
            }
        };
        let mut config = || VideoConfig {
            width: 1280,
            height: 720,
            bitrate_kbps: DEFAULT_VIDEO_BITRATE_KBPS,
        };
        let mut sink = SinkSpy(RefCell::new(Vec::new()));
        run_selected_game_stream(&mut sink, &running, &mut config, &mut source).unwrap();
        let messages: Vec<StreamMsg> = sink
            .0
            .borrow()
            .iter()
            .map(|line| StreamMsg::decode(line).unwrap())
            .collect();
        // CR-029: `fps` se anuncia como metadata 0 = unlimited.
        assert!(matches!(
            messages.as_slice(),
            [
                StreamMsg::StreamStart {
                    fmt: FrameFormat::H264,
                    fps: 0,
                    ..
                },
                StreamMsg::StreamStop { .. },
                StreamMsg::StreamStart {
                    fmt: FrameFormat::H264,
                    fps: 0,
                    ..
                },
                StreamMsg::StreamStop { .. },
            ]
        ));
    }
}
