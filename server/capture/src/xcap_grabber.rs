//! Captura por `xcap` fuera de Windows (CR-171): portal PipeWire en Linux
//! (Wayland) y screenshot puntual en Linux/X11 y macOS.
//!
//! Windows no usa este módulo: su grabber continuo vive en
//! `crate::windows_dxgi` y captura por DXGI Desktop Duplication.

use crate::{ChannelLayout, GrabError, GrabMode};

#[cfg(target_os = "linux")]
use crate::wayland_pipewire::PortalCapture;

/// Captura de escritorio del PC host. Implementación única y reutilizable
/// por sesión; `frame` entrega el buffer 4 B/px fila-mayor del monitor y el
/// layout de canal con el que leerlo.
pub struct DesktopGrabber {
    /// Captura continua por portal fd (Wayland; `None` en X11 o sin portal).
    #[cfg(target_os = "linux")]
    continuous: Option<PortalCapture>,
    monitor: xcap::Monitor,
    mode: GrabMode,
}

impl DesktopGrabber {
    /// Abre el primer monitor disponible (v1: un solo escritorio). En
    /// Wayland abre el stream continuo del portal; si el portal rechaza o
    /// no está, cae al modo screenshot (`GrabMode::PortalScreenshot`).
    ///
    /// # Errors
    /// [`GrabError::NoMonitor`] si el SO no expone monitores (o la
    /// plataforma de captura no está disponible).
    #[cfg(target_os = "linux")]
    pub fn new() -> Result<Self, GrabError> {
        let monitor = first_monitor()?;
        let continuous = PortalCapture::start().ok();
        let mode = if continuous.is_some() {
            GrabMode::PipeWire
        } else {
            GrabMode::PortalScreenshot
        };
        Ok(Self {
            continuous,
            monitor,
            mode,
        })
    }

    /// Abre el primer monitor disponible en macOS; la captura es el
    /// screenshot puntual de `xcap` (no hay portal ScreenCast).
    ///
    /// # Errors
    /// [`GrabError::NoMonitor`] si el SO no expone monitores.
    #[cfg(not(target_os = "linux"))]
    pub fn new() -> Result<Self, GrabError> {
        Ok(Self {
            monitor: first_monitor()?,
            mode: GrabMode::PortalScreenshot,
        })
    }

    /// Backend activo (log de arranque del server).
    #[must_use]
    pub fn mode(&self) -> GrabMode {
        self.mode
    }

    /// Un frame del escritorio: `(width, height, layout, buffer)` fila-mayor,
    /// 4 B/px con el orden de canal declarado en `layout`.
    ///
    /// En modo continuo espera (con timeouts) el siguiente frame del
    /// compositor y entrega el más reciente. En modo screenshot hace la
    /// captura puntual (siempre RGBA).
    ///
    /// # Errors
    /// [`GrabError::Backend`] si la captura del SO falla en este frame.
    pub fn frame(&mut self) -> Result<(u32, u32, ChannelLayout, Vec<u8>), GrabError> {
        #[cfg(target_os = "linux")]
        if let Some(capture) = &mut self.continuous {
            return capture.next_frame().ok_or(GrabError::Backend);
        }
        let image = self
            .monitor
            .capture_image()
            .map_err(|_| GrabError::Backend)?;
        let (width, height) = (image.width(), image.height());
        Ok((width, height, ChannelLayout::Rgba, image.into_raw()))
    }
}

/// Primer monitor de `xcap` (v1: un solo escritorio).
fn first_monitor() -> Result<xcap::Monitor, GrabError> {
    xcap::Monitor::all()
        .map_err(|_| GrabError::Backend)?
        .into_iter()
        .next()
        .ok_or(GrabError::NoMonitor)
}
