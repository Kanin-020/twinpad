//! Servidor Twinpad (PC) — componentes `Servidor PC` y `Twinpad Core (PC)` (ARCH §2).
//!
//! Responsabilidad (ARCH §2): gestionar sesiones, exponer el QR de
//! vinculación y coordinar los streams (REQ-001, REQ-002).
//!
//! Módulos (DES-001): `qr` (payload canónico §4.1), `tokens` (almacén
//! R2/R3/R6/R7, owner único ARCH §5), `session` (bucle TCP que alimenta
//! `ServerHandshake`). El binario ejecutable (`main.rs`) es el adaptador
//! con listener real, entropía del SO y QR en stdout (REQ-001 AC-1/2).

/// SPEC-010 W5: en Windows el autoarranque es el valor `Run` del Registro
/// del usuario (CR-224); en el resto, el desktop entry XDG de CR-061.
#[cfg(windows)]
#[path = "autostart_windows.rs"]
pub mod autostart;
#[cfg(not(windows))]
pub mod autostart;
/// Icono de marca compartido por las bandejas de Linux y Windows (CR-221).
pub mod brand_icon;
/// SPEC-012: el canal SPP habla con BlueZ por D-Bus del sistema (solo
/// Linux). Fuera de Linux no hay BlueZ y el módulo cede a un stub: el QR
/// queda sin `b` (BT-1, best-effort) y la sesión sigue por TCP en la LAN.
#[cfg(target_os = "linux")]
pub mod bt_channel;
#[cfg(not(target_os = "linux"))]
#[path = "bt_channel_other.rs"]
pub mod bt_channel;
pub mod data_dir;
pub mod device_store;
/// SPEC-010 W11 (CR-230): subcomando `--install-viiper` que ejecuta el
/// instalador ya elevado desde `twinpad-server.exe`.
#[cfg(windows)]
#[path = "elevation_windows.rs"]
pub mod elevation;
pub mod game_media;
pub mod games;
pub mod heartbeat;
pub mod host_metrics;
pub mod i18n;
pub mod integrations;
pub mod mdns;
pub mod media;
pub mod media_udp;
pub mod pc_keyboard;
pub mod players;
pub mod qr;
pub mod qr_render;
pub mod registry;
pub mod session;
pub mod tokens;
/// SPEC-010 W1: la bandeja es un StatusNotifierItem (`ksni`) sobre D-Bus
/// del escritorio Linux. En Windows la bandeja es el icono nativo de la
/// bandeja del sistema (`tray-icon` sobre Shell_NotifyIcon, CR-221). En
/// macOS no existe ninguno de los dos: el stub mantiene el arranque y abre
/// la página en el navegador del sistema (W3).
#[cfg(target_os = "linux")]
pub mod tray;
#[cfg(windows)]
#[path = "tray_windows.rs"]
pub mod tray;
#[cfg(not(any(target_os = "linux", windows)))]
#[path = "tray_other.rs"]
pub mod tray;
pub mod video;
/// CR-113: el mando virtual DualSense se publica por `/dev/uhid`, que solo
/// existe en Linux. Fuera de Linux el módulo cede a un stub que conserva
/// preferencia y `ENV_VAR` y deja el mando apagado (el Servidor arranca
/// igual; SPEC-010 W10).
#[cfg(target_os = "linux")]
pub mod virtual_pad;
/// En Windows el mando virtual se publica con un DualSense de VIIPER
/// (CR-228); en el resto de plataformas no-Linux sigue el stub fail-soft.
#[cfg(windows)]
#[path = "virtual_pad_windows.rs"]
pub mod virtual_pad;
#[cfg(not(any(target_os = "linux", windows)))]
#[path = "virtual_pad_other.rs"]
pub mod virtual_pad;
pub mod webui;
