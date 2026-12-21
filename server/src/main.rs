//! Servidor PC — adaptador ejecutable (REQ-001, REQ-002; DES-001 §12).
//!
//! Listener TCP en la LAN con el registro de tokens (R2/R3/R6/R7) y el
//! Handshake de SPEC-001 sobre TCP real. Muestra el QR vigente como URI en
//! stdout y lo regenera automáticamente al expirar (R7). La renderización
//! gráfica del QR y la persistencia cifrada de sesiones (ARCH §5) son
//! iteraciones posteriores.
//!
//! DES-001 §11: la entropía criptográfica y el reloj del host se inyectan
//! aquí; el resto del programa sigue siendo determinista y testeable.

use std::net::{TcpListener, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use twinpad_server::session::{SessionDeps, SessionOutcome, run_control_session};
use twinpad_server::tokens::{Clock, RandomBytes, TokenStore};

/// Puerto TCP del servidor (REQ-001; dentro del rango 1024–65535 de §4.1).
const DEFAULT_PORT: u16 = 8420;

/// Puerto IPC del SDK (SPEC-006/ADR-008): los juegos con SDK anuncian aquí.
const DEFAULT_IPC_PORT: u16 = 8421;
/// IPC PCM dedicado del SDK (CR-003/SPEC-006).
const DEFAULT_AUDIO_IPC_PORT: u16 = 8422;
/// Puerto local para que Cemu consulte el QR vigente (CR-007).
const DEFAULT_QR_IPC_PORT: u16 = 8423;
const QR_IPC_RESPONSE_LIMIT: usize = 16 * 1024;

/// Fuentes reales de entropía y reloj (ENG §5 P11: los efectos viven aquí).
struct OsRandomBytes;
impl RandomBytes for OsRandomBytes {
    fn fill(&self, buf: &mut [u8]) {
        getrandom::fill(buf).unwrap_or_else(|e| os_entropy_unavailable(&e));
    }
}

struct SystemClock;
impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
}

/// Sin entropía del SO no hay tokens seguros: el servidor no puede arrancar.
fn os_entropy_unavailable(e: &getrandom::Error) -> ! {
    eprintln!("Twinpad: entropía del SO no disponible ({e}); abortando.");
    std::process::exit(1);
}

/// CR-130: difunde el estado del mando virtual a las sesiones ya vinculadas;
/// una sesión nueva lo recibe al registrarse (SPEC-001 §7, SPEC-004 §8.4).
fn notify_virtual_pad_state(sessions: &twinpad_server::registry::SessionRegistry, on: bool) {
    if let Ok(line) = (twinpad_core::game::GameMsg::VirtualPadState { on }).encode() {
        sessions.broadcast_line(&line);
    }
}

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    // CR-230 (SPEC-010 W11): `install-viiper.ps1` eleva este ejecutable
    // para que UAC muestre el nombre y el editor de Twinpad (Kanin).
    #[cfg(windows)]
    if let Some(request) = twinpad_server::elevation::parse_install_request(&raw_args) {
        match request.and_then(|request| twinpad_server::elevation::run_install(&request)) {
            Ok(()) => std::process::exit(0),
            Err(error) => {
                eprintln!("Twinpad: {error}");
                std::process::exit(1);
            }
        }
    }
    let port: u16 = raw_args
        .first()
        .and_then(|a| a.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    // CR-061 (SPEC-010): puerto local de la página de gestión (solo
    // loopback, E-SPEC 8430; distinto de sesión/IPC 8420–8426).
    let webui_port: u16 = raw_args
        .get(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or(twinpad_server::webui::PORT);

    let Ok(listener) = TcpListener::bind(("0.0.0.0", port)) else {
        // Ya hay un servidor en marcha (p. ej. al volver a abrir el AppImage):
        // solo se abre su interfaz local y este proceso termina sin error.
        if webui_responds(webui_port) {
            twinpad_server::tray::open_app_window(webui_port);
            std::process::exit(0);
        }
        eprintln!("Twinpad: no se pudo abrir el puerto {port}; ¿está en uso?");
        std::process::exit(1);
    };
    let addr = local_addr_for_qr();
    // CR-057 (SPEC-009): anunciador mDNS `_twinpad._tcp.local.` mientras el
    // socket de control escucha; permite re-resolver tras renovación DHCP sin
    // re-escanear. Si mDNS no opera, el pairing por IP literal sigue intacto.
    if let Ok(ip) = addr.parse::<std::net::IpAddr>() {
        twinpad_server::mdns::spawn_announcer(port, ip);
    }
    // CR-144 (SPEC-012): publica el canal de sesión por Bluetooth; solo si el
    // perfil SPP quedó registrado el QR lleva `b` (best-effort, BT-1).
    // CR-146: el canal BT transporta solo la sesión (control e inputs); no hay
    // túnel de medios que enlazar.
    let bt_addr = twinpad_server::bt_channel::publish(port);
    let store = Arc::new(
        TokenStore::new(OsRandomBytes, SystemClock, addr.clone(), port).with_bt_addr(bt_addr),
    );
    let game_registry = Arc::new(twinpad_server::games::GameRegistry::new());
    match bind_qr_ipc_listener(DEFAULT_QR_IPC_PORT) {
        Ok(listener) => {
            let qr_store = Arc::clone(&store);
            let qr_games = Arc::clone(&game_registry);
            std::thread::spawn(move || run_qr_ipc_listener(listener, qr_store, qr_games));
        }
        Err(error) => eprintln!("Twinpad: interfaz local del QR no disponible: {error}"),
    }
    // CR-094: dispositivos emparejados persistidos en la carpeta de datos (CR-093).
    let data_dir = twinpad_server::data_dir::current_dir();
    if let Ok(dir) = &data_dir {
        // La ruta del binario se publica para que el plugin de Decky pueda
        // arrancarlo aunque no lo encuentre en `PATH` (en Game Mode no hereda
        // `$APPIMAGE`). Falla en silencio: sin fichero, el plugin busca igual.
        if let Some(exe) = twinpad_server::data_dir::running_executable() {
            if let Err(error) = twinpad_server::data_dir::publish_server_path(dir, &exe) {
                eprintln!("Twinpad: no se pudo publicar la ruta del binario: {error}");
            }
        }
    }
    let registry = Arc::new(match data_dir {
        Ok(dir) => twinpad_server::registry::SessionRegistry::with_device_store(&dir),
        Err(error) => {
            eprintln!("Twinpad: sin carpeta de datos; los dispositivos no se recordarán: {error}");
            twinpad_server::registry::SessionRegistry::new()
        }
    });

    // CR-056 (SPEC-001 §8.2): barre las ligaduras retenidas; la vencida se
    // destruye (exigirá re-scan de QR). Tick de 1 s, sin sondeo activo en
    // el camino caliente de la sesión.
    {
        let sweeper = Arc::clone(&registry);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let expired = sweeper.sweep_retained(SystemClock.now_ms());
                if expired > 0 {
                    println!(
                        "Retención expirada: {expired} fijadura(s) destruida(s); exige QR nuevo."
                    );
                }
            }
        });
    }
    let media_hub = Arc::new(twinpad_server::media::MediaHub::default());
    let input_owner = Arc::new(std::sync::Mutex::new(None::<twinpad_core::SessionId>));
    // CR-174: reparto estable de jugadores por juego para `multigamepad:false`.
    let player_roster = Arc::new(twinpad_server::players::PlayerRoster::new());
    // CR-113/CR-114 (SPEC-004 §8.4, SPEC-010 W10): mando virtual DualSense
    // opcional por /dev/uhid, gobernable desde la página local.
    let virtual_pad = twinpad_server::virtual_pad::VirtualPadManager::from_environment();
    // CR-131: el rumble que el host escribe al DualSense virtual viaja por la
    // sesión autenticada al teléfono que posee los inputs. No se difunde a
    // otras sesiones ni se mezcla con el `rumble` de Cemu (SPEC-006 §4).
    {
        let sessions = Arc::clone(&registry);
        let owner = Arc::clone(&input_owner);
        virtual_pad.set_rumble_listener(Arc::new(move |strong, weak| {
            let Some(session_id) = owner.lock().ok().and_then(|guard| *guard) else {
                return;
            };
            if let Ok(line) = (twinpad_core::game::GameMsg::RumbleMotors { strong, weak }).encode()
            {
                sessions.send_line(&session_id, &line);
            }
        }));
    }

    // SPEC-006/ADR-008: listener IPC para juegos con SDK. Si el puerto está
    // en uso, el server sigue (pairing/video/inputs) pero sin detección.
    let ipc_port: u16 = raw_args
        .get(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(DEFAULT_IPC_PORT);
    match TcpListener::bind(("127.0.0.1", ipc_port)) {
        Ok(ipc_listener) => {
            let sessions = Arc::clone(&registry);
            let games = Arc::clone(&game_registry);
            let publish = Arc::new(move |list: &[twinpad_core::game::GameInfo]| {
                if let Ok(line) = (twinpad_core::game::GameMsg::GamesAvailable {
                    games: list.to_vec(),
                })
                .encode()
                {
                    sessions.broadcast_line(&line);
                }
            });
            let media_hub_for_ipc = Arc::clone(&media_hub);
            std::thread::spawn(move || {
                println!("Detección de juegos SDK activa en 127.0.0.1:{ipc_port} (SPEC-006).");
                twinpad_server::games::run_ipc_listener_with_media(
                    ipc_listener,
                    games,
                    publish,
                    Some(media_hub_for_ipc),
                );
            });
        }
        Err(_) => {
            eprintln!(
                "Twinpad: puerto IPC {ipc_port} en uso; detección de juegos SDK desactivada."
            );
        }
    }

    // CR-054: canal media binario del Plugin (H.264 sin base64+JSON).
    match TcpListener::bind(("127.0.0.1", twinpad_core::game_media::MEDIA_IPC_PORT)) {
        Ok(media_ipc_listener) => {
            let games = Arc::clone(&game_registry);
            let hub = Arc::clone(&media_hub);
            std::thread::spawn(move || {
                println!(
                    "Canal media binario del SDK activo en 127.0.0.1:{} (CR-054).",
                    twinpad_core::game_media::MEDIA_IPC_PORT
                );
                twinpad_server::game_media::run_media_ipc_listener(
                    media_ipc_listener,
                    games,
                    Some(hub),
                );
            });
        }
        Err(_) => eprintln!(
            "Twinpad: puerto media SDK {} en uso; canal binario desactivado (queda NDJSON).",
            twinpad_core::game_media::MEDIA_IPC_PORT
        ),
    }

    match TcpListener::bind(("127.0.0.1", DEFAULT_AUDIO_IPC_PORT)) {
        Ok(audio_listener) => {
            let games = Arc::clone(&game_registry);
            std::thread::spawn(move || {
                println!("IPC de audio SDK activo en 127.0.0.1:{DEFAULT_AUDIO_IPC_PORT} (CR-003).");
                twinpad_server::games::run_audio_ipc_listener(audio_listener, games);
            });
        }
        Err(_) => eprintln!(
            "Twinpad: puerto IPC de audio {DEFAULT_AUDIO_IPC_PORT} en uso; PCM SDK desactivado."
        ),
    }

    // CR-058 (SPEC-003 §4.3): configuración vigente del encoder del plugin
    // (un solo encoder compartido; la app la actualiza desde el drawer por
    // sesión). Global para que la escalera R10 lea siempre lo vigente.
    let plugin_video_config = Arc::new(std::sync::Mutex::new(
        twinpad_server::video::VideoConfig::from_env(),
    ));

    match TcpListener::bind(("0.0.0.0", twinpad_server::media::MEDIA_PORT)) {
        Ok(media_listener) => {
            let media_registry = Arc::clone(&registry);
            let session_registry = Arc::clone(&registry);
            let keys: Arc<twinpad_server::media::MediaCredentialLookup> =
                Arc::new(move |session_id| media_registry.media_credential(session_id));
            let media_registry_for_lookup = Arc::clone(&registry);
            let hub = Arc::clone(&media_hub);
            let selected: Arc<twinpad_server::media::SelectedGameLookup> =
                Arc::new(move |session_id| session_registry.selected_game(session_id));
            let media_game: Arc<twinpad_server::media::MediaGameLookup> =
                Arc::new(move |session_id| media_registry_for_lookup.media_game(session_id));
            // CR-051 (SPEC-003 §8.2): cada cliente media recién autenticado
            // obliga IDR al plugin; sin plugin vivo la solicitud no hace nada.
            let games_for_media = Arc::clone(&game_registry);
            let on_media_joined: Arc<twinpad_server::media::MediaJoinedHook> =
                Arc::new(move || games_for_media.send_video_force_idr_to_supported());
            // CR-058 (SPEC-003 §4.3): ámbito global de la escalera R10.
            let plugin_cfg_for_ladder = Arc::clone(&plugin_video_config);
            let plugin_cfg_for_scope = Arc::clone(&plugin_video_config);
            let games_for_ladder = Arc::clone(&game_registry);
            let on_bitrate_apply: Arc<twinpad_server::media::MediaBitrateApply> =
                Arc::new(move |effective_kbps: u32| {
                    let Ok(cfg_slot) = plugin_cfg_for_ladder.lock() else {
                        return false;
                    };
                    // R10: mismo mecanismo que CR-027/CR-030 (video_config
                    // del plugin) + gancho post-handshake de CR-051 (IDR).
                    let sent = games_for_ladder.send_video_config_to_supported(
                        cfg_slot.width,
                        cfg_slot.height,
                        effective_kbps,
                    );
                    let idr_requested = games_for_ladder.send_video_force_idr_to_supported();
                    if sent && idr_requested {
                        println!(
                            "CR-058: congestión media — encoder a {effective_kbps} kbps con IDR."
                        );
                    }
                    sent && idr_requested
                });
            let congestion: Arc<twinpad_server::media::CongestionScope> =
                Arc::new(twinpad_server::media::CongestionScope::new(
                    Box::new(|| SystemClock.now_ms()),
                    Box::new(move || {
                        plugin_cfg_for_scope
                            .lock()
                            .map(|cfg| cfg.bitrate_kbps)
                            .unwrap_or(0)
                    }),
                    Arc::clone(&on_bitrate_apply),
                ));
            // CR-062 (SPEC-003 §4.4): registro de canales UDP; el handshake
            // TCP §4.2 válido devuelve la propiedad del relay a TCP.
            let udp_registry = Arc::new(twinpad_server::media_udp::UdpChannelRegistry::new());
            let udp_registry_for_tcp = Arc::clone(&udp_registry);
            let tcp_media_joined: Arc<twinpad_server::media::TcpMediaJoined> =
                Arc::new(move |session_id| udp_registry_for_tcp.bump_tcp_owner(session_id));
            // Dependencias compartidas por los canales TCP §4.2 y UDP §4.4.
            let selected_udp = Arc::clone(&selected);
            let media_game_udp = Arc::clone(&media_game);
            let on_media_joined_udp = Arc::clone(&on_media_joined);
            let congestion_udp = Arc::clone(&congestion);
            let deps = Arc::new(twinpad_server::media::MediaDeps {
                keys,
                selected,
                media_game,
                on_media_joined,
                congestion,
                tcp_media_joined,
            });
            std::thread::spawn(move || {
                println!(
                    "Canal media autenticado activo en 0.0.0.0:{} (SPEC-003).",
                    twinpad_server::media::MEDIA_PORT
                );
                twinpad_server::media::run_media_listener(media_listener, hub, deps);
            });
            // CR-062 (SPEC-003 §4.4): mismo puerto, mismo datagrama: el
            // listener UDP atiende JOINs autenticados de la app (§4.4).
            match UdpSocket::bind(("0.0.0.0", twinpad_server::media::MEDIA_PORT)) {
                Ok(media_udp_socket) => {
                    let media_registry_udp = Arc::clone(&registry);
                    let keys_udp: Arc<twinpad_server::media::MediaCredentialLookup> =
                        Arc::new(move |session_id| media_registry_udp.media_credential(session_id));
                    let udp_deps = Arc::new(twinpad_server::media_udp::UdpMediaDeps {
                        keys: keys_udp,
                        hub: Arc::clone(&media_hub),
                        selected: selected_udp,
                        media_game: media_game_udp,
                        on_media_joined: on_media_joined_udp,
                        congestion: congestion_udp,
                    });
                    std::thread::spawn(move || {
                        twinpad_server::media_udp::run_media_udp_listener(
                            Arc::new(media_udp_socket),
                            udp_registry,
                            udp_deps,
                        );
                    });
                }
                Err(error) => {
                    eprintln!(
                        "Twinpad: puerto media UDP {} en uso ({error}); el canal §4.4 queda desactivado.",
                        twinpad_server::media::MEDIA_PORT
                    );
                }
            }
        }
        Err(error) => {
            eprintln!(
                "Twinpad: no se pudo abrir puerto media {}: {error}",
                twinpad_server::media::MEDIA_PORT
            );
            std::process::exit(1);
        }
    }

    // CR-061 (SPEC-010): superficie local del Servidor PC.
    // Autoarranque por defecto (REQ-001 AC-1 vía CR-061): fail-soft E5.
    match twinpad_server::autostart::install() {
        Ok(()) => println!("Autoarranque de sesión activo (conmutable desde la bandeja)."),
        Err(error) => eprintln!(
            "Twinpad: autoarranque no instalado ({error}); activable desde la bandeja (E5)."
        ),
    }
    // Flag compartido de parada con gracia (W4): lo activan la página y el
    // menú del tray; el accept-loop de control lo sondea.
    let shutdown = Arc::new(AtomicBool::new(false));
    {
        // Página de gestión SOLO en loopback (W6): QR copiable + estado.
        let ui_store = Arc::clone(&store);
        let ui_rotate_store = Arc::clone(&store);
        let ui_registry = Arc::clone(&registry);
        let ui_broadcast_registry = Arc::clone(&registry);
        let ui_games = Arc::clone(&game_registry);
        let ui_plugin_cfg = Arc::clone(&plugin_video_config);
        let webui_deps = twinpad_server::webui::UiDeps {
            // W8: consultar UNA vez por petición fuerza el ciclo R7; el
            // TTL restante viaja para el contador (W9, CR-073).
            current_uri: Box::new(move || {
                let (issued, remaining_ms) = ui_store.ensure_fresh_qr_with_ttl();
                (issued.qr_uri, remaining_ms)
            }),
            // W9 manual (CR-073 0.2.0): «Regenerar QR» rota el token.
            rotate_uri: Box::new(move || {
                let (issued, remaining_ms) = ui_rotate_store.rotate_qr();
                (issued.qr_uri, remaining_ms)
            }),
            revoke_device: {
                let revoke_registry = Arc::clone(&ui_registry);
                Box::new(move |id| revoke_registry.revoke_device(id)) // CR-094
            },
            session_count: Box::new(move || ui_registry.len()),
            games: Box::new(move || ui_games.list().into_iter().map(|g| g.game_id).collect()),
            video_config: Box::new(move || {
                ui_plugin_cfg
                    .lock()
                    .map(|cfg| {
                        (
                            u32::from(cfg.width),
                            u32::from(cfg.height),
                            cfg.bitrate_kbps,
                        )
                    })
                    .unwrap_or((0, 0, 0))
            }),
            // W10 (CR-114): mando virtual on/off desde la página.
            virtual_pad_on: {
                let pad = Arc::clone(&virtual_pad);
                Box::new(move || pad.enabled())
            },
            // CR-130: tras una transición efectiva, Android debe enterarse
            // para suspender/rearmar su HID Bluetooth y elegir la ruta LAN.
            set_virtual_pad: {
                let pad = Arc::clone(&virtual_pad);
                let sessions = Arc::clone(&ui_broadcast_registry);
                Box::new(move |enabled| {
                    let was_enabled = pad.enabled();
                    pad.set_enabled(enabled)?;
                    if was_enabled != pad.enabled() {
                        notify_virtual_pad_state(&sessions, pad.enabled());
                    }
                    Ok(())
                })
            },
            // W5 también en la página: mismo desktop entry que el tray y el QAM.
            autostart_on: Box::new(twinpad_server::autostart::is_installed),
            set_autostart: Box::new(|enabled| {
                let result = if enabled {
                    twinpad_server::autostart::install()
                } else {
                    twinpad_server::autostart::remove().map(|_| ())
                };
                result.map_err(|error| error.to_string())
            }),
            shutdown: Arc::clone(&shutdown),
            // Carpeta de datos fija (SPEC-010).
            data_dir: Box::new(|| {
                twinpad_server::data_dir::current_dir()
                    .map(|dir| dir.to_string_lossy().into_owned())
                    .unwrap_or_default()
            }),
        };
        match TcpListener::bind(("127.0.0.1", webui_port)) {
            Ok(webui_listener) => {
                println!(
                    "Interfaz local activa en http://127.0.0.1:{webui_port}/ (CR-061, SPEC-010)."
                );
                std::thread::spawn(move || {
                    twinpad_server::webui::run_webui_listener(webui_listener, Arc::new(webui_deps));
                });
                // CR-063 §2: la ventana web del sistema se abre sola al
                // arrancar (el listener ya está bound; falla en fail-soft).
                std::thread::spawn(move || {
                    twinpad_server::tray::open_app_window(webui_port);
                });
            }
            Err(error) => eprintln!(
                "Twinpad: puerto local de la interfaz {webui_port} en uso ({error}); el server continúa por stdout/bandeja (E1)."
            ),
        }
    }
    {
        // Tray fail-soft (W7): sin host de bandeja, el server sigue vivo.
        let tray_actions = twinpad_server::tray::TrayActions {
            webui_port,
            shutdown: Arc::clone(&shutdown),
            virtual_pad: Arc::clone(&virtual_pad),
            // CR-130: el mismo aviso que la página local llega a la app.
            on_virtual_pad_changed: {
                let sessions = Arc::clone(&registry);
                Arc::new(move |enabled| notify_virtual_pad_state(&sessions, enabled))
            },
        };
        std::thread::spawn(move || {
            if let Err(error) = twinpad_server::tray::spawn_tray(tray_actions) {
                // W7/CR-114: sin bus de sesión visible (sandbox) o sin host
                // SNI no hay icono; la página local sigue siendo la vía.
                eprintln!(
                    "Twinpad: bandeja no disponible ({error}); el server sigue por stdout y la \
                     página http://127.0.0.1:{webui_port}/ (E4). Si corre dentro de un sandbox \
                     (Toolbx/Flatpak), el escritorio del host no ve su bandeja."
                );
            }
        });
    }

    println!("Twinpad Servidor PC — escuchando en {addr}:{port}");
    println!("Escanea este QR con la app Twinpad:");
    println!();
    let current = store.ensure_fresh_qr();
    match twinpad_server::qr_render::render_terminal(&current.qr_uri) {
        Ok(qr_text) => println!("{qr_text}"),
        // El URI canónico de §4.1 siempre cabe; si no, mostramos solo el URI.
        Err(_) => println!("(QR no renderizable) {}", current.qr_uri),
    }
    println!("URI (por si necesitas copiarlo): {}", current.qr_uri);
    println!("El QR se regenera automáticamente cada 300 s si nadie lo escanea (R7).");

    // CR-061 (SPEC-010 W4): aceptación por sondeo — capta el bucle de sondeo la petición y cada
    // 500 ms el flag de parada compartido (tray/webui); sin señales POSIX.
    if let Err(error) = listener.set_nonblocking(true) {
        eprintln!("Twinpad: no se pudo preparar la parada con gracia ({error}); abortando.");
        std::process::exit(1);
    }
    while !shutdown.load(Ordering::Acquire) {
        let stream = loop {
            // La parada (tray/webui) debe cortar también la espera de conexiones.
            if shutdown.load(Ordering::Acquire) {
                break None;
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(false).ok();
                    break Some(stream);
                }
                Err(ref error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(500));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(500)),
            }
        };
        let Some(stream) = stream else { break };
        // CR-058: el drawer de esta sesión actualiza la referencia global
        // del bitrate del encoder del plugin (la escalera la lee).
        let plugin_cfg_for_reader = Arc::clone(&plugin_video_config);
        // R2: cada conexión usa el registro vigente; el consumo lo arbitra
        // el almacén con exclusión mutua (DES-001 §10).
        let record = store.ensure_fresh_qr().record;
        let token_for_thread = record.token;
        let store_ref = Arc::clone(&store);
        let registry_ref = Arc::clone(&registry);
        let games_ref = Arc::clone(&game_registry);
        let input_owner_ref = Arc::clone(&input_owner);
        let roster_ref = Arc::clone(&player_roster);
        let virtual_pad_ref = virtual_pad.clone();
        std::thread::spawn(move || {
            let mut deps = SessionDeps {
                now_ms: &mut || SystemClock.now_ms(),
                next_nonce: &mut || {
                    let mut bytes = [0u8; 32];
                    OsRandomBytes.fill(&mut bytes);
                    twinpad_core::Nonce(bytes)
                },
                next_session_id: &mut || {
                    let mut bytes = [0u8; 16];
                    OsRandomBytes.fill(&mut bytes);
                    twinpad_core::SessionId(bytes)
                },
            };
            let mut stream = stream;
            // CR-056 (SPEC-001 §8.2): la PRIMERA línea puede ser `pair_resume`
            // de una ligadura retenida; si no, Handshake normal §7.
            let retention = Arc::clone(&registry_ref);
            let outcome = run_control_session(&mut stream, record, retention.as_ref(), &mut deps);
            let resumed = matches!(outcome, SessionOutcome::Resumed { .. });
            match outcome {
                SessionOutcome::Established {
                    session_id,
                    session_key,
                }
                | SessionOutcome::Resumed {
                    session_id,
                    session_key,
                } => {
                    if !resumed {
                        store_ref.mark_consumed(&token_for_thread); // R2, §14
                    }
                    // Conexión persistente (SPEC-001 §8.2): el server retiene
                    // un duplicado del stream para enviarle a la app; la
                    // conexión no se cierra tras el pair_ack.
                    let mut session_alive = false;
                    if let Ok(held) = stream.try_clone() {
                        registry_ref.insert(
                            twinpad_server::registry::ActiveSession {
                                session_id,
                                session_id_b64: twinpad_core::message::b64_16(&session_id.0),
                            },
                            held,
                        );
                        println!(
                            "Vinculación exitosa: session_id={} — sesión activa ({} en total)",
                            twinpad_core::message::b64_16(&session_id.0),
                            registry_ref.len(),
                        );
                        session_alive = true;
                    }
                    // CR-056: en resume la credencial media ya está viva en el
                    // registro; reinsertar apagaría el Arc<AtomicBool> previo
                    // y cortaría el relay del teléfono conectado.
                    if !resumed {
                        registry_ref.insert_active_key(session_id, session_key);
                        registry_ref.remember_device(session_id, session_key); // CR-094
                    } else {
                        // CR-100: si la retención venció, la credencial media ya no existe.
                        registry_ref.restore_active_key_if_missing(session_id, session_key);
                    }

                    if session_alive {
                        // Anti-lag @60fps (2026-10-10): el socket de sesión
                        // sale preparado ANTES del primer frame (SNDBUF
                        // acotado + NODELAY); después no hay ventana fácil.
                        StreamSink::prepare_for_streaming(&stream);
                        // SPEC-006 §5/§7 paso 3: la sesión nueva recibe la
                        // lista vigente de juegos compatibles.
                        let games_line = (twinpad_core::game::GameMsg::GamesAvailable {
                            games: games_ref.list(),
                        })
                        .encode()
                        .ok();
                        if let Some(line) = games_line {
                            registry_ref.send_line(&session_id, &line);
                        }
                        // CR-130: la sesión nueva o reanudada conoce el
                        // estado vigente del mando virtual antes de enviar
                        // su primer `input_report`.
                        if let Ok(line) = (twinpad_core::game::GameMsg::VirtualPadState {
                            on: virtual_pad_ref.enabled(),
                        })
                        .encode()
                        {
                            registry_ref.send_line(&session_id, &line);
                        }
                    }

                    if session_alive {
                        // Video y audio comparten el lock de escritura: cada
                        // línea NDJSON viaja atómica (sin intercalado). Sin Plugin
                        // seleccionado no se emite ningún medio.
                        let write_lock = SessionWriteLock::default();
                        let session_writer = Arc::new(SessionWriter::default());
                        // CR-056: al reanudar se respeta la selección vigente
                        // (el usuario no vuelve a elegir juego tras un corte).
                        let previous_selected = if resumed {
                            registry_ref.selected_game(&session_id)
                        } else {
                            None
                        };
                        let selected_game =
                            Arc::new(std::sync::Mutex::new(previous_selected.clone()));
                        let media_game = Arc::new(std::sync::Mutex::new(None::<String>));
                        if !resumed {
                            registry_ref.set_selected_game(session_id, None);
                        } else if let Some(game_id) = previous_selected.as_deref() {
                            // CR-174: al reanudar se conserva el jugador de la
                            // sesión para el juego ya seleccionado.
                            if !games_ref.multigamepad(game_id) {
                                let _ = roster_ref.assign(game_id, session_id);
                            }
                        }
                        // CR-106: al reanudar con un Plugin seleccionado, el teléfono
                        // reinicia `seq` desde 0; el Plugin debe olvidar el último
                        // `seq` aceptado si su integración soporta `input_reset`.
                        if resumed {
                            if let Some(game_id) = previous_selected.as_deref() {
                                games_ref.send_input_reset(game_id);
                            }
                        }
                        let initial_video_config = twinpad_server::video::VideoConfig::from_env();

                        let session_input_snapshot =
                            Arc::new(std::sync::Mutex::new(None::<String>));
                        let pending_snapshot_for_selection = Arc::clone(&session_input_snapshot);
                        let selection_changed = Arc::new(std::sync::atomic::AtomicBool::new(false));
                        let session_running = Arc::new(std::sync::atomic::AtomicBool::new(true));
                        // CR-146 (SPEC-003 §4.1): la app declara si la sesión
                        // consume medios. `bt` = solo control e inputs: el
                        // Servidor deja de emitir audio para esta sesión.
                        let media_lan = Arc::new(std::sync::atomic::AtomicBool::new(true));
                        let writer = match stream.try_clone() {
                            Ok(w) => Some(StreamSink {
                                inner: w,
                                lock: write_lock.clone(),
                                priority: Arc::clone(&session_writer),
                                is_video: true,
                                selected_game: Arc::clone(&selected_game),
                                media_game: Some(Arc::clone(&media_game)),
                                registry: Some(Arc::clone(&registry_ref)),
                                session_id: Some(session_id),
                            }),
                            Err(_) => None,
                        };
                        // CR-001: resolución/fps/calidad por entorno (720p×30
                        // por defecto); la app puede cambiarla en caliente
                        // (menú de ajustes) vía `video_config` de sesión.
                        let video_config_shared =
                            std::sync::Arc::new(std::sync::Mutex::new(initial_video_config));
                        // POR QUÉ AQUÍ: crear el grabber AHORA STARIA el hilo
                        // de sesión — el portal ScreenCast (Wayland) pide permiso
                        // con DIÁLOGO y espera al owner (U4 paciencia, §9), y el
                        // lector de sesión quedaría con el socket sin drenar:
                        // la app quedaría "conectando" y los input_report
                        // enquuing. Elegido: el grabber se construye DENTRO del
                        // hilo de video (abajo), que corre en paralelo, y el
                        // lector arranca de inmediato.
                        let selected_game_for_video = Arc::clone(&selected_game);
                        let running_for_video = Arc::clone(&session_running);
                        let video_thread = writer.map(|mut sink| {
                            let games = Arc::clone(&games_ref);
                            let selected_game = selected_game_for_video;
                            let video_config_shared = Arc::clone(&video_config_shared);
                            std::thread::spawn(move || {
                                let config = Arc::clone(&video_config_shared);
                                let mut current_config = move || {
                                    config.lock().map(|config| *config).unwrap_or_else(|_| {
                                        twinpad_server::video::VideoConfig::from_env()
                                    })
                                };
                                let source_games = Arc::clone(&games);
                                let source_selection = Arc::clone(&selected_game);
                                let running = Arc::clone(&running_for_video);
                                let mut selected_source = move || {
                                    let game_id =
                                        source_selection.lock().ok().and_then(|slot| slot.clone());
                                    let Some(game_id) = game_id else {
                                        return (None, None);
                                    };
                                    if !source_games.has_live_game(&game_id) {
                                        return (None, None);
                                    }
                                    let frame = source_games.latest_frame(&game_id);
                                    (Some(game_id), frame)
                                };
                                let _ = twinpad_server::video::run_selected_game_stream(
                                    &mut sink,
                                    &running,
                                    &mut current_config,
                                    &mut selected_source,
                                );
                            })
                        });

                        // CR-055 (SPEC-001 §4.3 HB1): latido `ping`/`pong` por
                        // el mismo socket de control; cada ping viaja como
                        // unidad atómica bajo el lock de línea de la sesión.
                        // La bandera compartida es SU MISMA `session_running`
                        // con el MISMO sentido que video/audio (true = viva):
                        // fijado por TEST-0125 (evita regresar a la semántica
                        // invertida que dejaba la sesión sin pings → HB4).
                        let (ping_thread, pings_sent) =
                            twinpad_server::heartbeat::spawn_ping_sender(
                                session_alive,
                                stream.try_clone().ok(),
                                write_lock.0.clone(),
                                Arc::clone(&session_running),
                                twinpad_server::heartbeat::production_ping_interval(),
                            );

                        // CR-076 v2: emisor del consumo del HOST (CPU/GPU/
                        // RAM/FPS del juego) para los gauges de la ventana
                        // de espera del teléfono; el mismo lock de línea de
                        // la sesión garantiza la unidad atómica NDJSON.
                        let host_metrics_thread =
                            twinpad_server::host_metrics::spawn_host_metrics_sender(
                                session_alive,
                                stream.try_clone().ok(),
                                write_lock.0.clone(),
                                Arc::clone(&session_running),
                                Arc::clone(&games_ref),
                                Arc::clone(&selected_game),
                                twinpad_server::host_metrics::production_metrics_interval(),
                            );

                        // SPEC-005 §3/§5: no audio is sent until the SDK
                        // provides a real PCM source. Never synthesize a tone
                        // when the game has no captured audio.
                        let audio_thread = spawn_game_audio_forwarding(
                            Arc::clone(&games_ref),
                            stream.try_clone().ok(),
                            session_writer,
                            write_lock.clone(),
                            Arc::clone(&selected_game),
                            Arc::clone(&session_running),
                            Arc::clone(&media_lan),
                        );

                        // El hilo retiene `stream` abierto (lectura del
                        // heartbeat). Aquí llegan los `input_report` de la app
                        // (SPEC-004, ADR-007) y el `video_config` del menú de
                        // la app.
                        let mut last_seq: Option<u32> = None;
                        let reader_cfg = std::sync::Arc::clone(&video_config_shared);
                        let session_input_snapshot_for_reader = Arc::clone(&session_input_snapshot);
                        use std::io::BufReader;
                        // CR-055 (SPEC-001 §4.3): el timeout de lectura (que el
                        // handshake configuró en 10 s para el proof, §9) queda
                        // gobernado por el deadline del heartbeat: solo un
                        // `pong` aceptado por HB3 refresca la vida de la
                        // ligadura y el vencimiento (HB4) mata la sesión zombi
                        // con el mismo fin observable que el EOF (HB6).
                        let mut heartbeat =
                            twinpad_server::heartbeat::SessionHeartbeat::new(pings_sent.clone());
                        let mut reader = BufReader::new(stream);
                        let mut line = String::new();
                        loop {
                            match heartbeat.read_line(&mut reader, &mut line) {
                                twinpad_server::heartbeat::HeartbeatRead::Ended(cause) => {
                                    // El cliente cerró o el deadline HB4 venció:
                                    // liberar la sesión y detener los emisores
                                    // antes de join. La causa SE imprime para el
                                    // diagnóstico del corte (comportamiento sin
                                    // cambios: los tres fines son equivalentes,
                                    // SPEC-001 §4.3 HB6).
                                    println!(
                                        "Sesión finalizada. Causa: {}",
                                        match cause {
                                            twinpad_server::heartbeat::EndCause::Eof =>
                                                "EOF — el teléfono cerró la conexión",
                                            twinpad_server::heartbeat::EndCause::Deadline =>
                                                "HB4 — sin `pong` válido en 15 s (sesión zombi)",
                                            twinpad_server::heartbeat::EndCause::IoError =>
                                                "error de E/S (reset/corte abrupto)",
                                        }
                                    );
                                    session_running
                                        .store(false, std::sync::atomic::Ordering::Release);
                                    // CR-056 (SPEC-001 §8.2): en lugar de destruir
                                    // la ligadura, entra a retención S4 (60 s):
                                    // session_key + selección de juego siguen
                                    // vivas y un `pair_resume` re-admite la
                                    // sesión con el MISMO session_id.
                                    registry_ref.retain(
                                        &session_id,
                                        &session_key,
                                        SystemClock.now_ms(),
                                    );
                                    release_input_owner(&input_owner_ref, session_id);
                                    println!("Sesión finalizada.");
                                    break;
                                }
                                twinpad_server::heartbeat::HeartbeatRead::Line => {
                                    // SPEC-004 §9: reporte con `seq` viejo se
                                    // descarta; aquí solo validamos y registramos.
                                    let trimmed = line.trim_end();
                                    if trimmed.is_empty() {
                                        continue;
                                    }
                                    // CR-055: eco del latido (HB2/HB3). Un `t`
                                    // inválido se descarta sin cerrar la sesión
                                    // (§4.3, sin código E adicional).
                                    if trimmed.starts_with("{\"type\":\"pong\"") {
                                        match twinpad_core::message::decode(trimmed) {
                                            Ok(twinpad_core::message::HandshakeMsg::Pong { t }) => {
                                                let refreshed = heartbeat.on_pong(t);
                                                if refreshed {
                                                    // Diagnóstico CR-055 (t es un contador, no es token):
                                                    // el eco HB3 aceptó: la vida de la sesión se refresca.
                                                    println!("pong aceptado t={t}.");
                                                } else {
                                                    println!("pong descartado por HB3.");
                                                }
                                            }
                                            _ => println!("pong inválido descartado."),
                                        }
                                        continue;
                                    }
                                    // CR-146: ruta de medios declarada por la
                                    // app. `bt` corta el audio de la sesión; el
                                    // vídeo ni se pide (no hay canal media sobre
                                    // BT). Una línea inválida se descarta.
                                    if trimmed.starts_with("{\"type\":\"media_route\"") {
                                        if let Some(route) = parse_media_route(trimmed) {
                                            media_lan
                                                .store(route, std::sync::atomic::Ordering::Release);
                                            println!(
                                                "Ruta de medios declarada por la app: {}.",
                                                if route {
                                                    "LAN"
                                                } else {
                                                    "BT (sin audio ni vídeo)"
                                                }
                                            );
                                        }
                                        continue;
                                    }
                                    // Menú de la app (CR-001): cambio de calidad
                                    // del video en caliente.
                                    if trimmed.starts_with("{\"type\":\"video_config\"") {
                                        let current = reader_cfg.lock().map(|slot| *slot).ok();
                                        if let Some(cfg) = current.and_then(|current| {
                                            parse_video_config(trimmed, current)
                                        }) {
                                            if let Ok(mut slot) = reader_cfg.lock() {
                                                *slot = cfg;
                                            }
                                            // CR-058: el drawer del usuario es la
                                            // referencia de la escalera (§8.4:
                                            // nunca degradar por encima del
                                            // bitrate configurado).
                                            if let Ok(mut plugin_slot) =
                                                plugin_cfg_for_reader.lock()
                                            {
                                                *plugin_slot = cfg;
                                            }
                                            // CR-029: sin fps reenviado; resolución + bitrate (CR-030).
                                            let target = selected_game
                                                .lock()
                                                .ok()
                                                .and_then(|selected| selected.clone());
                                            if let Some(game_id) = target.as_deref() {
                                                if games_ref.send_video_config(
                                                    game_id,
                                                    cfg.width,
                                                    cfg.height,
                                                    cfg.bitrate_kbps,
                                                ) {
                                                    // CR-083 (pieza C): la renegociación del
                                                    // teléfono (starve de AU en el watch,
                                                    // TEST-0169) y cualquier ajuste del drawer
                                                    // reenvían este `video_config`; el re-envío
                                                    // viene acompañado del pedido de IDR de
                                                    // CR-051 — sin IDR nueva el gate §14 del
                                                    // decoder jamás abre (sesión 16:34:47 del
                                                    // duque: 0 fps con P-frames a 6 600 dgs/s).
                                                    let idr_ok =
                                                        games_ref.send_video_force_idr(game_id);
                                                    if !idr_ok {
                                                        println!(
                                                            "video_force_idr no disponible tras video_config (game_id={game_id})."
                                                        );
                                                    }
                                                }
                                            }
                                            println!(
                                                "Video config actualizada por la app: {}×{}, {} kbps (sin tope de fps).",
                                                cfg.width, cfg.height, cfg.bitrate_kbps
                                            );
                                        }
                                        continue;
                                    }
                                    // CR-034/CR-035/CR-044: datos del teléfono hacia el
                                    // Plugin seleccionado; el manifiesto decide si la
                                    // integración tiene ruta para cada mensaje.
                                    let relay_target = if trimmed
                                        .starts_with("{\"type\":\"camera_frame\"")
                                        || trimmed.starts_with("{\"type\":\"mic_chunk\"")
                                        || trimmed.starts_with("{\"type\":\"keyboard_input\"")
                                        || trimmed.starts_with("{\"type\":\"amiibo_tag\"")
                                    {
                                        selected_game
                                            .lock()
                                            .ok()
                                            .and_then(|selected| selected.clone())
                                            .filter(|game_id| {
                                                // CR-174: cámara/micrófono/NFC/teclado
                                                // siguen siendo del Jugador 1.
                                                if games_ref.multigamepad(game_id) {
                                                    claim_input_owner(&input_owner_ref, session_id)
                                                } else {
                                                    roster_ref.player(game_id, session_id)
                                                        == Some(1)
                                                }
                                            })
                                    } else {
                                        None
                                    };
                                    if trimmed.starts_with("{\"type\":\"camera_frame\"") {
                                        relay_to_plugin(
                                            trimmed,
                                            "camera_frame",
                                            relay_target.as_deref(),
                                            |game_id, wire| {
                                                games_ref.send_camera_frame(game_id, wire);
                                            },
                                        );
                                        continue;
                                    }
                                    if trimmed.starts_with("{\"type\":\"mic_chunk\"") {
                                        relay_to_plugin(
                                            trimmed,
                                            "mic_chunk",
                                            relay_target.as_deref(),
                                            |game_id, wire| {
                                                games_ref.send_mic_chunk(game_id, wire);
                                            },
                                        );
                                        continue;
                                    }
                                    if trimmed.starts_with("{\"type\":\"keyboard_input\"") {
                                        // CR-199: sin demanda `keyboard_request`
                                        // vigente el texto no es para el form del
                                        // juego (apertura manual del drawer): se
                                        // teclea en la PC con el teclado virtual.
                                        let demand_open =
                                            relay_target.as_deref().is_some_and(|game_id| {
                                                games_ref
                                                    .keyboard_request(game_id)
                                                    .is_some_and(|demand| demand.on)
                                            });
                                        if demand_open {
                                            relay_to_plugin(
                                                trimmed,
                                                "keyboard_input",
                                                relay_target.as_deref(),
                                                |game_id, wire| {
                                                    games_ref.send_keyboard_input(game_id, wire);
                                                },
                                            );
                                        } else {
                                            // Sin demanda del juego el wire no
                                            // se cambia: el teclado virtual
                                            // escribe; sin uinput se descarta.
                                            twinpad_server::pc_keyboard::apply_line(trimmed);
                                        }
                                        continue;
                                    }
                                    // CR-126: lectura Amiibo del NFC del teléfono. El
                                    // teléfono solo la envía con un Plugin seleccionado;
                                    // el Servidor vuelve a exigir esa selección y el
                                    // manifiesto decide si la integración tiene NFC.
                                    if trimmed.starts_with("{\"type\":\"amiibo_tag\"") {
                                        // Diagnóstico CR-126: deja huella de si la lectura
                                        // llegó y si encontró un destino seleccionado vivo.
                                        relay_to_plugin(
                                            trimmed,
                                            "amiibo_tag",
                                            relay_target.as_deref(),
                                            |game_id, wire| {
                                                let delivered =
                                                    games_ref.send_amiibo_tag(game_id, wire, true);
                                                println!(
                                                    "amiibo_tag recibido; juego seleccionado={game_id}, reenviado={delivered}"
                                                );
                                            },
                                        );
                                        continue;
                                    }
                                    if let Ok(twinpad_core::game::GameMsg::GameSelect { game_id }) =
                                        twinpad_core::game::GameMsg::decode(trimmed)
                                    {
                                        let active =
                                            selected_game.lock().ok().and_then(|slot| slot.clone());
                                        if games_ref.has_live_game(&game_id) {
                                            if active.as_deref() != Some(game_id.as_str()) {
                                                // CR-174: cambiar de juego libera
                                                // el jugador anterior. En el modo
                                                // compartido se asigna uno nuevo
                                                // antes de entregar el snapshot.
                                                roster_ref.release(session_id);
                                                let assigned_player =
                                                    if games_ref.multigamepad(&game_id) {
                                                        None
                                                    } else {
                                                        roster_ref.assign(&game_id, session_id)
                                                    };
                                                if let Ok(mut selected) = selected_game.lock() {
                                                    *selected = Some(game_id.clone());
                                                }
                                                if let Ok(mut active_media_game) = media_game.lock()
                                                {
                                                    *active_media_game = None;
                                                }
                                                registry_ref.set_selected_game(
                                                    session_id,
                                                    Some(game_id.clone()),
                                                );
                                                registry_ref.set_media_game(session_id, None);

                                                // El manifiesto decide qué integraciones
                                                // reciben `video_config` e `input_reset`.
                                                if let Ok(config) = reader_cfg.lock() {
                                                    games_ref.send_video_config(
                                                        &game_id,
                                                        config.width,
                                                        config.height,
                                                        config.bitrate_kbps,
                                                    );
                                                }
                                                // CR-106: nueva sesión de input en el Plugin
                                                // seleccionado (solo si la soporta).
                                                games_ref.send_input_reset(&game_id);
                                                if let Some(snapshot) =
                                                    pending_snapshot_for_selection
                                                        .lock()
                                                        .ok()
                                                        .and_then(|slot| slot.clone())
                                                {
                                                    let snapshot = assigned_player
                                                        .and_then(|player| {
                                                            twinpad_core::input::InputMsg::decode(
                                                                &snapshot,
                                                            )
                                                            .ok()
                                                            .map(|report| {
                                                                report.with_player(player)
                                                            })
                                                        })
                                                        .and_then(|report| report.encode().ok())
                                                        .unwrap_or(snapshot);
                                                    games_ref
                                                        .send_input_snapshot(&game_id, &snapshot);
                                                }
                                                selection_changed.store(
                                                    true,
                                                    std::sync::atomic::Ordering::Release,
                                                );
                                                let response =
                                                    twinpad_core::game::GameMsg::GameSelected {
                                                        game_id,
                                                    };
                                                if let Ok(line) = response.encode() {
                                                    registry_ref.send_line(&session_id, &line);
                                                }
                                            } else {
                                                let response =
                                                    twinpad_core::game::GameMsg::GameSelected {
                                                        game_id,
                                                    };
                                                if let Ok(line) = response.encode() {
                                                    registry_ref.send_line(&session_id, &line);
                                                }
                                            }
                                        } else if let Ok(line) =
                                            (twinpad_core::game::GameMsg::GamesAvailable {
                                                games: games_ref.list(),
                                            })
                                            .encode()
                                        {
                                            registry_ref.send_line(&session_id, &line);
                                        }
                                        continue;
                                    }
                                    match twinpad_core::input::InputMsg::decode(trimmed) {
                                        Ok(report) => {
                                            // CR-174: Android no puede elegir jugador.
                                            if report.player().is_some() {
                                                println!(
                                                    "input_report con `player` desde Android descartado (E4)."
                                                );
                                                continue;
                                            }
                                            let accepted_seq = apply_seq_filter(last_seq, &report);
                                            if accepted_seq != last_seq {
                                                last_seq = accepted_seq;
                                                let is_owner =
                                                    claim_input_owner(&input_owner_ref, session_id);
                                                let target = selected_game
                                                    .lock()
                                                    .ok()
                                                    .and_then(|selected| selected.clone());
                                                let shared =
                                                    target.as_deref().is_some_and(|game_id| {
                                                        !games_ref.multigamepad(game_id)
                                                    });
                                                let assigned_player = target
                                                    .as_deref()
                                                    .filter(|_| shared)
                                                    .and_then(|game_id| {
                                                        roster_ref.assign(game_id, session_id)
                                                    });
                                                let routable = if shared {
                                                    assigned_player.is_some()
                                                } else {
                                                    is_owner
                                                };
                                                if routable {
                                                    if let Ok(raw) = report.encode() {
                                                        if let Ok(mut snapshot) =
                                                            session_input_snapshot_for_reader.lock()
                                                        {
                                                            *snapshot = Some(raw.clone());
                                                        }
                                                        let line = assigned_player
                                                            .and_then(|player| {
                                                                report
                                                                    .clone()
                                                                    .with_player(player)
                                                                    .encode()
                                                                    .ok()
                                                            })
                                                            .unwrap_or(raw);
                                                        if let Some(game_id) = target.as_deref() {
                                                            games_ref.retain_and_send_input(
                                                                Some(game_id),
                                                                &line,
                                                            );
                                                        }
                                                    }
                                                    if is_owner
                                                        && assigned_player
                                                            .is_none_or(|player| player == 1)
                                                    {
                                                        // CR-177/CR-210/CR-218: con
                                                        // `input_consumption` el Plugin aplica todo
                                                        // el reporte y el mando queda en neutro;
                                                        // con `touch_consumption` solo se omite el
                                                        // punto de contacto mientras el Plugin
                                                        // captura el táctil en primer plano, y el
                                                        // resto sigue yendo al DualSense virtual
                                                        // (botones, Home, sticks, gatillos, click y
                                                        // giro). Sin esas capabilities el espejo es
                                                        // completo, incluido el touchpad.
                                                        let mirror = target
                                                            .as_deref()
                                                            .map_or(
                                                                twinpad_server::games::VirtualPadMirror::Full,
                                                                |game_id| games_ref.virtual_pad_mirror(game_id),
                                                            );
                                                        match mirror {
                                                            twinpad_server::games::VirtualPadMirror::Full => {
                                                                virtual_pad_ref.update(&report);
                                                            }
                                                            twinpad_server::games::VirtualPadMirror::WithoutTouch => {
                                                                virtual_pad_ref.update_without_touch(&report);
                                                            }
                                                            twinpad_server::games::VirtualPadMirror::Neutral => {
                                                                virtual_pad_ref.release_all();
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Err(_) => println!("input_report inválido descartado."),
                                    }
                                }
                            }
                        }
                        session_running.store(false, std::sync::atomic::Ordering::Release);
                        release_input_owner(&input_owner_ref, session_id);
                        roster_ref.release(session_id);
                        virtual_pad_ref.release_all();
                        if let Some(handle) = ping_thread {
                            let _ = handle.join();
                        }
                        if let Some(handle) = host_metrics_thread {
                            let _ = handle.join();
                        }
                        if let Some(handle) = video_thread {
                            let _ = handle.join();
                        }
                        if let Some(handle) = audio_thread {
                            let _ = handle.join();
                        }
                    }
                }
                SessionOutcome::Revoked { session_id } => {
                    // CR-102 (SPEC-001 §8.3): el registro persistente y la
                    // retención ya se borraron; este socket de una sola
                    // operación se cierra al volver del hilo.
                    println!(
                        "Vinculación revocada desde la app: session_id={}.",
                        twinpad_core::message::b64_16(&session_id.0)
                    );
                }
                SessionOutcome::Rejected(e) => {
                    println!("Vinculación rechazada ({}).", e.code());
                }
            }
        });
    }
    println!("Twinpad: parada con gracia — fin del Servidor PC (CR-061, SPEC-010 W4).");
}

/// Extrae `w`/`h` (sin `fps`, CR-029) del mensaje `video_config` del menú de
/// la app (parseo mínimo sin serde; los valores se validan al construir VideoConfig).
/// CR-074: el par `0/0` pasa sin clamp como centinela de NATIVO (el drawer
/// «Nativa» lo envía y Cemu lo resuelve a la dimensión del DRC); un valor
/// mixto con un solo 0 también deja el 0 intacto (el adaptador resetea ambos).
/// Sondeo rápido de la interfaz local: ¿ya hay un servidor respondiendo HTTP?
fn webui_responds(port: u16) -> bool {
    use std::io::{Read, Write};
    let Ok(mut stream) = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(500),
    ) else {
        return false;
    };
    stream.set_read_timeout(Some(Duration::from_secs(1))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(1))).ok();
    if stream
        .write_all(b"GET /qr HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut head = [0u8; 5];
    matches!(stream.read(&mut head), Ok(n) if n == 5 && &head == b"HTTP/")
}

/// CR-146 (SPEC-003 §4.1): `media_route` dice si la sesión consume medios.
/// `true` = LAN, `false` = BT (solo control e inputs). Sin `route` válido la
/// línea se descarta y la sesión conserva el valor por defecto (LAN).
fn parse_media_route(line: &str) -> Option<bool> {
    let marker = "\"route\":\"";
    let start = line.find(marker)? + marker.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    match &rest[..end] {
        "lan" => Some(true),
        "bt" => Some(false),
        _ => None,
    }
}

fn parse_video_config(
    line: &str,
    current: twinpad_server::video::VideoConfig,
) -> Option<twinpad_server::video::VideoConfig> {
    let extract = |key: &str| -> Option<u32> {
        let marker = format!("\"{key}\":");
        let start = line.find(&marker)? + marker.len();
        let rest = &line[start..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse().ok()
    };
    // CR-074: 0 atraviesa (nativo); cualquier otro valor se clampcea al rango.
    let clamp_or_native = |dim: u32, max: u16| -> u16 {
        if dim == 0 {
            0
        } else {
            dim.clamp(u32::from(twinpad_core::stream::MIN_DIM), u32::from(max)) as u16
        }
    };
    Some(twinpad_server::video::VideoConfig {
        width: extract("w")
            .map(|v| clamp_or_native(v, twinpad_core::stream::MAX_WIDTH))
            .unwrap_or(current.width),
        height: extract("h")
            .map(|v| clamp_or_native(v, twinpad_core::stream::MAX_HEIGHT))
            .unwrap_or(current.height),
        // CR-027: bitrate objetivo del encoder H.264 del Plugin (kbps).
        // CR-029: un `fps` heredado de apps antiguas se ignora.
        // SPEC-003 §4.1 (CR-146): 1 000–30 000 kbps.
        bitrate_kbps: extract("bitrate_kbps")
            .map(|v| v.clamp(1_000, 30_000))
            .unwrap_or(current.bitrate_kbps),
    })
}

/// Reenvía un mensaje NDJSON del teléfono hacia el Plugin seleccionado
/// (CR-034 cámara, CR-035 micrófono, CR-044 teclado, CR-126 NFC): valida,
/// re-codifica y entrega por el canal seleccionado; un mensaje inválido se
/// descarta con diagnóstico (E4 de forma) sin cortar la sesión. Sin juego
/// seleccionado no hay destino, pero la línea se valida igualmente.
fn relay_to_plugin(
    line: &str,
    message_name: &str,
    target: Option<&str>,
    send: impl FnOnce(&str, &str),
) {
    if let Ok(msg) = twinpad_core::game::GameMsg::decode(line) {
        if let Ok(wire) = msg.encode() {
            if let Some(game_id) = target {
                send(game_id, &wire);
            }
        }
    } else {
        println!("{message_name} inválido descartado.");
    }
}

/// Selecciona el primer dispositivo que envía input hasta que su sesión se desconecta.
fn claim_input_owner(
    owner: &std::sync::Mutex<Option<twinpad_core::SessionId>>,
    session: twinpad_core::SessionId,
) -> bool {
    let mut guard = owner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match *guard {
        Some(active) => active == session,
        None => {
            *guard = Some(session);
            true
        }
    }
}

/// Libera la exclusividad solo al desconectarse la sesión controladora.
fn release_input_owner(
    owner: &std::sync::Mutex<Option<twinpad_core::SessionId>>,
    session: twinpad_core::SessionId,
) {
    let mut guard = owner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if *guard == Some(session) {
        *guard = None;
    }
}

/// SPEC-004 R2/§9: solo el reporte con `seq` mayor define el estado; los
/// reportes viejos o repetidos se descartan. Devuelve el seq a registrar.
fn apply_seq_filter(last_seq: Option<u32>, msg: &twinpad_core::input::InputMsg) -> Option<u32> {
    let twinpad_core::input::InputMsg::InputReport { seq, .. } = msg;
    if last_seq.is_none_or(|last| *seq > last) {
        return Some(*seq);
    }
    last_seq
}

/// Escritura serializada de la sesión: los hilos de video y audio comparten
/// el mismo socket TCP por clones separados; sin esta exclusión, una línea
/// de ~1 MB (video) puede intercalarse a mitad de escritura con un chunk de
/// audio y corromper ambas líneas NDJSON (la app las descarta → sin sonido
/// y con cortes de video). `Arc<Mutex<()>>` serializa cada línea completa
/// (write_all + '\n' + flush) como una sola unidad atómica.
#[derive(Clone, Default)]
struct SessionWriteLock(Arc<std::sync::Mutex<()>>);

#[derive(Default)]
struct SessionWriter {
    video_waiting: std::sync::atomic::AtomicBool,
    audio_queue: std::sync::Mutex<std::collections::VecDeque<String>>,
    video_sent: std::sync::Condvar,
    video_generation: std::sync::Mutex<u64>,
}

/// Cantidad máxima de mensajes PCM pendientes en una sesión.
const SESSION_AUDIO_QUEUE_CAPACITY: usize = 8;

/// Adaptador del stream retenido a `FrameSink` (la escritura va por el
/// duplicado del stream; la lectura sigue en el hilo de la sesión).
struct StreamSink {
    inner: std::net::TcpStream,
    lock: SessionWriteLock,
    priority: Arc<SessionWriter>,
    is_video: bool,
    selected_game: Arc<std::sync::Mutex<Option<String>>>,
    media_game: Option<Arc<std::sync::Mutex<Option<String>>>>,
    registry: Option<Arc<twinpad_server::registry::SessionRegistry>>,
    session_id: Option<twinpad_core::SessionId>,
}

fn spawn_game_audio_forwarding(
    games: Arc<twinpad_server::games::GameRegistry>,
    socket: Option<std::net::TcpStream>,
    writer: Arc<SessionWriter>,
    lock: SessionWriteLock,
    selected_game: Arc<std::sync::Mutex<Option<String>>>,
    session_running: Arc<std::sync::atomic::AtomicBool>,
    media_lan: Arc<std::sync::atomic::AtomicBool>,
) -> Option<std::thread::JoinHandle<()>> {
    let socket = socket?;
    Some(std::thread::spawn(move || {
        use twinpad_server::video::FrameSink;
        let mut sink = StreamSink {
            inner: socket,
            lock,
            priority: writer,
            is_video: false,
            selected_game,
            media_game: None,
            registry: None,
            session_id: None,
        };
        let mut current_game = None::<String>;
        let mut last_seen_selection = None::<String>;
        let mut seq = 0u64;
        // CR-174: cursores por sesión sobre las colas compartidas del juego.
        let mut audio_cursor = 0u64;
        let mut rumble_cursor = 0u64;
        let mut camera_seen = None::<bool>;
        let mut mic_seen = None::<bool>;
        let mut keyboard_seen = None::<twinpad_server::games::KeyboardDemand>;
        let mut stats_seen = None::<u64>;
        while session_running.load(std::sync::atomic::Ordering::Acquire) {
            // CR-146: con ruta BT no se emite audio (SPEC-005 §7): se corta el
            // stream vigente y no se anuncia ni un chunk más.
            if !media_lan.load(std::sync::atomic::Ordering::Acquire) {
                if current_game.is_some() {
                    let stop = twinpad_core::audio::AudioMsg::AudioStop {
                        reason: twinpad_core::audio::AudioStopReason::PluginStopped,
                    };
                    if let Ok(line) = stop.encode() {
                        if !sink.send_line(&line) {
                            return;
                        }
                    }
                    current_game = None;
                    seq = 0;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
                continue;
            }
            let selected = sink
                .selected_game
                .lock()
                .ok()
                .and_then(|selected| selected.clone())
                .filter(|game_id| games.has_audio_source(game_id));
            // CR-038: al cambiar la selección (vigente sin el filtro de audio),
            // re-entregar a la nueva sesión el estado de camera_request que
            // el Plugin ya hubiera enviado (p. ej. reconexión del teléfono).
            let selection_now = sink
                .selected_game
                .lock()
                .ok()
                .and_then(|selected| selected.clone());
            if selection_now != last_seen_selection {
                let first_selection = last_seen_selection.is_none();
                last_seen_selection = selection_now.clone();
                // CR-174: el stream y las demandas son del juego; al cambiar
                // de selección se empieza por lo que llegue a partir de ahora
                // y se reenvía el estado vigente a esta sesión. La primera
                // selección de la sesión arranca en el principio de la cola.
                camera_seen = None;
                mic_seen = None;
                keyboard_seen = None;
                if let Some(game_id) = selection_now.as_deref() {
                    audio_cursor = if first_selection {
                        0
                    } else {
                        games.audio_cursor(game_id)
                    };
                    rumble_cursor = if first_selection {
                        0
                    } else {
                        games.rumble_cursor(game_id)
                    };
                    stats_seen = games.latest_video_stage_stats(game_id).map(|(seq, _)| seq);
                }
            }
            if selected != current_game {
                if current_game.is_some() {
                    let stop = twinpad_core::audio::AudioMsg::AudioStop {
                        reason: twinpad_core::audio::AudioStopReason::PluginStopped,
                    };
                    if let Ok(line) = stop.encode() {
                        if !sink.send_line(&line) {
                            return;
                        }
                    }
                }
                current_game = selected.clone();
                seq = 0;
                if let Some(game_id) = selected.as_deref() {
                    if let Some((rate, channels)) = games.audio_params(game_id) {
                        let start = twinpad_core::audio::AudioMsg::AudioStart {
                            rate,
                            channels,
                            sample_fmt: twinpad_core::audio::SAMPLE_FMT_S16LE.into(),
                        };
                        if let Ok(line) = start.encode() {
                            if !sink.send_line(&line) {
                                return;
                            }
                        }
                    }
                }
            }
            // CR-038: demanda de cámara del Plugin vivo seleccionado, sin el
            // gate de fuente de audio: rige el stream de `camera_frame`.
            if let Some(game_id) = selection_now.as_deref() {
                let camera = games.camera_request(game_id);
                if camera.is_some() && camera != camera_seen {
                    camera_seen = camera;
                    if let Some(on) = camera {
                        let msg = twinpad_core::game::GameMsg::CameraRequest { on };
                        if let Ok(line) = msg.encode() {
                            if !sink.send_line(&line) {
                                return;
                            }
                        }
                    }
                }
                // CR-035: demanda de micrófono del Plugin vivo seleccionado;
                // rige la captura del micrófono del teléfono.
                let mic = games.mic_request(game_id);
                if mic.is_some() && mic != mic_seen {
                    mic_seen = mic;
                    if let Some(on) = mic {
                        let msg = twinpad_core::game::GameMsg::MicRequest { on };
                        if let Ok(line) = msg.encode() {
                            if !sink.send_line(&line) {
                                return;
                            }
                        }
                    }
                }
                // CR-053: telemetría de etapas del juego seleccionado; todas
                // las sesiones reciben cada ventana (CR-174).
                if let Some((stats_seq, stats_line)) = games.latest_video_stage_stats(game_id) {
                    if Some(stats_seq) != stats_seen {
                        stats_seen = Some(stats_seq);
                        if !sink.send_line(&stats_line) {
                            return;
                        }
                    }
                }
                // CR-044: demanda del teclado del Plugin vivo seleccionado;
                // rige el IME del teléfono.
                let demand = games.keyboard_request(game_id);
                if demand.is_some() && demand != keyboard_seen {
                    keyboard_seen = demand.clone();
                    if let Some(demand) = demand {
                        let msg = twinpad_core::game::GameMsg::KeyboardRequest {
                            on: demand.on,
                            text: if demand.text.is_empty() && !demand.on {
                                None
                            } else {
                                Some(demand.text)
                            },
                            max_length: if demand.on {
                                Some(demand.max_length)
                            } else {
                                None
                            },
                        };
                        if let Ok(line) = msg.encode() {
                            if !sink.send_line(&line) {
                                return;
                            }
                        }
                    }
                }
            }
            if let Some(game_id) = current_game.as_deref() {
                // CR-033: patrones de vibración del mismo juego seleccionado;
                // CR-174: cada sesión ve los mismos patrones.
                while let Some(pattern) = games.pop_rumble_after(game_id, &mut rumble_cursor) {
                    use base64::Engine as _;
                    let length = u8::try_from(pattern.len()).unwrap_or(u8::MAX);
                    let msg = twinpad_core::game::GameMsg::Rumble {
                        length,
                        data: base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(pattern),
                    };
                    if let Ok(line) = msg.encode() {
                        if !sink.send_line(&line) {
                            return;
                        }
                    }
                }
            }
            if let Some(game_id) = current_game.as_deref() {
                if let Some((_, pcm)) = games.pop_audio_after(game_id, &mut audio_cursor) {
                    use base64::Engine as _;
                    let chunk = twinpad_core::audio::AudioMsg::AudioChunk {
                        seq,
                        ts: SystemClock.now_ms(),
                        data: base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(pcm),
                    };
                    seq = seq.wrapping_add(1);
                    if let Ok(line) = chunk.encode() {
                        if !sink.send_line(&line) {
                            return;
                        }
                    }
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
            } else {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }))
}

/// Tamaño máximo del buffer de envío del socket (anti-lag). POR QUÉ: con
/// streams @60 fps el kernel acumula el exceso de frames en el SNDBUF
/// (~256 KB..4 MB por defecto); un enlace Wi-Fi que drena menos que el
/// bitrate llena ese buffer con SEGUNDOS de video viejo — el síntoma del
/// lag de 0.5–2 s con "saltos" (el cursor se teletransporta). Acotado a
/// 1 frame grande (4 MiB), un SNDBUF lleno hace que `write` BLOQUEE en el
/// hilo del emisor; ahí entra el drop adaptativo del emisor.
const MAX_SND_BUF_BYTES: usize = 4 * 1024 * 1024;

impl StreamSink {
    /// Socket listo para streaming: `SO_SNDBUF` acotado (el lag tope por
    /// cola interna queda en ~0.1–0.3 s) y TCP_NODELAY (una línea de video
    /// no debe esperar al Nagle de la precedente). Sin esto, un Wi-Fi que
    /// drena menos que el bitrate llena el SNDBUF default (~256 KB–4 MB)
    /// con SEGUNDOS de video viejo: el lag de 0.5–2 s con saltos.
    /// API safe de `socket2` (ENG §4: sin unsafe en el árbol de server).
    pub fn prepare_for_streaming(stream: &std::net::TcpStream) {
        use socket2::SockRef;
        // `SockRef` deref a `Socket`: ambos setters viven ahí.
        let sock = SockRef::from(stream);
        let _ = sock.set_send_buffer_size(MAX_SND_BUF_BYTES);
        let _ = sock.set_tcp_nodelay(true);
    }

    /// Escribe la línea completa (con '\n' y flush) bajo el lock compartido;
    /// `false` si la conexión cayó.
    fn send_locked(&mut self, line: &str) -> bool {
        if !self.is_video {
            let Ok(mut queue) = self.priority.audio_queue.lock() else {
                return false;
            };
            if queue.len() == SESSION_AUDIO_QUEUE_CAPACITY {
                queue.pop_front();
            }
            queue.push_back(line.to_string());
            drop(queue);
            return self.drain_audio_queue();
        }
        self.priority
            .video_waiting
            .store(true, std::sync::atomic::Ordering::Release);
        let Ok(_guard) = self.lock.0.lock() else {
            return false;
        };
        let sent = write_line(&mut self.inner, line);
        self.priority
            .video_waiting
            .store(false, std::sync::atomic::Ordering::Release);
        if let Ok(mut generation) = self.priority.video_generation.lock() {
            *generation = generation.wrapping_add(1);
            self.priority.video_sent.notify_all();
        }
        drop(_guard);
        sent && self.drain_audio_queue()
    }

    fn drain_audio_queue(&mut self) -> bool {
        loop {
            while self
                .priority
                .video_waiting
                .load(std::sync::atomic::Ordering::Acquire)
            {
                let Ok(generation) = self.priority.video_generation.lock() else {
                    return false;
                };
                let observed = *generation;
                let Ok(generation) = self.priority.video_sent.wait_while(generation, |current| {
                    *current == observed
                        && self
                            .priority
                            .video_waiting
                            .load(std::sync::atomic::Ordering::Acquire)
                }) else {
                    return false;
                };
                drop(generation);
            }
            let Ok(_guard) = self.lock.0.lock() else {
                return false;
            };
            if self
                .priority
                .video_waiting
                .load(std::sync::atomic::Ordering::Acquire)
            {
                drop(_guard);
                continue;
            }
            let Ok(mut queue) = self.priority.audio_queue.lock() else {
                return false;
            };
            let Some(line) = queue.pop_front() else {
                return true;
            };
            drop(queue);
            if !write_line(&mut self.inner, &line) {
                return false;
            }
        }
    }
}

fn write_line(stream: &mut std::net::TcpStream, line: &str) -> bool {
    use std::io::Write;
    stream
        .write_all(line.as_bytes())
        .and_then(|_| stream.write_all(b"\n"))
        .and_then(|_| stream.flush())
        .is_ok()
}

impl twinpad_server::video::FrameSink for StreamSink {
    fn send_line(&mut self, line: &str) -> bool {
        let message = twinpad_core::stream::StreamMsg::decode(line).ok();
        let sent = self.send_locked(line);
        if sent {
            if let (Some(registry), Some(session_id), Some(message)) =
                (&self.registry, self.session_id, message)
            {
                match message {
                    twinpad_core::stream::StreamMsg::StreamStart {
                        fmt: twinpad_core::stream::FrameFormat::H264,
                        ..
                    } => {
                        let game_id = self
                            .selected_game
                            .lock()
                            .ok()
                            .and_then(|selected| selected.clone());
                        if registry.selected_game(&session_id) == game_id {
                            if let Some(media_game) = &self.media_game {
                                if let Ok(mut active_media_game) = media_game.lock() {
                                    *active_media_game = game_id.clone();
                                }
                            }
                            registry.set_media_game(session_id, game_id);
                        }
                    }
                    twinpad_core::stream::StreamMsg::StreamStop { .. } => {
                        if let Some(media_game) = &self.media_game {
                            if let Ok(mut active_media_game) = media_game.lock() {
                                *active_media_game = None;
                            }
                        }
                        registry.set_media_game(session_id, None);
                    }
                    _ => {}
                }
            }
        }
        sent
    }
}

/// Dirección LAN del host para el QR (§4.1): la primera IP privada no-loopback.
fn local_addr_for_qr() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("192.168.255.255:9")?;
            Ok(s.local_addr()?.ip().to_string())
        })
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

fn bind_qr_ipc_listener(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", port))
}

/// Entrega el URI de pairing vigente y la matriz del QR por un puerto TCP
/// exclusivo en loopback (lo consume el adaptador de Cemu, CR-007).
fn run_qr_ipc_listener(
    listener: TcpListener,
    store: Arc<TokenStore<OsRandomBytes, SystemClock>>,
    games: Arc<twinpad_server::games::GameRegistry>,
) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let store = Arc::clone(&store);
        let games = Arc::clone(&games);
        std::thread::spawn(move || serve_qr_request(stream, &store, &games));
    }
}

fn serve_qr_request<R: RandomBytes, C: Clock>(
    mut stream: std::net::TcpStream,
    store: &TokenStore<R, C>,
    games: &twinpad_server::games::GameRegistry,
) {
    use std::io::{BufRead, BufReader, Write};
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
    let mut request = String::new();
    if BufReader::new(&stream).read_line(&mut request).is_err() || request.trim_end() != "GET_QR" {
        return;
    }
    let response = cemu_qr_response(store, games).to_string();
    if response.len() <= QR_IPC_RESPONSE_LIMIT {
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.write_all(b"\n");
    }
}

fn cemu_qr_response<R: RandomBytes, C: Clock>(
    store: &TokenStore<R, C>,
    games: &twinpad_server::games::GameRegistry,
) -> serde_json::Value {
    let current = store.ensure_fresh_qr();
    match twinpad_server::qr_render::encode_matrix(&current.qr_uri) {
        Ok(modules) => serde_json::json!({
            "uri": current.qr_uri,
            "modules": modules,
            "cemu_live": games.has_live_game("cemu"),
        }),
        Err(_) => serde_json::json!({"error": "qr_unavailable"}),
    }
}

// ENG §6: unwrap permitido solo en tests.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::net::TcpListener;
    use twinpad_core::input::InputMsg;

    // TEST-018 — verifies SPEC-004 (§9/R2: reporte con `seq` viejo se descarta).
    fn report(seq: u32) -> InputMsg {
        report_with_buttons(seq, 0)
    }

    fn report_with_buttons(seq: u32, buttons: u16) -> InputMsg {
        let line = format!(
            "{{\"type\":\"input_report\",\"seq\":{seq},\"stick_lx\":0,\"stick_ly\":0,\"stick_rx\":0,\"stick_ry\":0,\"dpad\":8,\"buttons\":{buttons},\"trigger_l2\":0,\"trigger_r2\":0,\"touch_x\":0,\"touch_y\":0,\"touch_pressed\":false}}"
        );
        InputMsg::decode(&line).unwrap()
    }

    // TEST-0149 — verifies SPEC-003 §3 (CR-074): el par `0/0` del drawer
    // «Nativa» atraviesa `parse_video_config` sin clamp como centinela de
    // NATIVO y el servidor lo reenvía literal a Cemu; los valores fuera de
    // rango siguen clampceados (16–3840×16–2160) como en CR-030.
    // TEST-0253 — verifies SPEC-003 §4.1 (CR-146): `media_route` fija la ruta
    // de medios de la sesión; `bt` desactiva el audio y una ruta desconocida
    // se descarta sin cambiar el valor vigente.
    #[test]
    fn parse_media_route_maps_lan_and_bt_and_discards_unknown() {
        assert_eq!(
            parse_media_route("{\"type\":\"media_route\",\"route\":\"lan\"}"),
            Some(true)
        );
        assert_eq!(
            parse_media_route("{\"type\":\"media_route\",\"route\":\"bt\"}"),
            Some(false)
        );
        assert_eq!(
            parse_media_route("{\"type\":\"media_route\",\"route\":\"usb\"}"),
            None
        );
        assert_eq!(parse_media_route("{\"type\":\"media_route\"}"), None);
    }

    #[test]
    fn parse_video_config_zero_is_native_sentinel_and_clamps_others() {
        use std::io::{BufRead, BufReader};

        let current = twinpad_server::video::VideoConfig::from_env();
        let native = parse_video_config(
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":12000}",
            current,
        )
        .unwrap();
        assert_eq!((native.width, native.height), (0, 0));
        assert_eq!(native.bitrate_kbps, 12_000);

        // Reenvío literal del 0/0 a la conexión de Cemu (patrón de TEST-068).
        let registry = twinpad_server::games::GameRegistry::new();
        let game_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let game_client =
            std::net::TcpStream::connect(game_listener.local_addr().unwrap()).unwrap();
        let (game_stream, _) = game_listener.accept().unwrap();
        registry
            .register(
                twinpad_core::game::GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec![],
                },
                game_stream,
            )
            .unwrap();
        assert!(registry.send_video_config("cemu", 0, 0, 12_000));
        let mut line = String::new();
        BufReader::new(game_client.try_clone().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert_eq!(
            line,
            "{\"type\":\"video_config\",\"w\":0,\"h\":0,\"bitrate_kbps\":12000}\n"
        );

        // Mezcla: w fuera de rango clampceado, h = 0 intacto (el adaptador
        // reinicia a nativo completo ante cualquier 0).
        let mixed =
            parse_video_config("{\"type\":\"video_config\",\"w\":5000,\"h\":0}", current).unwrap();
        assert_eq!((mixed.width, mixed.height), (3840, 0));

        // Valores normales clampceados como antes (CR-030).
        let clamped =
            parse_video_config("{\"type\":\"video_config\",\"w\":5000,\"h\":4000}", current)
                .unwrap();
        assert_eq!((clamped.width, clamped.height), (3840, 2160));
    }

    // TEST-037 — verifies selected game's PCM is forwarded as audio_start/chunk.
    #[test]
    fn selected_game_audio_is_forwarded_to_the_session() {
        use std::io::BufRead;
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(1)))
            .unwrap();
        let (server, _) = listener.accept().unwrap();
        let games = Arc::new(twinpad_server::games::GameRegistry::new());
        let game_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let game_client =
            std::net::TcpStream::connect(game_listener.local_addr().unwrap()).unwrap();
        let (game_stream, _) = game_listener.accept().unwrap();
        games
            .register(
                twinpad_core::game::GameInfo {
                    game_id: "pacdemo".into(),
                    game_name: "Pac Demo".into(),
                    capabilities: vec!["audio".into()],
                },
                game_stream,
            )
            .unwrap();
        assert!(games.start_audio("pacdemo", 48_000, 2));
        assert!(games.push_audio("pacdemo", vec![7; 16]));
        let selected = Arc::new(std::sync::Mutex::new(Some("pacdemo".to_string())));
        let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let handle = spawn_game_audio_forwarding(
            Arc::clone(&games),
            Some(server),
            Arc::new(SessionWriter::default()),
            SessionWriteLock::default(),
            selected,
            Arc::clone(&running),
            Arc::new(std::sync::atomic::AtomicBool::new(true)),
        )
        .unwrap();
        let mut reader = std::io::BufReader::new(client);
        let mut start_line = String::new();
        let mut chunk_line = String::new();
        reader.read_line(&mut start_line).unwrap();
        reader.read_line(&mut chunk_line).unwrap();
        assert!(matches!(
            twinpad_core::audio::AudioMsg::decode(start_line.trim_end()),
            Ok(twinpad_core::audio::AudioMsg::AudioStart {
                rate: 48_000,
                channels: 2,
                ..
            })
        ));
        assert!(matches!(
            twinpad_core::audio::AudioMsg::decode(chunk_line.trim_end()),
            Ok(twinpad_core::audio::AudioMsg::AudioChunk { seq: 0, .. })
        ));
        running.store(false, std::sync::atomic::Ordering::Release);
        handle.join().unwrap();
        drop(game_client);
    }

    // TEST-0257 — verifies SPEC-005 §7 (CR-146): con `media_route=bt` el
    // Servidor no emite audio para la sesión; al volver a LAN, el stream
    // arranca con su `audio_start` y el primer chunk.
    #[test]
    fn bt_route_suppresses_audio_until_lan() {
        use std::io::BufRead;
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_millis(200)))
            .unwrap();
        let (server, _) = listener.accept().unwrap();
        let games = Arc::new(twinpad_server::games::GameRegistry::new());
        let game_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let game_client =
            std::net::TcpStream::connect(game_listener.local_addr().unwrap()).unwrap();
        let (game_stream, _) = game_listener.accept().unwrap();
        games
            .register(
                twinpad_core::game::GameInfo {
                    game_id: "pacdemo".into(),
                    game_name: "Pac Demo".into(),
                    capabilities: vec!["audio".into()],
                },
                game_stream,
            )
            .unwrap();
        assert!(games.start_audio("pacdemo", 48_000, 2));
        assert!(games.push_audio("pacdemo", vec![7; 16]));
        let selected = Arc::new(std::sync::Mutex::new(Some("pacdemo".to_string())));
        let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let media_lan = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let handle = spawn_game_audio_forwarding(
            Arc::clone(&games),
            Some(server),
            Arc::new(SessionWriter::default()),
            SessionWriteLock::default(),
            selected,
            Arc::clone(&running),
            Arc::clone(&media_lan),
        )
        .unwrap();

        // Ruta BT: nada cruza hacia el teléfono (el read vence sin datos).
        let mut reader = std::io::BufReader::new(client.try_clone().unwrap());
        let mut silence = String::new();
        assert!(
            reader.read_line(&mut silence).is_err(),
            "audio emitido en ruta BT"
        );

        // La app vuelve a declarar LAN: el audio arranca con start + chunk.
        media_lan.store(true, std::sync::atomic::Ordering::Release);
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(1)))
            .unwrap();
        let mut start_line = String::new();
        let mut chunk_line = String::new();
        reader.read_line(&mut start_line).unwrap();
        reader.read_line(&mut chunk_line).unwrap();
        assert!(matches!(
            twinpad_core::audio::AudioMsg::decode(start_line.trim_end()),
            Ok(twinpad_core::audio::AudioMsg::AudioStart {
                rate: 48_000,
                channels: 2,
                ..
            })
        ));
        assert!(matches!(
            twinpad_core::audio::AudioMsg::decode(chunk_line.trim_end()),
            Ok(twinpad_core::audio::AudioMsg::AudioChunk { seq: 0, .. })
        ));
        running.store(false, std::sync::atomic::Ordering::Release);
        handle.join().unwrap();
        drop(game_client);
    }

    // TEST-040 — verifies video priority over queued audio at message boundaries.
    #[test]
    fn session_writer_sends_video_before_queued_audio() {
        use twinpad_server::video::FrameSink;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (server, _) = listener.accept().unwrap();
        let writer = Arc::new(SessionWriter::default());
        let lock = SessionWriteLock::default();
        let selected = Arc::new(std::sync::Mutex::new(None));
        let mut audio = StreamSink {
            inner: server.try_clone().unwrap(),
            lock: lock.clone(),
            priority: Arc::clone(&writer),
            is_video: false,
            selected_game: Arc::clone(&selected),
            media_game: None,
            registry: None,
            session_id: None,
        };
        let mut video = StreamSink {
            inner: server,
            lock,
            priority: Arc::clone(&writer),
            is_video: true,
            selected_game: selected,
            media_game: None,
            registry: None,
            session_id: None,
        };
        writer
            .video_waiting
            .store(true, std::sync::atomic::Ordering::Release);
        let audio_send = std::thread::spawn(move || audio.send_line("audio_chunk"));
        while writer.audio_queue.lock().unwrap().is_empty() {
            std::thread::yield_now();
        }
        assert!(video.send_line("video_frame"));
        assert!(audio_send.join().unwrap());

        let mut reader = std::io::BufReader::new(client);
        let mut first = String::new();
        let mut second = String::new();
        reader.read_line(&mut first).unwrap();
        reader.read_line(&mut second).unwrap();
        assert_eq!(first.trim_end(), "video_frame");
        assert_eq!(second.trim_end(), "audio_chunk");
    }

    // TEST-052 — verifies SPEC-004/006: session input is retained and polled through SDK.
    #[test]
    fn selected_plugin_receives_initial_and_latest_input_snapshot_via_sdk_polling() {
        use std::io::{BufRead, BufReader};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let registry = Arc::new(twinpad_server::games::GameRegistry::new());
        let addr = listener.local_addr().unwrap();
        let retained_snapshot = Arc::new(std::sync::Mutex::new(Some(report(1).encode().unwrap())));
        let snapshot_for_server = Arc::clone(&retained_snapshot);
        let games = Arc::clone(&registry);
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(socket.try_clone().unwrap());
            let mut announce = String::new();
            reader.read_line(&mut announce).unwrap();
            let twinpad_core::game::GameMsg::GameAnnounce { game } =
                twinpad_core::game::GameMsg::decode(announce.trim_end()).unwrap()
            else {
                panic!("SDK must announce before accepting session input");
            };
            games.register(game, socket.try_clone().unwrap()).unwrap();
            // No reply is sent during the SDK's announcement-rejection probe.
            std::thread::sleep(std::time::Duration::from_millis(600));
            let first = snapshot_for_server.lock().unwrap().clone().unwrap();
            assert!(games.send_input_snapshot("polltest", &first));
            let second = report_with_buttons(2, 1).encode().unwrap();
            assert!(games.retain_and_send_input(Some("polltest"), &second));
        });

        let config = twinpad_sdk::GameConfig::new(
            "polltest",
            "Polling test",
            vec!["input_consumption".into()],
        )
        .unwrap();
        let game = twinpad_sdk::TwinpadGame::announce_on(addr, config).unwrap();
        server.join().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while !matches!(
            game.poll_input(),
            Some(InputMsg::InputReport { seq: 2, .. })
        ) && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(matches!(
            game.poll_input(),
            Some(InputMsg::InputReport {
                seq: 2,
                buttons: 1,
                ..
            })
        ));
    }

    // TEST-083 — verifies SPEC-004/CR-021 touch fields and timestamped inertial motion wire contract.
    #[test]
    fn accepted_input_report_roundtrips_for_cemu_ipc() {
        let msg = twinpad_core::input::InputMsg::InputReport {
            seq: 3,
            stick_lx: 0,
            stick_ly: 0,
            stick_rx: 0,
            stick_ry: 0,
            dpad: twinpad_core::input::DPAD_NEUTRAL,
            buttons: 1,
            trigger_l2: 0,
            trigger_r2: 0,
            motion: Some(twinpad_core::input::MotionSample {
                timestamp_us: 456_789,
                accel: [1.0, -2.0, 9.8066],
                gyro: [0.1, -0.2, 0.3],
            }),
            touch_x: 65535,
            touch_y: 123,
            touch_pressed: true,
            player: None,
        };
        let line = msg.encode().unwrap();
        assert_eq!(twinpad_core::input::InputMsg::decode(&line).unwrap(), msg);
        assert!(line.contains("\"touch_pressed\":true"));
        assert!(line.contains("\"motion\":{\"timestamp_us\":456789,"));
    }

    // TEST-042 — verifies CR-005: solo el primer dispositivo controla Cemu hasta desconexión.
    #[test]
    fn first_session_keeps_control_until_disconnect() {
        let owner = std::sync::Mutex::new(None);
        let first = twinpad_core::SessionId([1; 16]);
        let second = twinpad_core::SessionId([2; 16]);
        assert!(claim_input_owner(&owner, first));
        assert!(!claim_input_owner(&owner, second));
        release_input_owner(&owner, second);
        assert!(!claim_input_owner(&owner, second));
        release_input_owner(&owner, first);
        assert!(claim_input_owner(&owner, second));
    }

    // TEST-047 — verifies the current Pairing URI and QR modules over loopback.
    #[test]
    fn cemu_qr_ipc_returns_current_uri_and_matrix_only_on_loopback() {
        struct TestRng;
        impl RandomBytes for TestRng {
            fn fill(&self, buf: &mut [u8]) {
                buf.fill(0x2a);
            }
        }
        struct TestClock;
        impl Clock for TestClock {
            fn now_ms(&self) -> u64 {
                42_000
            }
        }
        let store = Arc::new(TokenStore::new(
            TestRng,
            TestClock,
            "192.168.1.8".into(),
            8420,
        ));
        let games = Arc::new(twinpad_server::games::GameRegistry::new());
        let listener = bind_qr_ipc_listener(0).unwrap();
        assert!(listener.local_addr().unwrap().ip().is_loopback());
        let address = listener.local_addr().unwrap();
        let server_store = Arc::clone(&store);
        let server_games = Arc::clone(&games);
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            serve_qr_request(stream, &server_store, &server_games);
        });
        let mut client = std::net::TcpStream::connect(address).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .unwrap();
        use std::io::{BufRead, Write};
        client.write_all(b"GET_QR\n").unwrap();
        let mut response = String::new();
        std::io::BufReader::new(client)
            .read_line(&mut response)
            .unwrap();
        server.join().unwrap();

        let response: serde_json::Value = serde_json::from_str(response.trim_end()).unwrap();
        let current = store.ensure_fresh_qr();
        assert_eq!(response["uri"], current.qr_uri);
        assert_eq!(response["cemu_live"], false);
        assert_eq!(
            response["modules"],
            serde_json::json!(twinpad_server::qr_render::encode_matrix(&current.qr_uri).unwrap())
        );
        assert!(twinpad_core::qr::parse(response["uri"].as_str().unwrap()).is_ok());
    }

    // TEST-050 — verifies SPEC-006/CR-009: Cemu registration is reported before QR pairing.
    #[test]
    fn cemu_qr_reports_adapter_registration_before_pairing() {
        struct TestRng;
        impl RandomBytes for TestRng {
            fn fill(&self, buf: &mut [u8]) {
                buf.fill(0x2a);
            }
        }
        struct TestClock;
        impl Clock for TestClock {
            fn now_ms(&self) -> u64 {
                42_000
            }
        }
        let store = TokenStore::new(TestRng, TestClock, "192.168.1.8".into(), 8420);
        let games = twinpad_server::games::GameRegistry::new();
        assert_eq!(cemu_qr_response(&store, &games)["cemu_live"], false);

        let game_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let game_client =
            std::net::TcpStream::connect(game_listener.local_addr().unwrap()).unwrap();
        let (game_stream, _) = game_listener.accept().unwrap();
        games
            .register(
                twinpad_core::game::GameInfo {
                    game_id: "cemu".into(),
                    game_name: "Cemu".into(),
                    capabilities: vec!["second_screen".into(), "audio".into()],
                },
                game_stream,
            )
            .unwrap();
        assert_eq!(cemu_qr_response(&store, &games)["cemu_live"], true);
        drop(game_client);
    }

    #[test]
    fn first_report_is_accepted() {
        assert_eq!(apply_seq_filter(None, &report(0)), Some(0));
    }

    #[test]
    fn greater_seq_is_accepted() {
        assert_eq!(apply_seq_filter(Some(3), &report(4)), Some(4));
    }

    #[test]
    fn stale_or_repeated_seq_is_dropped() {
        assert_eq!(apply_seq_filter(Some(5), &report(5)), Some(5));
        assert_eq!(apply_seq_filter(Some(5), &report(2)), Some(5));
    }
}
