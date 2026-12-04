//! Captura continua de escritorio en Windows por DXGI Desktop Duplication
//! (CR-171).
//!
//! `xcap::VideoRecorder` usa `IDXGIOutput1::DuplicateOutput` en Windows y
//! entrega frames RGBA del monitor. DXGI solo publica un frame cuando la
//! imagen cambia: si no llega ninguno en [`FRAME_TIMEOUT`], se devuelve el
//! último frame cacheado para que un escritorio estático no corte el stream.
//! Sin frame previo no hay imagen que entregar (`GrabError::Backend`).

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use xcap::{Frame, VideoRecorder};

use crate::{ChannelLayout, GrabError, GrabMode};

/// Espera máxima por un frame nuevo de DXGI antes de repetir el último.
const FRAME_TIMEOUT: Duration = Duration::from_millis(500);

/// Captura de escritorio del PC host por DXGI (v1: un solo monitor).
pub struct DesktopGrabber {
    recorder: VideoRecorder,
    frames: Receiver<Frame>,
    last_frame: Option<(u32, u32, Vec<u8>)>,
}

impl DesktopGrabber {
    /// Abre el primer monitor y arranca su grabber DXGI.
    ///
    /// # Errors
    /// [`GrabError::NoMonitor`] si Windows no expone monitores;
    /// [`GrabError::Backend`] si DXGI no puede crear el grabber o arrancarlo.
    pub fn new() -> Result<Self, GrabError> {
        let monitors = xcap::Monitor::all().map_err(|_| GrabError::Backend)?;
        let monitor = monitors.into_iter().next().ok_or(GrabError::NoMonitor)?;
        let (recorder, frames) = monitor.video_recorder().map_err(|_| GrabError::Backend)?;
        recorder.start().map_err(|_| GrabError::Backend)?;
        Ok(Self {
            recorder,
            frames,
            last_frame: None,
        })
    }

    /// Backend activo (log de arranque del server).
    #[must_use]
    pub fn mode(&self) -> GrabMode {
        GrabMode::Dxgi
    }

    /// Un frame del escritorio: `(width, height, layout, buffer)` fila-mayor,
    /// 4 B/px. `xcap` entrega el frame de DXGI ya convertido a RGBA.
    ///
    /// # Errors
    /// [`GrabError::Backend`] si el grabber se desconecta antes del primer
    /// frame o si no hay frame cacheado en un timeout.
    pub fn frame(&mut self) -> Result<(u32, u32, ChannelLayout, Vec<u8>), GrabError> {
        match self.frames.recv_timeout(FRAME_TIMEOUT) {
            Ok(frame) => {
                let Frame { width, height, raw } = frame;
                self.last_frame = Some((width, height, raw.clone()));
                Ok((width, height, ChannelLayout::Rgba, raw))
            }
            Err(RecvTimeoutError::Timeout) => {
                let (width, height, raw) = self.last_frame.clone().ok_or(GrabError::Backend)?;
                Ok((width, height, ChannelLayout::Rgba, raw))
            }
            Err(RecvTimeoutError::Disconnected) => Err(GrabError::Backend),
        }
    }
}

impl Drop for DesktopGrabber {
    fn drop(&mut self) {
        // `stop` aparca el hilo del recorder; el proceso de demo termina
        // después, así que no hay un `join` que esperar aquí.
        let _ = self.recorder.stop();
    }
}
