//! Mando virtual DualSense — stub para plataformas sin `/dev/uhid` (CR-113).
//!
//! `virtual_pad.rs` (solo Linux) publica el HID virtual por `/dev/uhid`;
//! fuera de Linux ese dispositivo no existe, así que este archivo replica el
//! comportamiento no-Linux: el Servidor arranca igual, el mando queda apagado,
//! encenderlo devuelve error y `update`/`release_all` no hacen nada (las
//! sesiones siguen su curso). La preferencia guardada y `ENV_VAR` se mantienen
//! igual para que la página y el tray conserven su contrato (SPEC-010 W10,
//! CR-114/CR-146). Mantener sincronizado con la rama no-Linux histórica de
//! `virtual_pad.rs`.

use std::sync::{Arc, Mutex};
use twinpad_core::input::InputMsg;

/// Variable de entorno del backend: `0|off|none` lo desactiva en el arranque
/// sin preferencia guardada (CR-146).
pub const ENV_VAR: &str = "TWINPAD_VIRTUAL_PAD";

/// `strong` = motor izquierdo (`motor_left`), `weak` = derecho (`motor_right`).
pub type RumbleListener = Arc<dyn Fn(u8, u8) + Send + Sync>;

/// Sin `/dev/uhid` no hay dispositivo: nunca se crea.
pub struct VirtualPad {
    _private: (),
}

impl VirtualPad {
    /// Mismo error que la rama no-Linux de `virtual_pad.rs`.
    pub fn start() -> std::io::Result<Self> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "el mando virtual DualSense solo está disponible en Linux (/dev/uhid)",
        ))
    }

    /// No-op: el mando nunca existe en esta plataforma.
    pub fn update(&self, _msg: &InputMsg) {}

    /// No-op: sin mando virtual en esta plataforma no hay táctil que omitir.
    pub fn update_without_touch(&self, _msg: &InputMsg) {}

    /// No-op: el mando nunca existe en esta plataforma.
    pub fn release_all(&self) {}

    /// No-op: el mando nunca existe en esta plataforma.
    pub fn set_rumble_listener(&self, _listener: RumbleListener) {}
}

/// Fichero de preferencia del mando virtual en la carpeta de datos (SPEC-010
/// W10, CR-114): `on`/`off`, elegido desde la página local.
const PREFERENCE_FILE: &str = "virtual-pad";

/// Mando virtual gobernable en caliente (SPEC-010 W10, CR-114); aquí solo se
/// conserva la preferencia, porque el HID no existe fuera de Linux.
pub struct VirtualPadManager {
    preference: Option<std::path::PathBuf>,
    pad: Mutex<Option<Arc<VirtualPad>>>,
    rumble_listener: Mutex<Option<RumbleListener>>,
}

impl VirtualPadManager {
    /// Igual que la rama no-Linux de `virtual_pad.rs`: si la preferencia
    /// quiere el mando, el intento de crear el HID falla y el server sigue.
    pub fn from_environment() -> Arc<Self> {
        let preference = crate::data_dir::current_dir()
            .ok()
            .map(|dir| dir.join(PREFERENCE_FILE));
        let wanted = read_preference(preference.as_deref())
            .or_else(env_requested)
            .unwrap_or(true);
        let manager = Self {
            preference,
            pad: Mutex::new(None),
            rumble_listener: Mutex::new(None),
        };
        if wanted {
            match VirtualPad::start() {
                Ok(pad) => {
                    println!(
                        "Mando virtual DualSense activo (/dev/uhid, VID 054C:0CE6); recibe los \
                         input_report de la LAN (SPEC-004 §8.4)."
                    );
                    if let Ok(mut slot) = manager.pad.lock() {
                        *slot = Some(Arc::new(pad));
                    }
                }
                Err(error) => {
                    eprintln!("Twinpad: mando virtual no disponible ({error}); sigo sin él.")
                }
            }
        }
        Arc::new(manager)
    }

    pub fn enabled(&self) -> bool {
        self.pad.lock().map(|slot| slot.is_some()).unwrap_or(false)
    }

    /// Enciende o apaga el HID virtual y recuerda la elección; encender
    /// siempre falla aquí porque `/dev/uhid` no existe, y entonces el estado
    /// no cambia.
    pub fn set_enabled(&self, enabled: bool) -> Result<(), String> {
        {
            let mut slot = self
                .pad
                .lock()
                .map_err(|_| "estado del mando virtual no disponible".to_string())?;
            if enabled {
                if slot.is_none() {
                    let pad = VirtualPad::start().map_err(|error| error.to_string())?;
                    let listener = self
                        .rumble_listener
                        .lock()
                        .ok()
                        .and_then(|listener| listener.clone());
                    if let Some(listener) = listener {
                        pad.set_rumble_listener(listener);
                    }
                    *slot = Some(Arc::new(pad));
                }
            } else {
                *slot = None;
            }
        }
        // La elección ya se aplicó; si el fichero no se puede escribir, el
        // mando funciona igual hasta el próximo arranque.
        if let Err(error) = write_preference(self.preference.as_deref(), enabled) {
            eprintln!("Twinpad: no se pudo guardar la preferencia del mando virtual: {error}");
        }
        Ok(())
    }

    pub fn update(&self, msg: &InputMsg) {
        if let Ok(slot) = self.pad.lock() {
            if let Some(pad) = slot.as_ref() {
                pad.update(msg);
            }
        }
    }

    /// Misma ruta que [`Self::update`] con el reporte sin táctil (CR-218).
    pub fn update_without_touch(&self, msg: &InputMsg) {
        if let Ok(slot) = self.pad.lock() {
            if let Some(pad) = slot.as_ref() {
                pad.update_without_touch(msg);
            }
        }
    }

    /// CR-131: el listener recibe el rumble del DualSense virtual; se aplica
    /// también al HID que se encienda más adelante desde la página o el tray.
    pub fn set_rumble_listener(&self, listener: RumbleListener) {
        if let Ok(mut slot) = self.rumble_listener.lock() {
            *slot = Some(Arc::clone(&listener));
        }
        if let Ok(slot) = self.pad.lock() {
            if let Some(pad) = slot.as_ref() {
                pad.set_rumble_listener(listener);
            }
        }
    }

    pub fn release_all(&self) {
        if let Ok(slot) = self.pad.lock() {
            if let Some(pad) = slot.as_ref() {
                pad.release_all();
            }
        }
    }
}

/// ¿El entorno fija el mando virtual? `Some(false)` con `0|off|none`
/// (CR-146); `None` si la variable no está o no se reconoce.
fn env_requested() -> Option<bool> {
    env_requested_value(std::env::var(ENV_VAR).ok().as_deref())
}

/// Interpretación del valor de [`ENV_VAR`], separada para poder testarla.
fn env_requested_value(raw: Option<&str>) -> Option<bool> {
    match raw?.trim().to_ascii_lowercase().as_str() {
        "dualsense" | "ds5" | "1" | "true" | "on" => Some(true),
        "0" | "off" | "none" | "false" => Some(false),
        _ => None,
    }
}

/// Preferencia guardada; `None` si no hay fichero o no se reconoce.
fn read_preference(path: Option<&std::path::Path>) -> Option<bool> {
    let text = std::fs::read_to_string(path?).ok()?;
    match text.trim().to_ascii_lowercase().as_str() {
        "on" | "1" | "true" => Some(true),
        "off" | "0" | "false" => Some(false),
        _ => None,
    }
}

fn write_preference(path: Option<&std::path::Path>, enabled: bool) -> std::io::Result<()> {
    let Some(path) = path else {
        return Ok(());
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, if enabled { "on\n" } else { "off\n" })
}
