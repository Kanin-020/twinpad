//! CR-199: teclado de la PC — lo que se teclea a mano en el teléfono, sin
//! demanda `keyboard_request` vigente, se escribe en la PC con un teclado
//! virtual del sistema (`/dev/uinput`), no al form del juego.
//!
//! Módulo **FFI/OS** (ENG §13.7): es el único punto con `unsafe`, limitado a
//! las llamadas `ioctl` de `uinput` y a la escritura de `struct input_event`.
//! La lógica testeable (combinaciones de tecla y diferencia de texto) es pura
//! y se prueba sin dispositivo.
//!
//! Mapa de teclas: `us+altgr-intl` (la distribución medida en este PC), que
//! cubre ASCII imprimible y los acentos directos con AltGr; cualquier otro
//! carácter se descarta y se avisa una vez en el log — nunca se escribe otra
//! cosa en su lugar.

// Módulo FFI/OS (ENG §4): el único `unsafe` del Servidor son las llamadas
// `ioctl` de `uinput`, con los números y los buffers de `uinput.h`.
#![allow(unsafe_code)]

#[cfg(unix)]
use std::fs::{File, OpenOptions};
#[cfg(unix)]
use std::io::Write;
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
use std::sync::{Mutex, OnceLock};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use twinpad_core::game::{GameMsg, KeyboardAction};

#[cfg(unix)]
const DEVICE_PATH: &str = "/dev/uinput";
#[cfg(unix)]
const DEVICE_NAME: &str = "Twinpad PC keyboard";

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const SYN_REPORT: u16 = 0x00;
#[cfg(unix)]
const BUS_USB: u16 = 0x03;

const KEY_ESC: u16 = 1;
const KEY_BACKSPACE: u16 = 14;
const KEY_ENTER: u16 = 28;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_RIGHTALT: u16 = 100;

// `uinput.h` de linux: _IOW('U', n, int) y _IO('U', n).
#[cfg(unix)]
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
#[cfg(unix)]
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;
#[cfg(unix)]
const UI_DEV_SETUP: libc::c_ulong = 0x405C_5503;
#[cfg(unix)]
const UI_DEV_CREATE: libc::c_ulong = 0x0000_5501;

/// Una pulsación completa: tecla base más los modificadores que la acompañan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stroke {
    code: u16,
    shift: bool,
    altgr: bool,
}

/// Pulsación sin modificadores.
fn stroke(code: u16) -> Stroke {
    Stroke {
        code,
        shift: false,
        altgr: false,
    }
}

/// Teclas ASCII de `us`: (code, ¿Shift?), sin AltGr.
const ASCII_KEYS: &[(char, u16, bool)] = &[
    ('1', 2, false),
    ('!', 2, true),
    ('2', 3, false),
    ('@', 3, true),
    ('3', 4, false),
    ('#', 4, true),
    ('4', 5, false),
    ('$', 5, true),
    ('5', 6, false),
    ('%', 6, true),
    ('6', 7, false),
    ('^', 7, true),
    ('7', 8, false),
    ('&', 8, true),
    ('8', 9, false),
    ('*', 9, true),
    ('9', 10, false),
    ('(', 10, true),
    ('0', 11, false),
    (')', 11, true),
    ('-', 12, false),
    ('_', 12, true),
    ('=', 13, false),
    ('+', 13, true),
    ('[', 26, false),
    ('{', 26, true),
    (']', 27, false),
    ('}', 27, true),
    (';', 39, false),
    (':', 39, true),
    ('\'', 40, false),
    ('"', 40, true),
    ('`', 41, false),
    ('~', 41, true),
    ('\\', 43, false),
    ('|', 43, true),
    (',', 51, false),
    ('<', 51, true),
    ('.', 52, false),
    ('>', 52, true),
    ('/', 53, false),
    ('?', 53, true),
    (' ', 57, false),
];

/// Acentos directos de `us+altgr-intl`: (carácter, code de la tecla base).
const ALTGR_KEYS: &[(char, u16)] = &[
    ('á', 30),
    ('é', 18),
    ('í', 23),
    ('ó', 24),
    ('ú', 22),
    ('ñ', 49),
    ('ü', 21),
];

/// Combinación de un carácter; `None` = no hay forma segura de escribirlo.
fn strokes(c: char) -> Option<Vec<Stroke>> {
    // Minúscula Unicode: 'Á' usa la tecla de 'á' con Shift (el ASCII no basta).
    let lower = c.to_lowercase().next().unwrap_or(c);
    let shift = c.is_uppercase();
    if let Some(&(_, code, shifted)) = ASCII_KEYS.iter().find(|(key, _, _)| *key == lower) {
        return Some(vec![Stroke {
            code,
            shift: shifted || shift,
            altgr: false,
        }]);
    }
    let letter = match lower {
        'a' => 30,
        'b' => 48,
        'c' => 46,
        'd' => 32,
        'e' => 18,
        'f' => 33,
        'g' => 34,
        'h' => 35,
        'i' => 23,
        'j' => 36,
        'k' => 37,
        'l' => 38,
        'm' => 50,
        'n' => 49,
        'o' => 24,
        'p' => 25,
        'q' => 16,
        'r' => 19,
        's' => 31,
        't' => 20,
        'u' => 22,
        'v' => 47,
        'w' => 17,
        'x' => 45,
        'y' => 21,
        'z' => 44,
        _ => {
            return ALTGR_KEYS
                .iter()
                .find(|(key, _)| *key == lower)
                .map(|&(_, code)| {
                    vec![Stroke {
                        code,
                        shift,
                        altgr: true,
                    }]
                });
        }
    };
    Some(vec![Stroke {
        code: letter,
        shift,
        altgr: false,
    }])
}

/// Diferencia entre el texto ya escrito y el nuevo: (borrados, sufijo nuevo).
fn diff(typed: &str, next: &str) -> (usize, usize) {
    let prefix = typed
        .chars()
        .zip(next.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let typed_len = typed.chars().count();
    let byte_offset = next
        .char_indices()
        .nth(prefix)
        .map_or(next.len(), |(i, _)| i);
    (typed_len - prefix, byte_offset)
}

/// Teclado virtual vivo; `None` si `/dev/uinput` no es accesible.
struct Keyboard {
    #[cfg(unix)]
    device: Option<File>,
    #[cfg(not(unix))]
    device: Option<()>,
    /// Texto que ya se escribió en la PC (base de la diferencia).
    typed: String,
}

impl Keyboard {
    fn new() -> Self {
        Self {
            device: open_device(),
            typed: String::new(),
        }
    }

    #[cfg(unix)]
    fn emit(&mut self, event_type: u16, code: u16, value: i32) {
        let Some(device) = self.device.as_mut() else {
            return;
        };
        let mut buffer = [0u8; INPUT_EVENT_BYTES];
        // Los 16 primeros bytes son el `timeval`: el kernel lo rellena.
        buffer[16..18].copy_from_slice(&event_type.to_ne_bytes());
        buffer[18..20].copy_from_slice(&code.to_ne_bytes());
        buffer[20..24].copy_from_slice(&value.to_ne_bytes());
        let _ = device.write_all(&buffer);
    }

    /// En Windows no hay teclado virtual `uinput`: el texto se descarta.
    #[cfg(not(unix))]
    fn emit(&mut self, _event_type: u16, _code: u16, _value: i32) {}

    fn tap(&mut self, key: Stroke) {
        if key.altgr {
            self.emit(EV_KEY, KEY_RIGHTALT, 1);
        }
        if key.shift {
            self.emit(EV_KEY, KEY_LEFTSHIFT, 1);
        }
        self.emit(EV_KEY, key.code, 1);
        self.emit(EV_KEY, key.code, 0);
        if key.shift {
            self.emit(EV_KEY, KEY_LEFTSHIFT, 0);
        }
        if key.altgr {
            self.emit(EV_KEY, KEY_RIGHTALT, 0);
        }
        self.emit(EV_SYN, SYN_REPORT, 0);
    }

    fn tap_code(&mut self, code: u16) {
        self.tap(stroke(code));
    }

    /// Lleva la PC del texto [Keyboard::typed] al nuevo con borrados + tecleo.
    fn retype(&mut self, next: &str) {
        let (deletes, offset) = diff(&self.typed, next);
        for _ in 0..deletes {
            self.tap_code(KEY_BACKSPACE);
        }
        for c in next[offset..].chars() {
            match strokes(c) {
                Some(keys) => keys.into_iter().for_each(|key| self.tap(key)),
                // Carácter sin tecla segura: se omite y se avisa una vez.
                None => warn_unsupported(c),
            }
        }
        self.typed = next.to_string();
    }

    fn apply(&mut self, action: KeyboardAction, text: &str) {
        match action {
            KeyboardAction::Update => self.retype(text),
            // «Aceptar» equivale a pulsar Enter en la PC y «Cancelar» a Esc.
            KeyboardAction::Confirm => self.tap_code(KEY_ENTER),
            KeyboardAction::Cancel => self.tap_code(KEY_ESC),
        }
    }
}

/// Aviso único por carácter no representable (no ensucia el log por pulsación).
fn warn_unsupported(c: char) {
    static WARNED: OnceLock<Mutex<Vec<char>>> = OnceLock::new();
    let warned = WARNED.get_or_init(|| Mutex::new(Vec::new()));
    let Ok(mut warned) = warned.lock() else {
        return;
    };
    if warned.contains(&c) {
        return;
    }
    warned.push(c);
    println!("Teclado de la PC: '{c}' no tiene tecla en us+altgr-intl; se omite.");
}

/// Estado del teclado (una PC, un teclado virtual por proceso).
fn keyboard() -> &'static Mutex<Keyboard> {
    static KEYBOARD: OnceLock<Mutex<Keyboard>> = OnceLock::new();
    KEYBOARD.get_or_init(|| Mutex::new(Keyboard::new()))
}

/// Aplica una línea `keyboard_input` del teléfono al teclado de la PC.
///
/// `true` si la línea era un `keyboard_input` válido (haya o no dispositivo:
/// sin `/dev/uinput` la sesión sigue y el texto se descarta).
pub fn apply_line(line: &str) -> bool {
    let Ok(GameMsg::KeyboardInput { action, text }) = GameMsg::decode(line) else {
        return false;
    };
    let decoded = URL_SAFE_NO_PAD.decode(&text).unwrap_or_default();
    let decoded = String::from_utf8(decoded).unwrap_or_default();
    let Ok(mut keyboard) = keyboard().lock() else {
        return false;
    };
    if keyboard.device.is_none() {
        println!("{}", unavailable_message());
        keyboard.device = open_device();
        if keyboard.device.is_none() {
            return true;
        }
    }
    keyboard.apply(action, &decoded);
    true
}

fn unavailable_message() -> &'static str {
    #[cfg(unix)]
    {
        "Teclado de la PC: /dev/uinput no es accesible; el texto se descarta."
    }
    #[cfg(not(unix))]
    {
        "Teclado de la PC: no disponible en Windows; el texto se descarta."
    }
}

/// Bytes de `struct input_event` en x86_64 (timeval 16 B + tipo 2 + código 2
/// + valor 4).
#[cfg(unix)]
const INPUT_EVENT_BYTES: usize = 24;

/// Bytes de `struct uinput_setup` (input_id 8 B + nombre 80 B + u32).
#[cfg(unix)]
const UINPUT_SETUP_BYTES: usize = 92;

/// Crea el teclado virtual; `None` si el dispositivo no se puede abrir.
///
/// Módulo FFI (ENG §13.7): `unsafe` limitado a `ioctl` y a la escritura del
/// `struct input_event` de arriba.
#[cfg(unix)]
fn open_device() -> Option<File> {
    let device = OpenOptions::new().write(true).open(DEVICE_PATH).ok()?;
    let fd = device.as_raw_fd();
    let mut codes: Vec<u16> = vec![
        KEY_ESC,
        KEY_BACKSPACE,
        KEY_ENTER,
        KEY_LEFTSHIFT,
        KEY_RIGHTALT,
    ];
    codes.extend(ASCII_KEYS.iter().map(|(_, code, _)| *code));
    codes.extend(ALTGR_KEYS.iter().map(|(_, code)| *code));
    codes.extend(16..=56);
    // SAFETY: `fd` es un descriptor abierto de /dev/uinput y cada `ioctl` usa
    // el número y el argumento que documenta `uinput.h`; los buffers de setup
    // viven hasta la llamada.
    unsafe {
        ioctl(fd, UI_SET_EVBIT, EV_KEY as libc::c_int)?;
        ioctl(fd, UI_SET_EVBIT, EV_SYN as libc::c_int)?;
        for code in codes {
            ioctl(fd, UI_SET_KEYBIT, libc::c_int::from(code))?;
        }
        let mut setup = [0u8; UINPUT_SETUP_BYTES];
        setup[0..2].copy_from_slice(&BUS_USB.to_ne_bytes());
        setup[2..4].copy_from_slice(&0x1209u16.to_ne_bytes());
        setup[4..6].copy_from_slice(&0x0001u16.to_ne_bytes());
        setup[6..8].copy_from_slice(&1u16.to_ne_bytes());
        let name = DEVICE_NAME.as_bytes();
        setup[8..8 + name.len()].copy_from_slice(name);
        ioctl(fd, UI_DEV_SETUP, setup.as_ptr())?;
        ioctl(fd, UI_DEV_CREATE, 0i32)?;
    }
    Some(device)
}

#[cfg(not(unix))]
fn open_device() -> Option<()> {
    None
}

/// `ioctl` con el número y el argumento crudos; `None` si el kernel lo rechaza.
///
/// # Safety
/// `request` debe ser un `ioctl` válido para `fd` y `argument` el valor que
/// ese `ioctl` espera (entero o puntero a un buffer vivo).
#[cfg(unix)]
unsafe fn ioctl(
    fd: libc::c_int,
    request: libc::c_ulong,
    argument: impl IoctlArg,
) -> Option<libc::c_int> {
    // SAFETY: delegado en el contrato de esta función.
    let result = unsafe { argument.call(fd, request) };
    if result < 0 { None } else { Some(result) }
}

/// Argumento de un `ioctl` (entero o puntero).
#[cfg(unix)]
trait IoctlArg {
    /// # Safety
    /// Ver [`ioctl`].
    unsafe fn call(self, fd: libc::c_int, request: libc::c_ulong) -> libc::c_int;
}

#[cfg(unix)]
impl IoctlArg for libc::c_int {
    unsafe fn call(self, fd: libc::c_int, request: libc::c_ulong) -> libc::c_int {
        // SAFETY: contrato del llamador.
        unsafe { libc::ioctl(fd, request, self) }
    }
}

#[cfg(unix)]
impl IoctlArg for *const u8 {
    unsafe fn call(self, fd: libc::c_int, request: libc::c_ulong) -> libc::c_int {
        // SAFETY: contrato del llamador.
        unsafe { libc::ioctl(fd, request, self) }
    }
}

#[cfg(test)]
mod tests {
    // ENG §6: los tests pueden relajar el veto de `unwrap`.
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn ascii_letters_and_digits_use_us_codes_without_modifiers() {
        assert_eq!(
            vec![Stroke {
                code: 30,
                shift: false,
                altgr: false
            }],
            strokes('a').unwrap()
        );
        assert_eq!(30, strokes('A').unwrap()[0].code);
        assert!(strokes('A').unwrap()[0].shift);
        assert_eq!(11, strokes('0').unwrap()[0].code);
        assert_eq!(57, strokes(' ').unwrap()[0].code);
    }

    #[test]
    fn shifted_symbols_add_shift_to_the_same_key() {
        let bang = strokes('!').unwrap()[0];
        assert_eq!((2, true, false), (bang.code, bang.shift, bang.altgr));
        let question = strokes('?').unwrap()[0];
        assert_eq!((53, true), (question.code, question.shift));
    }

    #[test]
    fn accents_use_altgr_on_the_base_letter() {
        let enye = strokes('ñ').unwrap()[0];
        assert_eq!((49, false, true), (enye.code, enye.shift, enye.altgr));
        let upper = strokes('Á').unwrap()[0];
        assert_eq!((30, true, true), (upper.code, upper.shift, upper.altgr));
    }

    #[test]
    fn characters_without_a_safe_key_are_rejected() {
        assert!(strokes('€').is_none());
        assert!(strokes('漢').is_none());
    }

    #[test]
    fn diff_reuses_the_common_prefix_and_deletes_the_rest() {
        // Añadir al final: sin borrados, se teclea el sufijo.
        let (deletes, offset) = diff("hola", "hola mundo");
        assert_eq!(0, deletes);
        assert_eq!(" mundo", &"hola mundo"[offset..]);
        // Borrar: dos borrados y nada que teclear.
        let (deletes, offset) = diff("hola", "hol");
        assert_eq!(1, deletes);
        assert_eq!("", &"hol"[offset..]);
        // Cambiar el final: se borra desde el primer carácter distinto.
        let (deletes, offset) = diff("abc", "abz");
        assert_eq!(1, deletes);
        assert_eq!("z", &"abz"[offset..]);
        // Texto vacío: se borra todo lo escrito.
        let (deletes, offset) = diff("abc", "");
        assert_eq!(3, deletes);
        assert_eq!("", &""[offset..]);
    }

    /// Crea el teclado virtual de verdad cuando el kernel lo permite; sin
    /// `/dev/uinput` accesible la prueba no exige nada (otra máquina).
    #[cfg(unix)]
    #[test]
    fn the_virtual_keyboard_is_created_when_uinput_is_available() {
        if OpenOptions::new().write(true).open(DEVICE_PATH).is_err() {
            return;
        }
        // `Keyboard::new` crea el dispositivo; al soltarlo el kernel lo borra.
        let created = Keyboard::new().device.is_some();
        assert!(created, "el kernel no creó el teclado virtual");
    }

    #[test]
    fn an_invalid_line_is_not_applied() {
        assert!(!apply_line("{\"type\":\"input_report\",\"seq\":1}"));
        assert!(apply_line(
            "{\"type\":\"keyboard_input\",\"action\":\"update\",\"text\":\"\"}"
        ));
    }

    #[cfg(not(unix))]
    #[test]
    fn windows_keyboard_stub_discards_without_panicking() {
        // TEST-0330 — CR-223/SPEC-006 §4/R21: en Windows no hay /dev/uinput;
        // la línea válida se acepta (la sesión sigue) y el texto se descarta.
        assert_eq!(
            "Teclado de la PC: no disponible en Windows; el texto se descarta.",
            unavailable_message()
        );
        assert!(apply_line(
            "{\"type\":\"keyboard_input\",\"action\":\"update\",\"text\":\"aG9sYQ\"}"
        ));
        assert!(Keyboard::new().device.is_none());
    }
}
