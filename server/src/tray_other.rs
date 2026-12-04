//! Bandeja del sistema — stub para plataformas sin bandeja nativa
//! (SPEC-010 W1/W3/W4/W7/W10, CR-061/CR-063/CR-170).
//!
//! Linux usa `ksni` (StatusNotifierItem) y Windows la bandeja nativa del
//! sistema (`tray_windows.rs`, CR-170); macOS no tiene esa superficie, así
//! que el Servidor sigue sin icono (fail-soft W7/E4: el fallo se reporta y
//! el server sigue vivo con stdout + página HTTP). «Abrir interfaz» (W3)
//! abre la página en el navegador del sistema, el último escalón de la
//! cascada de CR-063.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Acciones compartidas del tray con `webui` y `autostart` (DES-005 §4).
#[derive(Clone)]
pub struct TrayActions {
    /// Puerto HTTP local de la página (W3: abrir interfaz).
    pub webui_port: u16,
    /// Flag compartido de parada (W4).
    pub shutdown: Arc<AtomicBool>,
    /// Mando virtual del servidor (W10, CR-114).
    pub virtual_pad: Arc<crate::virtual_pad::VirtualPadManager>,
    /// CR-130: avisa a las sesiones Android tras una transición efectiva.
    pub on_virtual_pad_changed: Arc<dyn Fn(bool) + Send + Sync>,
}

/// W3: abre la página local en el navegador del sistema.
pub fn open_app_window(port: u16) {
    let url = format!("http://127.0.0.1:{port}/");
    // El lanzador puede tardar en volver (navegador ya abierto): hilo propio.
    std::thread::spawn(move || {
        #[cfg(windows)]
        let status = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .status();
        #[cfg(target_os = "macos")]
        let status = std::process::Command::new("open").arg(&url).status();
        #[cfg(not(any(windows, target_os = "macos")))]
        let status: Result<std::process::ExitStatus, std::io::Error> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "sin opener de sistema",
        ));
        match status {
            Ok(_) => println!("Twinpad: interfaz local abierta en {url} (W3)."),
            Err(error) => {
                eprintln!("Twinpad: sin navegador para {url} ({error}); ábrela a mano (E4).");
            }
        }
    });
}

/// W7/E4: sin bandeja nativa en macOS no hay icono; el server sigue vivo.
pub fn spawn_tray(_actions: TrayActions) -> Result<(), String> {
    Err("sin StatusNotifierItem fuera de Linux (SPEC-010 W1)".to_string())
}
