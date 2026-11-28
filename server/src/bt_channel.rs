//! Canal de sesión por Bluetooth clásico (perfil SPP) — SPEC-012 / CR-144.
//!
//! El Servidor publica un perfil `org.bluez.Profile1` con rol `server` en el
//! bus del sistema. Cada conexión RFCOMM aceptada por BlueZ llega como un
//! descriptor ya conectado; el adaptador lo puentea contra el listener de
//! sesión local (`127.0.0.1:<puerto>`) para que el Handshake y todo el tráfico
//! de sesión sean exactamente los de SPEC-001, sin duplicar el contrato.
//!
//! El canal transporta solo control e inputs (CR-146): no hay túnel de medios.
//!
//! Best-effort (BT-1): si no hay adaptador, BlueZ no responde o el registro
//! falla, el Servidor arranca igual y el QR no publica `b`.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpStream};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use zbus::zvariant::{OwnedFd, OwnedObjectPath, OwnedValue, Str};

/// UUID del servicio (SPEC-012 §3). La app abre el canal con este UUID.
pub const SPP_UUID: &str = "7a3f9c1e-2b44-4d0e-9d55-1f0b6a2c0001";

/// Ruta D-Bus del objeto que implementa `org.bluez.Profile1`.
const PROFILE_PATH: &str = "/org/twinpad/spp";

/// Nombre del perfil en SDP (SPEC-012 R1).
const PROFILE_NAME: &str = "Twinpad Session";

/// Espera máxima a que BlueZ confirme el registro antes de seguir sin canal.
const REGISTER_TIMEOUT: Duration = Duration::from_secs(3);

/// Longitud máxima de un frame binario del canal: por encima el enlace se
/// cierra en vez de reservar memoria arbitraria (SPEC-012 BT-3, CR-146).
const MAX_FRAME_BYTES: usize = 1_048_576;

/// Longitud máxima de un frame de control completo, `{` y `\n` incluidos
/// (SPEC-012 §4): sin `\n` dentro del tope el enlace se cierra (BT-3) en vez
/// de acumular bytes sin límite, igual que hace la app (CR-149).
const CONTROL_MAX_BYTES: usize = 65_536;

/// Publica el servicio SPP y devuelve la dirección BT del adaptador solo si el
/// registro tuvo éxito (SPEC-012 R1/R2). `None` → el QR no lleva `b`.
pub fn publish(session_port: u16) -> Option<String> {
    if std::env::var("TWINPAD_BT_CHANNEL").is_ok_and(|v| v == "0") {
        eprintln!("Twinpad: canal BT desactivado por TWINPAD_BT_CHANNEL=0.");
        return None;
    }
    let (ready_tx, ready_rx) = mpsc::channel::<Option<String>>();
    std::thread::Builder::new()
        .name("twinpad-bt-channel".into())
        .spawn(move || serve(session_port, ready_tx))
        .ok()?;
    match ready_rx.recv_timeout(REGISTER_TIMEOUT) {
        Ok(Some(addr)) => {
            eprintln!("Twinpad: canal BT (SPP {SPP_UUID}) publicado; QR con b={addr}");
            Some(addr)
        }
        Ok(None) => None,
        Err(_) => {
            eprintln!("Twinpad: BlueZ no confirmó el perfil SPP en 3 s; sin canal BT.");
            None
        }
    }
}

/// Dirección MAC del adaptador (`AA:BB:CC:DD:EE:FF` en mayúsculas).
/// Se intenta sysfs y, si el kernel no lo expone (6.4+), BlueZ por D-Bus.
pub fn local_adapter_addr() -> Option<String> {
    let from_sysfs = std::fs::read_to_string("/sys/class/bluetooth/hci0/address")
        .ok()
        .map(|raw| raw.trim().to_ascii_uppercase())
        .filter(|addr| twinpad_core::qr::validate_bt_addr(addr).is_ok());
    if from_sysfs.is_some() {
        return from_sysfs;
    }
    let address = async_io::block_on(async {
        let connection = zbus::Connection::system().await.ok()?;
        let adapter = Adapter1Proxy::new(&connection).await.ok()?;
        adapter.address().await.ok()
    })?;
    let address = address.trim().to_ascii_uppercase();
    twinpad_core::qr::validate_bt_addr(&address)
        .ok()
        .map(|()| address)
}

#[zbus::proxy(
    interface = "org.bluez.Adapter1",
    default_service = "org.bluez",
    default_path = "/org/bluez/hci0"
)]
trait Adapter1 {
    #[zbus(property)]
    fn address(&self) -> zbus::Result<String>;
}

/// Perfil SPP servido a BlueZ. Cada `NewConnection` abre un puente.
struct SppProfile {
    session_port: u16,
}

#[zbus::interface(name = "org.bluez.Profile1")]
impl SppProfile {
    /// BlueZ entrega el descriptor RFCOMM ya conectado (SPEC-012 R3).
    async fn new_connection(
        &self,
        device: OwnedObjectPath,
        fd: OwnedFd,
        _properties: HashMap<String, OwnedValue>,
    ) {
        eprintln!("Twinpad: conexión BT entrante de {}", device.as_str());
        let session_port = self.session_port;
        std::thread::Builder::new()
            .name("twinpad-bt-pair".into())
            .spawn(move || bridge(fd, session_port))
            .ok();
    }

    async fn request_disconnection(&self, _device: OwnedObjectPath) {}

    async fn release(&self) {}
}

#[zbus::proxy(
    interface = "org.bluez.ProfileManager1",
    default_service = "org.bluez",
    default_path = "/org/bluez"
)]
trait ProfileManager1 {
    fn register_profile(
        &self,
        profile: &OwnedObjectPath,
        uuid: &str,
        options: HashMap<String, OwnedValue>,
    ) -> zbus::Result<()>;
}

/// Hilo del bus: registra el perfil y mantiene el servidor de objetos vivo.
fn serve(session_port: u16, ready: mpsc::Sender<Option<String>>) {
    let registered = async_io::block_on(async move { register(session_port).await });
    match registered {
        Ok((connection, addr)) => {
            let _ = ready.send(Some(addr));
            // El ObjectServer atiende `NewConnection` mientras este executor
            // sigue girando; al terminar el proceso, el hilo muere con él.
            async_io::block_on(async {
                loop {
                    connection.executor().tick().await;
                }
            })
        }
        Err(error) => {
            eprintln!("Twinpad: no se pudo publicar el canal BT: {error}");
            let _ = ready.send(None);
        }
    }
}

async fn register(session_port: u16) -> Result<(zbus::Connection, String), zbus::Error> {
    let connection = zbus::Connection::system().await?;
    let path = OwnedObjectPath::try_from(PROFILE_PATH).map_err(zbus::Error::from)?;
    connection
        .object_server()
        .at(PROFILE_PATH, SppProfile { session_port })
        .await?;
    let manager = ProfileManager1Proxy::new(&connection).await?;
    // BlueZ asigna el canal RFCOMM en rol servidor; si exige uno explícito se
    // prueban los canales habituales antes de rendirse (BT-1).
    let mut last_error: Option<zbus::Error> = None;
    for channel in [0u16, 3, 4, 5, 6, 7, 8, 9, 10] {
        match manager
            .register_profile(&path, SPP_UUID, profile_options(channel))
            .await
        {
            Ok(()) => {
                let adapter = Adapter1Proxy::new(&connection).await?;
                let addr = adapter.address().await?.trim().to_ascii_uppercase();
                return Ok((connection, addr));
            }
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| zbus::Error::Failure("sin canal RFCOMM".into())))
}

fn profile_options(channel: u16) -> HashMap<String, OwnedValue> {
    let mut options: HashMap<String, OwnedValue> = HashMap::new();
    let mut put = |key: &str, value: OwnedValue| {
        options.insert(key.to_string(), value);
    };
    put("Name", OwnedValue::from(Str::from(PROFILE_NAME)));
    put("Role", OwnedValue::from(Str::from("server")));
    put("Channel", OwnedValue::from(channel));
    put("AutoConnect", OwnedValue::from(false));
    options
}

/// Una unidad que llega del teléfono por el canal BT (SPEC-012 §4): línea de
/// control o algo que se descarta sin cerrar el canal (BT-5). Los frames
/// binarios del antiguo túnel de medios ya no transportan nada (CR-146).
#[derive(Debug, PartialEq, Eq)]
enum PhoneUnit {
    Control(Vec<u8>),
    Ignored,
}

/// Lee la siguiente unidad del teléfono. `Ok(None)` = enlace cerrado.
fn read_phone_unit<R: BufRead>(reader: &mut R) -> std::io::Result<Option<PhoneUnit>> {
    let mut first = [0u8; 1];
    match reader.read_exact(&mut first) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(error),
    }
    match first[0] {
        b'{' => {
            // SPEC-012 §4: el frame completo (el `{` ya leído + el resto) no
            // supera CONTROL_MAX_BYTES. Se limita la lectura a lo que falta
            // para no reservar memoria arbitraria ante una línea sin `\n`.
            let mut rest = Vec::new();
            let mut limited: std::io::Take<&mut R> =
                std::io::Read::take(reader, (CONTROL_MAX_BYTES - 1) as u64);
            let read = limited.read_until(b'\n', &mut rest)?;
            if read == 0 {
                return Ok(None); // línea sin fin: enlace cortado a media escritura
            }
            if rest.last() != Some(&b'\n') {
                // BT-3: frame de control fuera de rango → el canal se cierra.
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "frame de control mayor que el máximo del canal BT",
                ));
            }
            let mut line = vec![b'{'];
            line.extend_from_slice(&rest);
            Ok(Some(PhoneUnit::Control(line)))
        }
        0x00 => {
            let mut header = [0u8; 5];
            reader.read_exact(&mut header)?;
            let len = u32::from_be_bytes([header[1], header[2], header[3], header[4]]) as usize;
            if len > MAX_FRAME_BYTES {
                // BT-3: longitud fuera de rango → el canal se cierra.
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "frame binario mayor que el máximo del canal BT",
                ));
            }
            let mut payload = vec![0u8; len];
            reader.read_exact(&mut payload)?;
            // CR-146: ningún tipo binario está definido; se descarta el frame.
            Ok(Some(PhoneUnit::Ignored))
        }
        // Byte fuera de todo frame: se descarta y el canal sigue.
        _ => Ok(Some(PhoneUnit::Ignored)),
    }
}

/// Escribe una unidad completa (línea o frame) de forma atómica respecto a la
/// otra: el teléfono nunca ve un frame dentro de una línea (SPEC-012 R4).
fn write_whole(writer: &Mutex<UnixStream>, bytes: &[u8]) -> std::io::Result<()> {
    let mut channel = writer
        .lock()
        .map_err(|_| std::io::Error::other("cerrojo envenenado"))?;
    channel.write_all(bytes)?;
    channel.flush()
}

/// Puente entre el descriptor RFCOMM y la sesión local. El descriptor que
/// entrega BlueZ es un socket conectado: `UnixStream` lo envuelve sin `unsafe`
/// y ofrece `Read`/`Write`/`shutdown` idénticos.
fn bridge(fd: OwnedFd, session_port: u16) {
    let std_fd: std::os::fd::OwnedFd = fd.into();
    let bt = UnixStream::from(std_fd);
    // BlueZ puede entregar el descriptor en modo no bloqueante; el puente usa
    // IO bloqueante como el resto del Servidor.
    let _ = bt.set_nonblocking(false);
    let Ok(bt_write) = bt.try_clone() else {
        return;
    };
    let Ok(bt_read) = bt.try_clone() else {
        return;
    };
    let Ok(tcp) = TcpStream::connect(("127.0.0.1", session_port)) else {
        eprintln!("Twinpad: el listener de sesión no acepta el canal BT");
        return;
    };
    eprintln!("Twinpad: canal BT enlazado con la sesión local {session_port}");
    let Ok(tcp_reader) = tcp.try_clone() else {
        return;
    };
    // Un único cerrojo para las escrituras al teléfono: cada línea o frame
    // sale completo, nunca intercalado (SPEC-012 R4).
    let writer = Arc::new(Mutex::new(bt_write));

    let to_phone = std::thread::spawn({
        let writer = Arc::clone(&writer);
        move || {
            let mut reader = BufReader::new(tcp_reader);
            let mut line = Vec::new();
            loop {
                line.clear();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if write_whole(&writer, &line).is_err() {
                            break;
                        }
                    }
                }
            }
            eprintln!("Twinpad: sesión→BT fin");
        }
    });

    let to_session = std::thread::spawn(move || {
        let mut reader = BufReader::new(bt_read);
        let mut session = tcp;
        loop {
            match read_phone_unit(&mut reader) {
                Ok(Some(PhoneUnit::Control(line))) => {
                    if session
                        .write_all(&line)
                        .and_then(|()| session.flush())
                        .is_err()
                    {
                        break;
                    }
                }
                Ok(Some(PhoneUnit::Ignored)) => {}
                Ok(None) | Err(_) => break,
            }
        }
        eprintln!("Twinpad: BT→sesión fin");
        let _ = session.shutdown(Shutdown::Write);
    });
    let _ = to_session.join();
    let _ = to_phone.join();
    if let Ok(channel) = writer.lock() {
        let _ = channel.shutdown(Shutdown::Both);
    }
}

// ENG §6: unwrap/expect permitidos solo en tests.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // TEST-0241 — verifies SPEC-012 R1 (UUID estable y opciones del perfil).
    #[test]
    fn profile_uuid_is_canonical_and_options_are_server_side() {
        assert_eq!(SPP_UUID.len(), 36);
        assert_eq!(SPP_UUID, SPP_UUID.to_lowercase());
        let options = profile_options(3);
        assert_eq!(
            options.get("Role").unwrap().downcast_ref::<&str>().ok(),
            Some("server")
        );
        assert_eq!(
            options.get("Channel").unwrap().downcast_ref::<u16>().ok(),
            Some(3)
        );
    }

    // TEST-0247 — verifies SPEC-012 R4/R7 (CR-146): el demux separa líneas de
    // control y descarta cualquier frame binario sin romper el canal.
    #[test]
    fn phone_units_split_control_and_discard_binary_frames() {
        let mut stream = Vec::new();
        stream.extend_from_slice(b"{\"type\":\"input_report\"}\n");
        stream.extend_from_slice(&[0x00, 0x01, 0, 0, 0, 3, 9, 8, 7]);
        stream.extend_from_slice(&[0x00, 0x7f, 0, 0, 0, 1, 0xaa]);
        stream.extend_from_slice(b"{\"type\":\"game_select\"}\n");
        let mut reader = std::io::Cursor::new(stream);

        assert_eq!(
            read_phone_unit(&mut reader).unwrap(),
            Some(PhoneUnit::Control(
                b"{\"type\":\"input_report\"}\n".to_vec()
            ))
        );
        assert_eq!(
            read_phone_unit(&mut reader).unwrap(),
            Some(PhoneUnit::Ignored)
        );
        assert_eq!(
            read_phone_unit(&mut reader).unwrap(),
            Some(PhoneUnit::Ignored)
        );
        assert_eq!(
            read_phone_unit(&mut reader).unwrap(),
            Some(PhoneUnit::Control(b"{\"type\":\"game_select\"}\n".to_vec()))
        );
        assert_eq!(read_phone_unit(&mut reader).unwrap(), None);
    }

    // TEST-0248 — verifies SPEC-012 BT-3: una longitud mayor que el máximo
    // cierra el canal en vez de reservar memoria arbitraria.
    #[test]
    fn oversized_binary_frame_is_rejected() {
        let mut stream = Vec::new();
        stream.extend_from_slice(&[0x00, 0x01]);
        stream.extend_from_slice(&(MAX_FRAME_BYTES as u32 + 1).to_be_bytes());
        let mut reader = std::io::Cursor::new(stream);
        assert!(read_phone_unit(&mut reader).is_err());
    }

    // TEST-0262 — verifies SPEC-012 §4/BT-3: una línea de control de 65 536
    // bytes justos se entrega y otra que supera el tope cierra el canal en vez
    // de acumular bytes sin límite (mismo límite que la app, CR-149).
    #[test]
    fn oversized_control_line_is_rejected() {
        let mut fits = Vec::new();
        fits.extend_from_slice(b"{");
        fits.extend(std::iter::repeat_n(b'a', CONTROL_MAX_BYTES - 2));
        fits.push(b'\n');
        assert_eq!(fits.len(), CONTROL_MAX_BYTES);
        let mut reader = std::io::Cursor::new(fits.clone());
        assert_eq!(
            read_phone_unit(&mut reader).unwrap(),
            Some(PhoneUnit::Control(fits))
        );

        let mut too_long = Vec::new();
        too_long.extend_from_slice(b"{");
        too_long.extend(std::iter::repeat_n(b'a', CONTROL_MAX_BYTES));
        too_long.push(b'\n');
        let mut reader = std::io::Cursor::new(too_long);
        assert!(read_phone_unit(&mut reader).is_err());
    }

    #[test]
    fn local_address_is_read_from_sysfs_node() {
        // La ruta existe en Linux con adaptador; sin él el resultado es None.
        if std::path::Path::new("/sys/class/bluetooth/hci0/address").exists() {
            assert!(local_adapter_addr().is_some());
        }
    }
}
