//! Canal de sesión por Bluetooth — stub para plataformas sin BlueZ (SPEC-012).
//!
//! SPEC-012 publica el perfil SPP `org.bluez.Profile1` en el bus del sistema
//! de Linux; Windows y macOS no tienen BlueZ ni RFCOMM accesible por D-Bus, así
//! que el canal BT queda ausente (BT-1: best-effort). El Servidor arranca
//! igual, el QR no publica `b` y la sesión sigue por TCP en la LAN (SPEC-001).

/// UUID del servicio (SPEC-012 §3). Se conserva para que el resto del crate
/// compile igual con y sin BlueZ.
pub const SPP_UUID: &str = "7a3f9c1e-2b44-4d0e-9d55-1f0b6a2c0001";

/// Sin BlueZ no hay perfil que registrar: el QR sigue sin `b` (SPEC-012 BT-1).
pub fn publish(_session_port: u16) -> Option<String> {
    None
}

/// Sin el bus del sistema de BlueZ no hay adaptador que consultar: el QR no
/// lleva `b` y la app vuelve a la ruta LAN.
pub fn local_adapter_addr() -> Option<String> {
    None
}
