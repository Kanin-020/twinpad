//! Mando virtual en Windows mediante VIIPER (SPEC-010 W10/W11, CR-228).
//!
//! Publica un DualSense virtual (VID 054C:0CE6) con el cliente Rust
//! `viiper-client` sobre el servidor local VIIPER (TCP 127.0.0.1:3242). VIIPER
//! emula el DualSense por USBIP y necesita el driver `usbip-win2`; el paquete
//! Windows incluye `viiper.exe` y `install-viiper.cmd`. Si la API de VIIPER no
//! responde, el servidor intenta arrancar `viiper.exe server` desde su carpeta
//! o desde `%LOCALAPPDATA%\VIIPER\viiper.exe`. Sin VIIPER o sin el driver, el
//! servidor arranca igual y el mando queda apagado (E9); encenderlo desde la
//! página o la bandeja devuelve el motivo.
//!
//! El estado que se envía a VIIPER cubre sticks, gatillos, D-pad, botones,
//! PS, click del touchpad, touchpad, IMU y rumble de salida (CR-228).

use std::net::SocketAddr;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use twinpad_core::input::InputMsg;
use viiper_client::devices::dualsense::{
    BUTTON_CIRCLE, BUTTON_CREATE, BUTTON_CROSS, BUTTON_L1, BUTTON_L2, BUTTON_L3, BUTTON_OPTIONS,
    BUTTON_PS, BUTTON_R1, BUTTON_R2, BUTTON_R3, BUTTON_SQUARE, BUTTON_TOUCHPAD, BUTTON_TRIANGLE,
    D_PAD_DOWN, D_PAD_LEFT, D_PAD_RIGHT, D_PAD_UP, DualsenseInput, DualsenseOutput, OUTPUT_SIZE,
    TOUCHPAD_MAX_X, TOUCHPAD_MAX_Y, UPDATE_FLAG1_HAPTICS_SELECT, UPDATE_FLAG1_RUMBLE,
    accel_ms2_to_raw, gyro_dps_to_raw,
};
use viiper_client::{DeviceCreateRequest, DeviceOutput, ViiperClient};

/// Variable de entorno del backend: `0|off|none` lo desactiva en el arranque
/// sin preferencia guardada (CR-146).
pub const ENV_VAR: &str = "TWINPAD_VIRTUAL_PAD";

/// VIIPER usa por defecto la API local en `127.0.0.1:3242` (CR-228).
const VIIPER_API_ADDR: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 3242);
/// Tiempo máximo de espera a que arranque el `viiper.exe` empaquetado.
const VIIPER_START_TIMEOUT_MS: u64 = 3000;
const VIIPER_POLL_MS: u64 = 50;
/// Coordenada normalizada del toque (0…65535) al rango del DualSense.
const TOUCH_COORD_MAX: i32 = 65_535;

/// `strong` = motor izquierdo (`motor_left`), `weak` = derecho (`motor_right`).
pub type RumbleListener = Arc<dyn Fn(u8, u8) + Send + Sync>;

/// D-pad con formato de bits que espera VIIPER (`D_PAD_*` no es el hat 0…8
/// de la Signature).
fn dpad_bits(dpad: u8) -> u8 {
    match dpad {
        0 => D_PAD_UP,
        1 => D_PAD_UP | D_PAD_RIGHT,
        2 => D_PAD_RIGHT,
        3 => D_PAD_DOWN | D_PAD_RIGHT,
        4 => D_PAD_DOWN,
        5 => D_PAD_DOWN | D_PAD_LEFT,
        6 => D_PAD_LEFT,
        7 => D_PAD_UP | D_PAD_LEFT,
        _ => 0,
    }
}

fn buttons_bits(buttons: u16, trigger_l2: u8, trigger_r2: u8) -> u32 {
    let mut mask = 0u32;
    if buttons & (1 << 2) != 0 {
        mask |= BUTTON_SQUARE; // X → cuadrado
    }
    if buttons & (1 << 0) != 0 {
        mask |= BUTTON_CROSS; // A → cruz
    }
    if buttons & (1 << 1) != 0 {
        mask |= BUTTON_CIRCLE; // B → círculo
    }
    if buttons & (1 << 3) != 0 {
        mask |= BUTTON_TRIANGLE; // Y → triángulo
    }
    if buttons & (1 << 4) != 0 {
        mask |= BUTTON_L1;
    }
    if buttons & (1 << 5) != 0 {
        mask |= BUTTON_R1;
    }
    if trigger_l2 > 0 {
        mask |= BUTTON_L2;
    }
    if trigger_r2 > 0 {
        mask |= BUTTON_R2;
    }
    if buttons & (1 << 9) != 0 {
        mask |= BUTTON_CREATE; // Select → Create
    }
    if buttons & (1 << 8) != 0 {
        mask |= BUTTON_OPTIONS; // Start → Options
    }
    if buttons & (1 << 6) != 0 {
        mask |= BUTTON_L3;
    }
    if buttons & (1 << 7) != 0 {
        mask |= BUTTON_R3;
    }
    if buttons & (1 << 10) != 0 {
        mask |= BUTTON_PS; // Home → PS
    }
    if buttons & (1 << 11) != 0 {
        mask |= BUTTON_TOUCHPAD; // extra_2 → click del touchpad
    }
    mask
}

/// Coordenada normalizada del toque → rango del touchpad DualSense.
fn scale_touch(value: u16, max: u16) -> u16 {
    let scaled = i32::from(value) * i32::from(max) / TOUCH_COORD_MAX;
    scaled.clamp(0, i32::from(max)) as u16
}

fn gyro_raw(value: f32) -> i16 {
    if value.is_finite() {
        gyro_dps_to_raw(f64::from(value).to_degrees())
    } else {
        0
    }
}

fn accel_raw(value: f32) -> i16 {
    if value.is_finite() {
        accel_ms2_to_raw(f64::from(value))
    } else {
        0
    }
}

/// Traduce un `input_report` de la Signature al estado de entrada de VIIPER.
pub(crate) fn dualsense_input_from_input(msg: &InputMsg, include_touch: bool) -> DualsenseInput {
    let InputMsg::InputReport {
        stick_lx,
        stick_ly,
        stick_rx,
        stick_ry,
        dpad,
        buttons,
        trigger_l2,
        trigger_r2,
        motion,
        touch_x,
        touch_y,
        touch_pressed,
        ..
    } = msg;
    let mut input = DualsenseInput {
        stick_lx: *stick_lx,
        stick_ly: *stick_ly,
        stick_rx: *stick_rx,
        stick_ry: *stick_ry,
        buttons: buttons_bits(*buttons, *trigger_l2, *trigger_r2),
        dpad: dpad_bits(*dpad),
        trigger_l2: *trigger_l2,
        trigger_r2: *trigger_r2,
        ..DualsenseInput::default()
    };
    if let Some(motion) = motion {
        input.gyro_x = gyro_raw(motion.gyro[0]);
        input.gyro_y = gyro_raw(motion.gyro[1]);
        input.gyro_z = gyro_raw(motion.gyro[2]);
        input.accel_x = accel_raw(motion.accel[0]);
        input.accel_y = accel_raw(motion.accel[1]);
        input.accel_z = accel_raw(motion.accel[2]);
    }
    if include_touch && *touch_pressed {
        input.touch1x = scale_touch(*touch_x, TOUCHPAD_MAX_X);
        input.touch1y = scale_touch(*touch_y, TOUCHPAD_MAX_Y);
        input.touch1_active = 1;
    }
    input
}

/// Bloque de rumble de la salida VIIPER (31 bytes): los motores están
/// activos con `UpdateFlag1Rumble` o `UpdateFlag1HapticsSelect`; un reporte
/// con los tres flags a cero es la parada explícita.
pub(crate) fn decode_output_rumble(report: &[u8]) -> Option<(u8, u8)> {
    let output = DualsenseOutput::from_bytes(report).ok()?;
    if output.update_flags1 & (UPDATE_FLAG1_RUMBLE | UPDATE_FLAG1_HAPTICS_SELECT) != 0 {
        return Some((output.rumble_large, output.rumble_small));
    }
    if output.update_flags1 == 0 && output.update_flags2 == 0 && output.update_flags3 == 0 {
        return Some((0, 0));
    }
    None
}

fn viiper_executable() -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("viiper.exe"));
            candidates.push(dir.join("viiper-windows-amd64.exe"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(
            std::path::PathBuf::from(local)
                .join("VIIPER")
                .join("viiper.exe"),
        );
    }
    candidates.into_iter().find(|path| path.is_file())
}

fn spawn_viiper_server() -> Option<Child> {
    let path = viiper_executable()?;
    let mut command = Command::new(path);
    command.args(["server", "--no-tray", "--update-notify=none"]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.spawn().ok()
}

fn stop_spawned(child: &mut Option<Child>) {
    if let Some(mut process) = child.take() {
        let _ = process.kill();
        let _ = process.wait();
    }
}

fn connect_or_spawn_viiper() -> Result<(ViiperClient, Option<Child>), String> {
    let client = ViiperClient::new(VIIPER_API_ADDR);
    if client.ping().is_ok() {
        return Ok((client, None));
    }
    let mut spawned = spawn_viiper_server();
    if spawned.is_some() {
        let attempts = VIIPER_START_TIMEOUT_MS / VIIPER_POLL_MS;
        for _ in 0..attempts {
            thread::sleep(Duration::from_millis(VIIPER_POLL_MS));
            if client.ping().is_ok() {
                return Ok((client, spawned));
            }
        }
        stop_spawned(&mut spawned);
    }
    Err(format!(
        "VIIPER no disponible en {VIIPER_API_ADDR}; ejecuta install-viiper.cmd (instala usbip-win2 y VIIPER) o arranca viiper.exe para usar el mando virtual"
    ))
}

/// Mando virtual en ejecución (un DualSense conectado al servidor VIIPER).
pub struct VirtualPad {
    client: ViiperClient,
    bus_id: u32,
    dev_id: String,
    stream: Mutex<Option<viiper_client::DeviceStream>>,
    rumble_listener: Arc<Mutex<Option<RumbleListener>>>,
    spawned_viiper: Option<Child>,
}

impl VirtualPad {
    /// Conecta (o arranca) VIIPER, crea un bus y publica un DualSense virtual.
    pub fn start() -> std::io::Result<Self> {
        let (client, mut spawned) = connect_or_spawn_viiper().map_err(std::io::Error::other)?;
        let bus_id = match client.bus_create(None) {
            Ok(response) => response.bus_id,
            Err(error) => {
                stop_spawned(&mut spawned);
                return Err(std::io::Error::other(format!(
                    "VIIPER no pudo crear el bus virtual: {error}"
                )));
            }
        };
        let request = DeviceCreateRequest {
            r#type: Some("dualsense".to_string()),
            id_vendor: None,
            id_product: None,
            device_specific: None,
        };
        let device = match client.bus_device_add(bus_id, &request) {
            Ok(device) => device,
            Err(error) => {
                let _ = client.bus_remove(Some(bus_id));
                stop_spawned(&mut spawned);
                return Err(std::io::Error::other(format!(
                    "VIIPER no pudo conectar el DualSense virtual ({error}); instala usbip-win2 con install-viiper.cmd"
                )));
            }
        };
        let mut stream = match client.connect_device(bus_id, &device.dev_id) {
            Ok(stream) => stream,
            Err(error) => {
                let _ = client.bus_device_remove(bus_id, Some(&device.dev_id));
                let _ = client.bus_remove(Some(bus_id));
                stop_spawned(&mut spawned);
                return Err(std::io::Error::other(format!(
                    "no se pudo abrir el flujo del DualSense virtual: {error}"
                )));
            }
        };
        let listener_slot: Arc<Mutex<Option<RumbleListener>>> = Arc::new(Mutex::new(None));
        let callback_slot = Arc::clone(&listener_slot);
        if let Err(error) = stream.on_output(move |reader| {
            let mut buffer = [0u8; OUTPUT_SIZE];
            reader.read_exact(&mut buffer)?;
            if let Some((strong, weak)) = decode_output_rumble(&buffer) {
                let listener = callback_slot.lock().ok().and_then(|guard| guard.clone());
                if let Some(listener) = listener {
                    listener(strong, weak);
                }
            }
            Ok(())
        }) {
            drop(stream);
            let _ = client.bus_device_remove(bus_id, Some(&device.dev_id));
            let _ = client.bus_remove(Some(bus_id));
            stop_spawned(&mut spawned);
            return Err(std::io::Error::other(format!(
                "no se pudo escuchar la salida del DualSense virtual: {error}"
            )));
        }
        Ok(Self {
            client,
            bus_id,
            dev_id: device.dev_id,
            stream: Mutex::new(Some(stream)),
            rumble_listener: listener_slot,
            spawned_viiper: spawned,
        })
    }

    fn send_input(&self, input: &DualsenseInput) {
        if let Ok(mut stream) = self.stream.lock() {
            if let Some(stream) = stream.as_mut() {
                let _ = stream.send(input);
            }
        }
    }

    /// Aplica la última instantánea aceptada de la Signature (SPEC-004 §4).
    pub fn update(&self, msg: &InputMsg) {
        self.send_input(&dualsense_input_from_input(msg, true));
    }

    /// CR-218: espeja el reporte salvo el punto de contacto táctil.
    pub fn update_without_touch(&self, msg: &InputMsg) {
        self.send_input(&dualsense_input_from_input(msg, false));
    }

    /// Suelta todos los controles (fin de sesión): evita botones pegados.
    pub fn release_all(&self) {
        self.send_input(&DualsenseInput::default());
    }

    /// CR-131/CR-228: registra el destinatario del rumble que el host escribe
    /// al DualSense virtual; VIIPER lo entrega por el stream de salida.
    pub fn set_rumble_listener(&self, listener: RumbleListener) {
        if let Ok(mut slot) = self.rumble_listener.lock() {
            *slot = Some(listener);
        }
    }
}

impl Drop for VirtualPad {
    fn drop(&mut self) {
        if let Ok(stream) = self.stream.get_mut() {
            let _ = stream.take();
        }
        let _ = self
            .client
            .bus_device_remove(self.bus_id, Some(&self.dev_id));
        let _ = self.client.bus_remove(Some(self.bus_id));
        stop_spawned(&mut self.spawned_viiper);
    }
}

/// Fichero de preferencia del mando virtual en la carpeta de datos (SPEC-010
/// W10, CR-114): `on`/`off`, elegido desde la página local.
const PREFERENCE_FILE: &str = "virtual-pad";

/// Mando virtual gobernable en caliente (SPEC-010 W10, CR-114).
pub struct VirtualPadManager {
    preference: Option<std::path::PathBuf>,
    pad: Mutex<Option<Arc<VirtualPad>>>,
    rumble_listener: Mutex<Option<RumbleListener>>,
}

impl VirtualPadManager {
    /// Arranca el servidor con la preferencia guardada o, si no existe, con el
    /// mando activado salvo `TWINPAD_VIRTUAL_PAD=0|off|none` (CR-146). Un fallo
    /// al crear el mando VIIPER no aborta el server (E9).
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
                        "Mando virtual DualSense activo (VIIPER, VID 054C:0CE6); recibe los \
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

    /// Enciende o apaga el DualSense virtual y recuerda la elección. Apagar es
    /// inmediato (el dispositivo desaparece del SO); encender puede fallar si
    /// VIIPER o usbip-win2 no están disponibles, y entonces el estado no cambia.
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

    /// CR-218: espeja el reporte sin el punto de contacto táctil.
    pub fn update_without_touch(&self, msg: &InputMsg) {
        if let Ok(slot) = self.pad.lock() {
            if let Some(pad) = slot.as_ref() {
                pad.update_without_touch(msg);
            }
        }
    }

    /// CR-131: el listener recibe el rumble del DualSense virtual; se aplica
    /// también al mando que se encienda más adelante desde la página o el tray.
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

/// Lectura de `TWINPAD_VIRTUAL_PAD`, separada para poder testarla.
fn env_requested_value(raw: Option<&str>) -> Option<bool> {
    match raw?.trim().to_ascii_lowercase().as_str() {
        "dualsense" | "ds4" | "ds5" | "1" | "true" | "on" => Some(true),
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use twinpad_core::input::MotionSample;
    use viiper_client::devices::dualsense::UPDATE_FLAG2_LED;

    fn input(buttons: u16, dpad: u8, trigger_l2: u8, trigger_r2: u8) -> InputMsg {
        InputMsg::InputReport {
            seq: 1,
            stick_lx: 0,
            stick_ly: 0,
            stick_rx: 0,
            stick_ry: 0,
            dpad,
            buttons,
            trigger_l2,
            trigger_r2,
            motion: None,
            touch_x: 0,
            touch_y: 0,
            touch_pressed: false,
            player: None,
        }
    }

    /// TEST-0336 (CR-228, SPEC-010 W10/W11): el mapeo Signature → DualSense
    /// de VIIPER traduce sticks, D-pad (hat → bits), botones, gatillos
    /// digitales, PS/click del touchpad, touchpad, IMU y rumble de salida.
    #[test]
    fn dualsense_input_maps_buttons_sticks_dpad_touch_motion_and_rumble() {
        let neutral = dualsense_input_from_input(&input(0, 8, 0, 0), true);
        assert_eq!(neutral.stick_lx, 0);
        assert_eq!(neutral.stick_ly, 0);
        assert_eq!(neutral.stick_rx, 0);
        assert_eq!(neutral.stick_ry, 0);
        assert_eq!(neutral.buttons, 0);
        assert_eq!(neutral.dpad, 0);
        assert_eq!(neutral.touch1_active, 0);
        assert_eq!(neutral.trigger_l2, 0);
        assert_eq!(neutral.trigger_r2, 0);

        // Todos los botones canónicos: A→cruz, B→círculo, X→cuadrado,
        // Y→triángulo, L1/R1, L3/R3, Start→Options, Select→Create,
        // Home→PS y extra_2→click del touchpad.
        let combo = dualsense_input_from_input(&input(0x0FFF, 1, 200, 255), true);
        assert_eq!(
            combo.buttons,
            BUTTON_SQUARE
                | BUTTON_CROSS
                | BUTTON_CIRCLE
                | BUTTON_TRIANGLE
                | BUTTON_L1
                | BUTTON_R1
                | BUTTON_L2
                | BUTTON_R2
                | BUTTON_CREATE
                | BUTTON_OPTIONS
                | BUTTON_L3
                | BUTTON_R3
                | BUTTON_PS
                | BUTTON_TOUCHPAD
        );
        assert_eq!(combo.dpad, D_PAD_UP | D_PAD_RIGHT);
        assert_eq!(combo.trigger_l2, 200);
        assert_eq!(combo.trigger_r2, 255);

        // D-pad: 4 (abajo) y 8/valor inválido (neutro).
        assert_eq!(
            dualsense_input_from_input(&input(0, 4, 0, 0), true).dpad,
            D_PAD_DOWN
        );
        assert_eq!(dualsense_input_from_input(&input(0, 8, 0, 0), true).dpad, 0);
        assert_eq!(dualsense_input_from_input(&input(0, 9, 0, 0), true).dpad, 0);

        // Sticks: la Signature ya usa −127…127 y VIIPER i8.
        let sticks = dualsense_input_from_input(
            &InputMsg::InputReport {
                seq: 2,
                stick_lx: -127,
                stick_ly: 127,
                stick_rx: -42,
                stick_ry: 42,
                dpad: 8,
                buttons: 0,
                trigger_l2: 0,
                trigger_r2: 0,
                motion: None,
                touch_x: 0,
                touch_y: 0,
                touch_pressed: false,
                player: None,
            },
            true,
        );
        assert_eq!(
            (
                sticks.stick_lx,
                sticks.stick_ly,
                sticks.stick_rx,
                sticks.stick_ry
            ),
            (-127, 127, -42, 42)
        );

        // Touchpad: 65535→1920, 123→2; sin contacto o sin táctil queda inactivo.
        let with_touch = dualsense_input_from_input(
            &InputMsg::InputReport {
                seq: 3,
                stick_lx: 0,
                stick_ly: 0,
                stick_rx: 0,
                stick_ry: 0,
                dpad: 8,
                buttons: 0,
                trigger_l2: 0,
                trigger_r2: 0,
                motion: Some(MotionSample {
                    timestamp_us: 10,
                    accel: [0.0, 0.0, 9.80665],
                    gyro: [0.0, 1.0, -1.0],
                }),
                touch_x: 65_535,
                touch_y: 123,
                touch_pressed: true,
                player: None,
            },
            true,
        );
        assert_eq!(with_touch.touch1x, 1920);
        assert_eq!(with_touch.touch1y, 2);
        assert_eq!(with_touch.touch1_active, 1);
        assert_eq!(with_touch.gyro_x, 0);
        assert_eq!(with_touch.gyro_y, 939);
        assert_eq!(with_touch.gyro_z, -939);
        assert_eq!(with_touch.accel_z, 8189);

        let without_touch = dualsense_input_from_input(
            &InputMsg::InputReport {
                seq: 4,
                stick_lx: 0,
                stick_ly: 0,
                stick_rx: 0,
                stick_ry: 0,
                dpad: 8,
                buttons: 0,
                trigger_l2: 0,
                trigger_r2: 0,
                motion: None,
                touch_x: 65_535,
                touch_y: 123,
                touch_pressed: true,
                player: None,
            },
            false,
        );
        assert_eq!(without_touch.touch1_active, 0);
        assert_eq!(without_touch.touch1x, 0);
        assert_eq!(without_touch.touch1y, 0);

        // Rumble de salida (wire de 31 bytes): small=100, large=200; un reporte
        // solo de LED no se interpreta como parada; flags a cero sí.
        let mut wire = [0u8; OUTPUT_SIZE];
        wire[0] = UPDATE_FLAG1_RUMBLE;
        wire[3] = 100;
        wire[4] = 200;
        assert_eq!(decode_output_rumble(&wire), Some((200, 100)));
        let mut stop = [0u8; OUTPUT_SIZE];
        assert_eq!(decode_output_rumble(&stop), Some((0, 0)));
        stop[1] = UPDATE_FLAG2_LED;
        assert_eq!(decode_output_rumble(&stop), None);
    }

    /// TEST-0333 (CR-224/CR-228, SPEC-010 W10/CR-146): la variable de entorno y
    /// la preferencia mantienen el contrato (`off` apaga; `on` enciende).
    #[test]
    fn env_and_preference_contract_holds() {
        assert_eq!(env_requested_value(Some(" off ")), Some(false));
        assert_eq!(env_requested_value(Some("0")), Some(false));
        assert_eq!(env_requested_value(Some("on")), Some(true));
        assert_eq!(env_requested_value(Some("basura")), None);
        let dir = std::env::temp_dir().join(format!(
            "twinpad-virtualpad-pref-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("virtual-pad");
        write_preference(Some(&path), false).unwrap();
        assert_eq!(read_preference(Some(&path)), Some(false));
        write_preference(Some(&path), true).unwrap();
        assert_eq!(read_preference(Some(&path)), Some(true));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
