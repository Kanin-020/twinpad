//! Entrada de autoarranque del Servidor PC en Windows (SPEC-010 W5/W11,
//! CR-224). El toggle «Iniciar al arrancar el equipo» escribe/elimina el
//! valor `TwinpadServer` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! (por usuario, sin privilegios de administrador), de forma idempotente y
//! con error explícito (E5: se devuelve a quien llama; el estado del server no
//! cambia).

// Excepción declarada de ENG §4/§13: este módulo es la frontera FFI del
// Registro de Windows (`windows-sys`), aprobada por CR-224.
#![allow(unsafe_code)]

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_READ, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE,
    REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW,
};

/// Clave `Run` del usuario actual (arranque al iniciar sesión).
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Nombre del valor: una sola entrada por usuario, repetir es idempotente.
const VALUE_NAME: &str = "TwinpadServer";
/// Identificador del archivo/valor de entrada (W5).
const APP_ID: &str = "twinpad-server";

/// Error al operar la entrada de autoarranque (E5).
#[derive(Debug)]
pub enum AutostartError {
    /// Código de error devuelto por el Registro de Windows.
    Registry(u32),
    /// Fallo al resolver la ruta del ejecutable.
    Io(std::io::Error),
}

impl std::fmt::Display for AutostartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AutostartError::Registry(code) => {
                write!(
                    f,
                    "error del Registro de Windows en el autoarranque (código {code})"
                )
            }
            AutostartError::Io(error) => write!(f, "E/S de autoarranque: {error}"),
        }
    }
}

/// Cadena UTF-16 terminada en NUL para las APIs `*W`.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Línea de comando del valor `Run`: la ruta real del ejecutable, entre
/// comillas para admitir espacios (p. ej. `C:\Program Files\...`).
fn command_for(exe: &str) -> String {
    format!("\"{exe}\"")
}

/// Ruta ejecutable del servidor en ejecución.
fn server_exec_path() -> Result<String, AutostartError> {
    std::env::current_exe()
        .map(|path| path.display().to_string())
        .map_err(AutostartError::Io)
}

/// Abre una clave bajo `HKCU`; `Ok(None)` si no existe todavía.
fn open_key(subkey: &str, access: u32) -> Result<Option<HKEY>, AutostartError> {
    let subkey_w = wide(subkey);
    let mut hkey: HKEY = std::ptr::null_mut();
    // SAFETY: `subkey_w` es una cadena UTF-16 válida terminada en NUL y
    // `hkey` apunta a una variable local válida que la API rellena.
    let status =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, access, &mut hkey) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(AutostartError::Registry(status));
    }
    Ok(Some(hkey))
}

/// Lee el valor `value_name` de la clave `Run`; `None` si no existe.
fn query_value_in(subkey: &str, value_name: &str) -> Result<Option<Vec<u16>>, AutostartError> {
    let Some(hkey) = open_key(subkey, KEY_READ | KEY_QUERY_VALUE)? else {
        return Ok(None);
    };
    let value_w = wide(value_name);
    let mut kind: u32 = 0;
    let mut size: u32 = 0;
    // SAFETY: primera llamada con buffer nulo para obtener el tamaño; los
    // punteros de salida son variables locales válidas.
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            value_w.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        // SAFETY: `hkey` es un handle abierto válido.
        unsafe { RegCloseKey(hkey) };
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        // SAFETY: `hkey` es un handle abierto válido.
        unsafe { RegCloseKey(hkey) };
        return Err(AutostartError::Registry(status));
    }
    let mut buffer = vec![0u8; size as usize];
    let mut read_size = size;
    // SAFETY: `buffer` tiene exactamente `read_size` bytes y la API escribe
    // como máximo ese tamaño; `hkey` sigue abierto.
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            value_w.as_ptr(),
            std::ptr::null(),
            &mut kind,
            buffer.as_mut_ptr(),
            &mut read_size,
        )
    };
    // SAFETY: `hkey` es un handle abierto válido.
    unsafe { RegCloseKey(hkey) };
    if status != ERROR_SUCCESS {
        return Err(AutostartError::Registry(status));
    }
    buffer.truncate(read_size as usize);
    let words: Vec<u16> = buffer
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    Ok(Some(words))
}

/// Escribe el valor `Run` en `subkey`/`value_name` dado (idempotente).
fn install_in(subkey: &str, value_name: &str, exe: &str) -> Result<(), AutostartError> {
    let subkey_w = wide(subkey);
    let value_w = wide(value_name);
    let mut hkey: HKEY = std::ptr::null_mut();
    let mut disposition: u32 = 0;
    // SAFETY: todos los punteros son cadenas UTF-16 válidas o variables
    // locales; `security_attributes` y `lpclass` nulos son válidos.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE | KEY_QUERY_VALUE,
            std::ptr::null(),
            &mut hkey,
            &mut disposition,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(AutostartError::Registry(status));
    }
    let command = wide(&command_for(exe));
    // SAFETY: `hkey` es un handle abierto válido, `command` es UTF-16
    // terminada en NUL y `cbdata` es su tamaño en bytes (incluido el NUL).
    let status = unsafe {
        RegSetValueExW(
            hkey,
            value_w.as_ptr(),
            0,
            REG_SZ,
            command.as_ptr() as *const u8,
            (command.len() * std::mem::size_of::<u16>()) as u32,
        )
    };
    // SAFETY: `hkey` es un handle abierto válido.
    unsafe { RegCloseKey(hkey) };
    if status != ERROR_SUCCESS {
        return Err(AutostartError::Registry(status));
    }
    Ok(())
}

/// Elimina el valor `Run` de `subkey`/`value_name`; `Ok(false)` si no existía.
fn remove_in(subkey: &str, value_name: &str) -> Result<bool, AutostartError> {
    let Some(hkey) = open_key(subkey, KEY_SET_VALUE | KEY_QUERY_VALUE)? else {
        return Ok(false);
    };
    let value_w = wide(value_name);
    // SAFETY: `hkey` es un handle abierto válido y `value_w` es UTF-16 NUL.
    let status = unsafe { RegDeleteValueW(hkey, value_w.as_ptr()) };
    // SAFETY: `hkey` es un handle abierto válido.
    unsafe { RegCloseKey(hkey) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if status != ERROR_SUCCESS {
        return Err(AutostartError::Registry(status));
    }
    Ok(true)
}

/// ¿Está instalada la entrada de autoarranque (W5)? Comprueba el valor real
/// del Registro, no una copia en memoria.
pub fn is_installed() -> bool {
    matches!(query_value_in(RUN_KEY, VALUE_NAME), Ok(Some(_)))
}

/// Instala la entrada (W5 on), idempotente.
pub fn install() -> Result<(), AutostartError> {
    let exe = server_exec_path()?;
    install_in(RUN_KEY, VALUE_NAME, &exe)
}

/// Elimina la entrada (W5 off). Sin entrada previa es no-op (devuelve false).
pub fn remove() -> Result<bool, AutostartError> {
    remove_in(RUN_KEY, VALUE_NAME)
}

/// Identificador lógico de la entrada, expuesto para diagnóstico.
pub fn app_id() -> &'static str {
    APP_ID
}

// ENG §6: unwrap/expect permitidos solo en tests.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_subkey() -> String {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        format!(
            "Software\\TwinpadAutostartTest-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        )
    }

    fn delete_key(subkey: &str) {
        use windows_sys::Win32::System::Registry::RegDeleteKeyW;
        let subkey_w = wide(subkey);
        // SAFETY: `subkey_w` es UTF-16 NUL; borrar una clave de prueba propia
        // vacía es una operación válida.
        unsafe {
            RegDeleteKeyW(HKEY_CURRENT_USER, subkey_w.as_ptr());
        }
    }

    /// TEST-0331 (CR-224, SPEC-010 W5/W11): el valor `Run` de Windows se
    /// escribe entrecomillado, es idempotente y `remove` lo elimina (no-op si
    /// no existe). Se usa una clave temporal bajo HKCU para no tocar el
    /// autoarranque real del usuario.
    #[test]
    fn install_and_remove_are_idempotent_in_registry() {
        assert_eq!(
            command_for(r"C:\Program Files\Twinpad\twinpad-server.exe"),
            "\"C:\\Program Files\\Twinpad\\twinpad-server.exe\""
        );
        let subkey = temp_subkey();
        assert!(query_value_in(&subkey, VALUE_NAME).unwrap().is_none());
        assert!(!remove_in(&subkey, VALUE_NAME).unwrap());

        install_in(
            &subkey,
            VALUE_NAME,
            r"C:\Program Files\Twinpad\twinpad-server.exe",
        )
        .unwrap();
        let first = query_value_in(&subkey, VALUE_NAME).unwrap().unwrap();
        install_in(
            &subkey,
            VALUE_NAME,
            r"C:\Program Files\Twinpad\twinpad-server.exe",
        )
        .unwrap();
        let second = query_value_in(&subkey, VALUE_NAME).unwrap().unwrap();
        assert_eq!(first, second, "segunda instalación: mismo contenido");
        let text = String::from_utf16_lossy(&first);
        assert_eq!(
            text.trim_end_matches('\0'),
            "\"C:\\Program Files\\Twinpad\\twinpad-server.exe\""
        );

        assert!(remove_in(&subkey, VALUE_NAME).unwrap());
        assert!(query_value_in(&subkey, VALUE_NAME).unwrap().is_none());
        assert!(!remove_in(&subkey, VALUE_NAME).unwrap());
        delete_key(&subkey);
    }
}
