//! Bandeja nativa de Windows del Servidor PC (SPEC-010 W1/W3/W4/W7/W12,
//! CR-221).
//!
//! Icono de la bandeja del sistema creado con `tray-icon` sobre
//! `Shell_NotifyIcon` y su menú contextual (`muda`). En Windows el icono exige
//! un bucle de mensajes Win32 EN EL MISMO HILO que lo crea; el caller
//! (`main.rs`) ya dedica un hilo a la bandeja, así que `spawn_tray` lo ocupa
//! hasta que el proceso termina. Las acciones son las mismas de W1: abrir la
//! interfaz de gestión (W3), alternar el autoarranque (W5, valor `Run` del
//! Registro desde CR-224), alternar el mando virtual (W10, DualSense de
//! VIIPER desde CR-228) y detener el servidor (W4). El fallo de cualquiera
//! de las dos acciones es fail-soft (E5/E9): se registra y el server sigue.

// Excepción declarada de ENG §4/§13: este módulo es la frontera FFI de la
// bandeja Win32 (bucle de mensajes de `tray-icon`), aprobada por CR-221.
#![allow(unsafe_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Ítem del menú «Abrir interfaz de gestión» (W3).
const MENU_OPEN: &str = "open";
/// Ítem «Iniciar al arrancar el equipo» (W5, valor `Run` del Registro).
const MENU_AUTOSTART: &str = "autostart";
/// Ítem «Mando virtual (DualSense)» (W10, DualSense vía VIIPER).
const MENU_VIRTUAL_PAD: &str = "virtual-pad";
/// Ítem del menú «Detener servidor» (W4).
const MENU_STOP: &str = "stop";

/// Acciones compartidas del tray con `webui` y `autostart` (DES-005 §4).
#[derive(Clone)]
pub struct TrayActions {
    /// Puerto HTTP local de la página (W3: abrir interfaz).
    pub webui_port: u16,
    /// Flag compartido de parada (W4).
    pub shutdown: Arc<AtomicBool>,
    /// Mando virtual del servidor (W10, CR-114): DualSense por VIIPER en Windows.
    pub virtual_pad: Arc<crate::virtual_pad::VirtualPadManager>,
    /// CR-130: aviso a las sesiones Android tras una transición efectiva.
    pub on_virtual_pad_changed: Arc<dyn Fn(bool) + Send + Sync>,
}

/// W3: abre la página local en el navegador del sistema. `cmd /C start ""`
/// deja que Windows elija el navegador predeterminado; el lanzador puede
/// tardar en volver (navegador ya abierto), así que corre en su propio hilo.
pub fn open_app_window(port: u16) {
    let url = format!("http://127.0.0.1:{port}/");
    std::thread::spawn(move || {
        let status = std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .status();
        match status {
            Ok(_) => println!("Twinpad: interfaz local abierta en {url} (W3)."),
            Err(error) => {
                eprintln!("Twinpad: sin navegador para {url} ({error}); ábrela a mano (E4).")
            }
        }
    });
}

/// Spawn de la bandeja (W7/E4 fail-soft): crea el icono en ESTE hilo y
/// bombea los mensajes Win32 hasta que el proceso termina. Un fallo de
/// creación devuelve el error y el servidor sigue por stdout + página HTTP.
pub fn spawn_tray(actions: TrayActions) -> Result<(), String> {
    // El icono y su menú viven en este hilo mientras corre el bucle.
    let icon = build_tray()?;
    // El handler del menú se ejecuta desde `DispatchMessageW`, en este hilo.
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        handle_menu_event(&event, &actions);
    })));
    println!("Twinpad: bandeja de Windows activa (CR-221, SPEC-010 W12).");
    run_message_loop();
    drop(icon);
    Ok(())
}

/// Crea el icono (marca compartida, `brand_icon`) y el menú contextual.
fn build_tray() -> Result<TrayIcon, String> {
    let (width, height, rgba) = crate::brand_icon::rgba();
    let icon = Icon::from_rgba(rgba, width, height)
        .map_err(|error| format!("icono de bandeja no válido: {error}"))?;
    TrayIconBuilder::new()
        .with_menu(Box::new(build_menu()?))
        .with_tooltip("Twinpad Servidor PC — activo")
        .with_icon(icon)
        .build()
        .map_err(|error| format!("sin bandeja nativa de Windows: {error}"))
}

/// Menú con el mismo repertorio de W1; autoarranque (W5) y mando virtual
/// (W10) están habilitados con backend Windows desde CR-224.
fn build_menu() -> Result<Menu, String> {
    let menu = Menu::new();
    let open = MenuItem::with_id(MENU_OPEN, "Abrir interfaz de gestión", true, None);
    let autostart = MenuItem::with_id(MENU_AUTOSTART, "Iniciar al arrancar el equipo", true, None);
    let virtual_pad = MenuItem::with_id(MENU_VIRTUAL_PAD, "Mando virtual (DualSense)", true, None);
    let stop = MenuItem::with_id(MENU_STOP, "Detener servidor", true, None);
    menu.append_items(&[
        &open,
        &PredefinedMenuItem::separator(),
        &autostart,
        &virtual_pad,
        &PredefinedMenuItem::separator(),
        &stop,
    ])
    .map_err(|error| format!("menú de bandeja no válido: {error}"))?;
    Ok(menu)
}

/// Aplica la acción del ítem pulsado (W3/W4/W5/W10).
fn handle_menu_event(event: &MenuEvent, actions: &TrayActions) {
    match event.id().as_ref() {
        MENU_OPEN => open_app_window(actions.webui_port),
        MENU_STOP => {
            println!("Twinpad: parada solicitada desde la bandeja de Windows (CR-221, W4).");
            actions.shutdown.store(true, Ordering::Release);
        }
        MENU_AUTOSTART => {
            let installed = crate::autostart::is_installed();
            let result = if installed {
                crate::autostart::remove().map(|_| ())
            } else {
                crate::autostart::install()
            };
            match result {
                Ok(()) => println!(
                    "Twinpad: autoarranque {} (CR-224, SPEC-010 W5).",
                    if installed { "desactivado" } else { "activado" }
                ),
                Err(error) => {
                    eprintln!("Twinpad: no se pudo cambiar el autoarranque: {error} (E5).")
                }
            }
        }
        MENU_VIRTUAL_PAD => {
            let enabled = !actions.virtual_pad.enabled();
            match actions.virtual_pad.set_enabled(enabled) {
                Ok(()) => {
                    (actions.on_virtual_pad_changed)(enabled);
                    println!(
                        "Twinpad: mando virtual {} (CR-224, SPEC-010 W10).",
                        if enabled { "activado" } else { "desactivado" }
                    );
                }
                Err(error) => {
                    eprintln!("Twinpad: no se pudo activar el mando virtual: {error} (E9).")
                }
            }
        }
        _ => (),
    }
}

/// Bombea los mensajes Win32 del hilo (la ventana oculta del icono recibe
/// ahí sus clics de menú). `tray-icon` documenta que en Windows el icono
/// requiere un bucle de mensajes en el hilo que lo crea;
/// `GetMessageW` con `HWND` nulo toma los mensajes del hilo y
/// `DispatchMessageW` los entrega a su ventana, incluido el menú.
fn run_message_loop() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, MSG, TranslateMessage,
    };
    // SAFETY: `MSG` es una estructura Win32 de campos escalares sin
    // invariantes de inicialización documentados; la API la rellena.
    let mut message: MSG = unsafe { std::mem::zeroed() };
    loop {
        // SAFETY: `HWND` nulo pide los mensajes del hilo actual, que es
        // donde vive la ventana oculta del icono; `message` es válido.
        let result = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
        if result <= 0 {
            break;
        }
        // SAFETY: `message` es un mensaje válido devuelto por `GetMessageW`.
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
