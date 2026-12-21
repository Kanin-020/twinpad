//! Página HTTP de gestión del Servidor PC (SPEC-010 W2/W3/W4/W6/W8, CR-061).
//!
//! HTTP artesanal sobre `std::net` (sin framework web, DES-005 §1), servido
//! EXCLUSIVAMENTE en loopback (W6): el listener se ata a `127.0.0.1` y, por
//! defensa en profundidad, la conexión cuyo peer no sea loopback se dropea
//! antes de leer la petición. La página muestra el QR vigente como SVG, el
//! URI copiable, el estado del servidor (sesiones activas, juegos
//! compatibles) y las configs de video vigentes del encoder del Plugin; el
//! botón «Detener servidor» activa el flag compartido de parada (W4).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Cierre de petición HTTP: máximo de bytes que leemos por petición (la
/// página es un recurso propio, no un servicio abierto: acotado).
const MAX_REQUEST_BYTES: usize = 8 * 1024;

/// Puerto local de la página (SPEC-010: 8430 por defecto, configurable por
/// argumento desde `main.rs`; fuera de los puertos de sesión/IPC 8420–8426).
pub const PORT: u16 = 8430;

/// UI estática inyectada en tiempo de compilación (CR-063 0.2.1): el markup
/// vive en `server/ui/index.html` y la hoja en `server/ui/styles.css`; los
/// tokens `__*__` de la plantilla los sustituye `render_page` con los datos
/// vivos de la consulta (sin `format!`: el CSS no tendría que escapar llaves).
const PAGE_TEMPLATE: &str = include_str!("../ui/index.html");
const PAGE_STYLE: &str = include_str!("../ui/styles.css");

/// Inyección de estado para la página (los efectos viven en `main.rs`).
pub struct UiDeps {
    /// URI de vinculación VIGENTE al momento de la consulta con los ms
    /// restantes de validez del token (W8/W9: `current_uri` se consulta
    /// UNA sola vez por petición de página, y una por `GET /qr`; CR-073
    /// reutiliza el ciclo R7: regeneración si el token de 300 s venció).
    pub current_uri: Box<dyn Fn() -> (String, u64) + Send + Sync>,
    /// Rotación a demanda del operador («Regenerar QR», CR-073 0.2.0):
    /// INVALIDA el token vigente y emite uno nuevo (tokens::rotate_qr);
    /// cada llamada es una rotación (el botón consume la primera).
    pub rotate_uri: Box<dyn Fn() -> (String, u64) + Send + Sync>,
    /// Número de sesiones activas (W2: estado del servidor).
    pub session_count: Box<dyn Fn() -> usize + Send + Sync>,
    /// Catálogo de juegos compatibles, en orden (W2).
    pub games: Box<dyn Fn() -> Vec<String> + Send + Sync>,
    /// (ancho, alto, bitrate) vigentes del encoder del Plugin (W2).
    pub video_config: Box<dyn Fn() -> (u32, u32, u32) + Send + Sync>,
    /// Flag compartido de parada con gracia (W4).
    pub shutdown: Arc<AtomicBool>,
    /// Carpeta de datos fija (SPEC-010), solo informativa en la página.
    pub data_dir: Box<dyn Fn() -> String + Send + Sync>,
    /// Revoca un dispositivo emparejado por su session_id (base64url); `false` si no existía (CR-094).
    pub revoke_device: Box<dyn Fn(&str) -> bool + Send + Sync>,
    /// Estado del autoarranque XDG (W5): el MISMO desktop entry que conmutan
    /// el menú del tray y el QAM de Decky.
    pub autostart_on: Box<dyn Fn() -> bool + Send + Sync>,
    /// Conmuta el autoarranque; `Err` con el mensaje de E5 (el estado no cambia).
    pub set_autostart: Box<dyn Fn(bool) -> Result<(), String> + Send + Sync>,
    /// Mando virtual DualSense visible para el SO/Steam (W10, CR-114).
    pub virtual_pad_on: Box<dyn Fn() -> bool + Send + Sync>,
    /// Conmuta el mando virtual; `Err` con el motivo si `/dev/uhid` no
    /// está disponible (el estado no cambia, W10/E9).
    pub set_virtual_pad: Box<dyn Fn(bool) -> Result<(), String> + Send + Sync>,
}

pub(crate) enum RequestOutcome {
    Served,
    StopRequested,
}

/// Bucle del hilo webui: una conexión por petición, corto y acotado. Nunca
/// aborta el proceso: un fallo por conexión solo descarta esa petición
/// (W7 fail-soft se extiende a toda la superficie local).
pub fn run_webui_listener(listener: TcpListener, deps: Arc<UiDeps>) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let deps = Arc::clone(&deps);
        std::thread::spawn(move || match handle_connection(&mut stream, &deps) {
            RequestOutcome::Served => {}
            RequestOutcome::StopRequested => {
                println!("Twinpad: parada solicitada desde la interfaz local (CR-061, W4).");
            }
        });
    }
}

/// Sirve UNA conexión; devuelve si la petición activó la parada. Las
/// conexiones desde peers no-loopback se dropean sin contestar (W6).
pub(crate) fn handle_connection(stream: &mut TcpStream, deps: &UiDeps) -> RequestOutcome {
    let loopback = std::net::IpAddr::from([127, 0, 0, 1]);
    if !stream
        .peer_addr()
        .map(|addr| addr.ip() == loopback)
        .unwrap_or(false)
    {
        // Sin contestar: la página no existe fuera del propio PC (W6).
        return RequestOutcome::Served;
    }
    // S2: leer hasta el fin de cabeceras (una petición puede llegar
    // fragmentada); el timeout de lectura acota la espera.
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    while buf.len() < MAX_REQUEST_BYTES && !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    if buf.is_empty() {
        return RequestOutcome::Served;
    }
    // Leer el cuerpo hasta Content-Length, por si llega en otro paquete.
    if let Some(header_end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
        let body_len = content_length(&buf[..header_end])
            .unwrap_or(0)
            .min(MAX_REQUEST_BYTES);
        while buf.len() < header_end + 4 + body_len {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
    }
    let request = String::from_utf8_lossy(&buf);
    if !is_local_request(&request) {
        // S1: otra web (DNS rebinding, Origin ajeno o cross-site) no puede
        // leer la página ni disparar `/stop` o `/qr/rotate`.
        respond(
            stream,
            "403 Forbidden",
            "text/plain; charset=utf-8",
            "Petición no local.",
        );
        return RequestOutcome::Served;
    }
    let Some(request_line) = request.lines().next() else {
        return RequestOutcome::Served;
    };
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    let path = path.split('?').next().unwrap_or(path);
    if method == "POST" && path == "/autostart" {
        // W5 en la página: instala/elimina el desktop entry. Misma regla S1
        // que el resto de acciones con efecto.
        if !has_action_header(&request) {
            respond(
                stream,
                "403 Forbidden",
                "text/plain; charset=utf-8",
                "Falta X-Twinpad-Action.",
            );
            return RequestOutcome::Served;
        }
        let body = request.split("\r\n\r\n").nth(1).unwrap_or("");
        let enabled = form_value(body, "enabled").as_deref() == Some("1");
        match (deps.set_autostart)(enabled) {
            Ok(()) => respond(stream, "204 No Content", "text/plain; charset=utf-8", ""),
            // E5: el fallo se devuelve a quien llama; el estado no cambia.
            Err(error) => respond(
                stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                &error,
            ),
        }
        return RequestOutcome::Served;
    }
    if method == "POST" && path == "/virtual-pad" {
        // W10 (CR-114): enciende/apaga el DualSense virtual del servidor.
        if !has_action_header(&request) {
            respond(
                stream,
                "403 Forbidden",
                "text/plain; charset=utf-8",
                "Falta X-Twinpad-Action.",
            );
            return RequestOutcome::Served;
        }
        let body = request.split("\r\n\r\n").nth(1).unwrap_or("");
        let enabled = form_value(body, "enabled").as_deref() == Some("1");
        match (deps.set_virtual_pad)(enabled) {
            Ok(()) => respond(stream, "204 No Content", "text/plain; charset=utf-8", ""),
            // E9: sin /dev/uhid el estado no cambia y el motivo va a la página.
            Err(error) => respond(
                stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                &error,
            ),
        }
        return RequestOutcome::Served;
    }
    if method == "POST" && path == "/devices/revoke" {
        // CR-094: revoca un dispositivo emparejado (solo con cabecera de acción, S1).
        if !has_action_header(&request) {
            respond(
                stream,
                "403 Forbidden",
                "text/plain; charset=utf-8",
                "Falta X-Twinpad-Action.",
            );
            return RequestOutcome::Served;
        }
        let body = request.split("\r\n\r\n").nth(1).unwrap_or("");
        let id = form_value(body, "id").unwrap_or_default();
        if (deps.revoke_device)(&id) {
            respond(stream, "204 No Content", "text/plain; charset=utf-8", "");
        } else {
            respond(
                stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                "Dispositivo no encontrado.",
            );
        }
        return RequestOutcome::Served;
    }
    if method != "GET" {
        respond(stream, "405 Method Not Allowed", "text/plain", "Solo GET.");
        return RequestOutcome::Served;
    }
    if matches!(path, "/stop" | "/qr/rotate") && !has_action_header(&request) {
        // S1 (CSRF): las acciones que cambian estado exigen una cabecera que
        // un enlace o <img> de otra web no puede enviar sin preflight CORS.
        respond(
            stream,
            "403 Forbidden",
            "text/plain; charset=utf-8",
            "Falta X-Twinpad-Action.",
        );
        return RequestOutcome::Served;
    }
    match path {
        "/" => {
            let page = render_page(deps);
            respond(stream, "200 OK", "text/html; charset=utf-8", &page);
            RequestOutcome::Served
        }
        "/qr" => {
            // W9 (CR-073): vencimiento del QR vigente para el contador y
            // la regeneración sin recargar; misma frescura por consulta
            // que la página (W8). Sin SVG renderizable → 503 fail-soft.
            let (uri, ttl_ms) = (deps.current_uri)();
            match qr_payload(&uri, ttl_ms, (deps.autostart_on)()) {
                Some(body) => {
                    respond(stream, "200 OK", "application/json; charset=utf-8", &body);
                }
                None => {
                    respond(
                        stream,
                        "503 Service Unavailable",
                        "text/plain; charset=utf-8",
                        "QR no renderizable; se conserva el vigente en pantalla.",
                    );
                }
            }
            RequestOutcome::Served
        }
        "/qr/rotate" => {
            // W9 manual (CR-073 0.2.0): «Regenerar QR» ROTA el token —
            // invalida el vigente no consumido y emite uno nuevo de
            // inmediato (tokens::rotate_qr); el UI lo muestra SIN recargar.
            let (uri, ttl_ms) = (deps.rotate_uri)();
            match qr_payload(&uri, ttl_ms, (deps.autostart_on)()) {
                Some(body) => {
                    respond(stream, "200 OK", "application/json; charset=utf-8", &body);
                }
                None => {
                    respond(
                        stream,
                        "503 Service Unavailable",
                        "text/plain; charset=utf-8",
                        "QR no renderizable; se conserva el vigente en pantalla.",
                    );
                }
            }
            RequestOutcome::Served
        }
        "/stop" => {
            // W4: el flag compartido se activa en el propio handler (única
            // vía de parada: página, tray y tests comparten el mismo flag).
            deps.shutdown.store(true, Ordering::Release);
            respond(
                stream,
                "200 OK",
                "text/plain; charset=utf-8",
                "Servidor Twinpad detenido. Ya no se aceptan nuevas sesiones.",
            );
            RequestOutcome::StopRequested
        }
        _ => {
            respond(stream, "404 Not Found", "text/plain", "Sin recurso.");
            RequestOutcome::Served
        }
    }
}

/// Valor de un campo `application/x-www-form-urlencoded` (`+` y `%XX`).
fn form_value(body: &str, key: &str) -> Option<String> {
    body.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        (name == key).then(|| percent_decode(value))
    })
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(byte) => {
                        out.push(byte);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            other => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// S1 (SPEC-010 W6): ¿la petición viene de la propia página local? Exige
/// `Host` loopback (sin esto un dominio resuelto a 127.0.0.1 leería la página),
/// `Origin` loopback si existe, y `Sec-Fetch-Site` none/same-origin si existe
/// (bloquea `<img src=…/stop>` de otra web). Clientes no-navegador (Decky)
/// envían `Host` y ninguna de las otras dos.
fn is_local_request(request: &str) -> bool {
    let mut host = None;
    let mut origin = None;
    let mut fetch_site = None;
    for line in request.lines().skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "host" => host = Some(value),
            "origin" => origin = Some(value),
            "sec-fetch-site" => fetch_site = Some(value),
            _ => {}
        }
    }
    host.is_some_and(loopback_host_port)
        && origin.is_none_or(|o| o.strip_prefix("http://").is_some_and(loopback_host_port))
        && fetch_site.is_none_or(|s| matches!(s, "none" | "same-origin"))
}

/// Cabecera personalizada que exigen las acciones (`/stop`, `/qr/rotate`).
/// Valor de `Content-Length` en las cabeceras (CR-093: lectura completa del cuerpo POST).
fn content_length(headers: &[u8]) -> Option<usize> {
    String::from_utf8_lossy(headers).lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse().ok())
            .flatten()
    })
}

fn has_action_header(request: &str) -> bool {
    request.lines().skip(1).any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.trim().eq_ignore_ascii_case("x-twinpad-action") && value.trim() == "1"
        })
    })
}

/// `127.0.0.1[:puerto]` o `localhost[:puerto]`.
fn loopback_host_port(host_port: &str) -> bool {
    let host = host_port
        .rsplit_once(':')
        .map_or(host_port, |(name, _)| name);
    matches!(host, "127.0.0.1" | "localhost")
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

/// Compone la página (W2): QR SVG + URI copiable + estado + configs +
/// acción de parada. El QR y el URI provienen del MISMO token de la
/// respuesta (W8: `current_uri` se consulta UNA sola vez aquí). El
/// contador inicial (W9) se calcula server-side para renderizar sin JS.
pub fn render_page(deps: &UiDeps) -> String {
    let (uri, ttl_ms) = (deps.current_uri)();
    let sessions = (deps.session_count)();
    let games = (deps.games)();
    let (width, height, bitrate) = (deps.video_config)();
    let autostart_on = (deps.autostart_on)();
    let (autostart_state, autostart_action, autostart_flag) = if autostart_on {
        ("Activado", "Desactivar", "true")
    } else {
        ("Desactivado", "Activar", "false")
    };
    let pad_on = (deps.virtual_pad_on)();
    let (pad_state, pad_action, pad_flag) = if pad_on {
        ("Activado", "Desactivar mando virtual", "true")
    } else {
        ("Desactivado", "Activar mando virtual", "false")
    };
    // CR-226/CR-228: ambos backends exponen un DualSense (VID 054C:0CE6);
    // cambia la dependencia que lo respalda (VIIPER+usbip-win2 en Windows,
    // /dev/uhid en Linux).
    let (pad_label_es, pad_label_en, pad_note_es, pad_note_en) = if cfg!(windows) {
        (
            "Mando virtual (DualSense):",
            "Virtual controller (DualSense):",
            "Este PC y Steam lo ven como un DualSense (VID 054C:0CE6); requiere VIIPER y usbip-win2.",
            "This PC and Steam see it as a DualSense (VID 054C:0CE6); needs VIIPER and usbip-win2.",
        )
    } else {
        (
            "Mando virtual (DualSense):",
            "Virtual controller (DualSense):",
            "Este PC y Steam lo ven como un DualSense (VID 054C:0CE6); requiere /dev/uhid.",
            "This PC and Steam see it as a DualSense (VID 054C:0CE6); needs /dev/uhid.",
        )
    };
    let qr_svg = qr_svg(&uri)
        .unwrap_or_else(|| "<p>(QR no renderizable; usa el URI copiable de abajo)</p>".to_string());
    let games_list = if games.is_empty() {
        "<li>— sin juegos compatibles ahora mismo —</li>".to_string()
    } else {
        games.iter().map(|id| format!("<li>{id}</li>")).collect()
    };
    PAGE_TEMPLATE
        .replace("__PAGE_STYLE__", PAGE_STYLE)
        .replace("__QR_SVG__", &qr_svg)
        .replace("__URI__", &html_escape(&uri))
        .replace("__TTL_CLOCK__", &mmss(ttl_ms))
        .replace("__TTL_MS__", &ttl_ms.to_string())
        .replace("__SESSIONS__", &sessions.to_string())
        .replace("__GAMES__", &games_list)
        .replace("__DATA_DIR__", &html_escape(&(deps.data_dir)()))
        .replace("__WIDTH__", &width.to_string())
        .replace("__HEIGHT__", &height.to_string())
        .replace("__BITRATE__", &bitrate.to_string())
        .replace("__AUTOSTART_STATE__", autostart_state)
        .replace("__AUTOSTART_ACTION__", autostart_action)
        .replace("__AUTOSTART_ENABLED__", autostart_flag)
        .replace("__PAD_LABEL_ES__", pad_label_es)
        .replace("__PAD_LABEL_EN__", pad_label_en)
        .replace("__PAD_NOTE_ES__", pad_note_es)
        .replace("__PAD_NOTE_EN__", pad_note_en)
        .replace("__PAD_STATE__", pad_state)
        .replace("__PAD_ACTION__", pad_action)
        .replace("__PAD_ENABLED__", pad_flag)
}

/// Carga del vencimiento (CR-073 W9): JSON con el URI vigente, los ms
/// restantes y el SVG del MISMO token (W8); el cliente sustituye QR y
/// casilla juntos, nunca desincronizados. `None` si el SVG no es
/// renderizable (→ 503 en la ruta).
fn qr_payload(uri: &str, ttl_ms: u64, autostart: bool) -> Option<String> {
    let svg = qr_svg(uri)?;
    Some(format!(
        "{{\"uri\":{uri_json},\"ttl_ms\":{ttl_ms},\"svg\":{svg_json},\"autostart\":{autostart}}}",
        uri_json = json_string(uri),
        svg_json = json_string(&svg),
    ))
}

/// Escapa `& < > " '` para insertar texto en contenido HTML (W2).
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Escape JSON mínimo (ENG §6: sin dependencias nuevas): el SVG contiene
/// comillas y el URI puede contener caracteres reservados de JSON.
fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Contador inicial en mm:ss (techo de segundos; `0…59999 ms` → «01:00»:
/// el siguiente tick de 500 ms del cliente muestra el restante real).
fn mmss(ms: u64) -> String {
    let seconds = ms.div_ceil(1000);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// QR de `uri` como `<svg>` (DES-005 §10: reutiliza la matriz de
/// `qr_render::encode_matrix`; sin dependencias de render nuevas).
fn qr_svg(uri: &str) -> Option<String> {
    let matrix = crate::qr_render::encode_matrix(uri).ok()?;
    let size = matrix.first().map(|row| row.len()).unwrap_or(0);
    if size == 0 {
        return None;
    }
    let cell = 4u32;
    let quiet = 4u32;
    let dim = (size as u32 + 2 * quiet) * cell;
    let mut rects = String::new();
    for (y, row) in matrix.iter().enumerate() {
        for (x, module) in row.chars().enumerate() {
            if module == '1' {
                rects.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{cell}\" height=\"{cell}\"/>",
                    (x as u32 + quiet) * cell,
                    (y as u32 + quiet) * cell,
                ));
            }
        }
    }
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{dim}\" height=\"{dim}\" \
viewBox=\"0 0 {dim} {dim}\" shape-rendering=\"crispEdges\">\
<rect width=\"{dim}\" height=\"{dim}\" fill=\"white\"/>{rects}</svg>",
    ))
}

#[cfg(test)]
// ENG §6: unwrap/expect permitidos solo en tests. Los helpers de test
// (respuestas HTTP completas) se compilan bajo cfg(test).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) fn tail_once(listener: &TcpListener, deps: &UiDeps) -> RequestOutcome {
    let Ok((mut stream, _)) = listener.accept() else {
        return RequestOutcome::Served;
    };
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .ok();
    handle_connection(&mut stream, deps)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) fn response_of(listener: &TcpListener, deps: &UiDeps, request: &str) -> String {
    let addr = listener.local_addr().unwrap();
    let sender = std::thread::spawn({
        let request = request.to_string();
        move || {
            let mut stream = TcpStream::connect(addr).unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .ok();
            stream.write_all(request.as_bytes()).unwrap();
            let mut buf = Vec::new();
            let _ = stream.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        }
    });
    let outcome = tail_once(listener, deps);
    let response = sender.join().unwrap();
    if request.starts_with("GET /stop") {
        assert!(response.contains("200 OK"));
        assert!(matches!(outcome, RequestOutcome::StopRequested));
    } else {
        assert!(matches!(outcome, RequestOutcome::Served));
    }
    response
}
#[cfg(test)]
pub(crate) fn test_deps(shutdown: Arc<AtomicBool>) -> UiDeps {
    test_deps_with_autostart(shutdown, Arc::new(AtomicBool::new(false)))
}

/// Igual que `test_deps`, con un flag de autoarranque observable por el test.
#[cfg(test)]
pub(crate) fn test_deps_with_autostart(
    shutdown: Arc<AtomicBool>,
    autostart: Arc<AtomicBool>,
) -> UiDeps {
    test_deps_with_pad(shutdown, autostart, Arc::new(AtomicBool::new(false)))
}

/// Igual que `test_deps_with_autostart`, con el mando virtual observable
/// (W10, CR-114).
#[cfg(test)]
pub(crate) fn test_deps_with_pad(
    shutdown: Arc<AtomicBool>,
    autostart: Arc<AtomicBool>,
    virtual_pad: Arc<AtomicBool>,
) -> UiDeps {
    UiDeps {
        current_uri: Box::new(|| {
            // TTL fijo alto: el vencimiento real lo ejercita TokenStore
            // (TEST-009); aquí se ancla que viaja intacto por el wire.
            (
                "twinpad://v1#s=127.0.0.1&p=8420&t=eW8tMTE1YQ".to_string(),
                300_000,
            )
        }),
        session_count: Box::new(|| 2),
        games: Box::new(|| vec!["cemu".to_string()]),
        video_config: Box::new(|| (1920, 1080, 30000)),
        data_dir: Box::new(|| "/tmp/twinpad".to_string()),
        revoke_device: Box::new(|_| false),
        autostart_on: {
            let flag = Arc::clone(&autostart);
            Box::new(move || flag.load(Ordering::Relaxed))
        },
        set_autostart: Box::new(move |enabled| {
            autostart.store(enabled, Ordering::Release);
            Ok(())
        }),
        virtual_pad_on: {
            let flag = Arc::clone(&virtual_pad);
            Box::new(move || flag.load(Ordering::Relaxed))
        },
        set_virtual_pad: Box::new(move |enabled| {
            virtual_pad.store(enabled, Ordering::Release);
            Ok(())
        }),
        // Rotación simulada: cada llamada emite un token DISTINTO (la
        // semántica real de invalidación la ejercita TEST-0148).
        rotate_uri: Box::new({
            let calls = std::sync::atomic::AtomicU8::new(0);
            move || {
                let n = calls.fetch_add(1, Ordering::Relaxed);
                (
                    format!(
                        "twinpad://v1#s=127.0.0.1&p=8420&t=eW8tMTE1Y{}Q",
                        (b'A' + n) as char
                    ),
                    300_000,
                )
            }
        }),
        shutdown,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn loopback_listener() -> TcpListener {
        // W6: el listener SIEMPRE vive en loopback; en tests puerto efímero.
        TcpListener::bind(("127.0.0.1", 0)).expect("loopback libre")
    }

    /// TEST-0135 (CR-061, SPEC-010 W2/W6/W8): `GET /` en loopback responde
    /// 200 con el URI vigente EN la casilla copiable, el QR SVG del MISMO
    /// token, el conteo de sesiones, el catálogo de juegos y la
    /// resolución/bitrate del encoder.
    #[test]
    fn webui_page_renders_fresh_qr_uri_state_and_loops_back_only() {
        let listener = loopback_listener();
        let deps = test_deps(Arc::new(AtomicBool::new(false)));
        let response = response_of(
            &listener,
            &deps,
            "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        );
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        // W8: el MISMO token en la casilla copiable y asentado como QR.
        assert!(response.contains("<textarea readonly"));
        // W2: el `&` del URI va escapado como `&amp;` dentro del textarea.
        assert!(response.contains("&amp;t=eW8tMTE1YQ"));
        assert!(response.contains("<svg xmlns="));
        assert!(response.contains("viewBox="));
        // W2c/d: estado del server y configs de video.
        assert!(response.contains("Sesiones activas: 2"));
        assert!(response.contains("cemu"));
        assert!(response.contains("1920"));
        assert!(response.contains("1080"));
        assert!(response.contains("30000"));
        // W4: acción de parada disponible en la página.
        assert!(response.contains("/stop"));
    }

    /// S1: peticiones de otra web (Host ajeno, Origin ajeno o cross-site) se
    /// rechazan con 403 y no activan la parada ni rotan el QR.
    #[test]
    fn foreign_web_requests_are_rejected_without_side_effects() {
        let listener = loopback_listener();
        let shutdown = Arc::new(AtomicBool::new(false));
        let deps = test_deps(Arc::clone(&shutdown));
        for request in [
            "GET /stop HTTP/1.1\r\nHost: evil.example\r\n\r\n",
            "GET /stop HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://evil.example\r\n\r\n",
            "GET /stop HTTP/1.1\r\nHost: 127.0.0.1\r\nSec-Fetch-Site: cross-site\r\n\r\n",
            "GET /qr/rotate HTTP/1.1\r\nHost: evil.example\r\n\r\n",
            // S1 anti-CSRF: sin la cabecera de acción tampoco se para ni rota.
            "GET /stop HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
            "GET /qr/rotate HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        ] {
            let response = response_of_forbidden(&listener, &deps, request);
            assert!(response.starts_with("HTTP/1.1 403"), "{request}");
        }
        assert!(!shutdown.load(Ordering::Acquire));
    }

    #[cfg(test)]
    fn response_of_forbidden(listener: &TcpListener, deps: &UiDeps, request: &str) -> String {
        let addr = listener.local_addr().unwrap();
        let sender = std::thread::spawn({
            let request = request.to_string();
            move || {
                let mut stream = TcpStream::connect(addr).unwrap();
                stream.write_all(request.as_bytes()).unwrap();
                let mut buf = Vec::new();
                let _ = stream.read_to_end(&mut buf);
                String::from_utf8_lossy(&buf).into_owned()
            }
        });
        let outcome = tail_once(listener, deps);
        assert!(matches!(outcome, RequestOutcome::Served));
        sender.join().unwrap()
    }

    /// TEST-0136 (CR-061, SPEC-010 W4): `GET /stop` responde 200 y activa el
    /// flag compartido de parada con gracia.
    #[test]
    fn stop_request_sets_shutdown_flag_and_answers_gracefully() {
        let listener = loopback_listener();
        let shutdown = Arc::new(AtomicBool::new(false));
        let deps = test_deps(Arc::clone(&shutdown));
        let response = response_of(
            &listener,
            &deps,
            "GET /stop HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\r\n",
        );
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(shutdown.load(Ordering::Acquire));
    }

    /// TEST-0146 (CR-073, SPEC-010 W8/W9): `GET /qr` en loopback responde
    /// 200 application/json con el URI vigente, ttl_ms del token y el SVG
    /// del MISMO token (W8: desincronizar QR y casilla es imposible —
    /// misma respuesta, una sola consulta).
    #[test]
    fn qr_renewal_endpoint_serves_fresh_uri_ttl_and_same_token_svg() {
        let listener = loopback_listener();
        let deps = test_deps(Arc::new(AtomicBool::new(false)));
        let response = response_of(
            &listener,
            &deps,
            "GET /qr HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        );
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.contains("application/json"));
        // W8: el MISMO token vigente en URI y SVG (mecanizado como JSON).
        assert!(response.contains("eW8tMTE1YQ"));
        // W9: ttl_ms del token en el rango R3 (0 < ttl ≤ 300_000, aquí el
        // fixture fijo) y el SVG válido de qr_svg (el escape JSON no
        // independiza los fragmentos anclados).
        assert!(response.contains("\"ttl_ms\":300000"));
        assert!(response.contains("viewBox"));
    }

    /// TEST-0147 (CR-073 0.2.0, SPEC-010 W9 manual): `GET /qr/rotate` en
    /// loopback responde 200 con el token ROTADO (distinto por llamada);
    /// el swap sin recarga y la invalidación real son TEST-0146 (ruta) y
    /// TEST-0148 (semántica `rotate_qr`).
    #[test]
    fn qr_rotate_endpoint_serves_a_new_token_per_call() {
        let listener = loopback_listener();
        let deps = test_deps(Arc::new(AtomicBool::new(false)));
        let response_of = |request: &str| response_of(&listener, &deps, request);
        let first = response_of(
            "GET /qr/rotate HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\r\n",
        );
        let second = response_of(
            "GET /qr/rotate HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\r\n",
        );
        assert!(first.starts_with("HTTP/1.1 200 OK"));
        assert!(second.starts_with("HTTP/1.1 200 OK"));
        // Cada llamada rota: tokens distintos en el JSON (W9 manual).
        assert!(first.contains("eW8tMTE1YAQ"));
        assert!(second.contains("eW8tMTE1YBQ"));
        assert_ne!(first, second);
    }

    /// TEST-0193 (W5 en la página): `POST /autostart` exige la cabecera de
    /// acción (S1) y conmuta el autoarranque; la página refleja el estado
    /// vigente en texto y en el botón, sin recargar.
    #[test]
    fn autostart_toggle_requires_action_header_and_switches_state() {
        let listener = loopback_listener();
        let autostart = Arc::new(AtomicBool::new(false));
        let deps =
            test_deps_with_autostart(Arc::new(AtomicBool::new(false)), Arc::clone(&autostart));
        let page_off = render_page(&deps);
        assert!(page_off.contains(">Desactivado<"));
        assert!(page_off.contains(">Activar<"));

        // S1: sin cabecera de acción no hay efecto ni respuesta 2xx.
        let denied = response_of(
            &listener,
            &deps,
            "POST /autostart HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 9\r\n\r\nenabled=1",
        );
        assert!(denied.contains("403 Forbidden"), "{denied}");
        assert!(!autostart.load(Ordering::Relaxed));

        let accepted = response_of(
            &listener,
            &deps,
            "POST /autostart HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\
Content-Length: 9\r\n\r\nenabled=1",
        );
        assert!(accepted.starts_with("HTTP/1.1 204"), "{accepted}");
        assert!(autostart.load(Ordering::Relaxed));
        let page_on = render_page(&deps);
        assert!(page_on.contains(">Activado<"));
        assert!(page_on.contains(">Desactivar<"));
        assert!(page_on.contains("var autostartOn = true;"));
        // Ningún token de plantilla queda sin sustituir.
        assert!(!page_on.contains("__AUTOSTART"));

        // Y vuelta: `enabled=0` elimina la entrada (idempotente).
        let cleared = response_of(
            &listener,
            &deps,
            "POST /autostart HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\
Content-Length: 9\r\n\r\nenabled=0",
        );
        assert!(cleared.starts_with("HTTP/1.1 204"), "{cleared}");
        assert!(!autostart.load(Ordering::Relaxed));
    }

    /// TEST-0204 (W10, CR-114): `POST /virtual-pad` exige la cabecera de
    /// acción y conmuta el mando virtual; la página refleja el estado y el
    /// botón sin recargar, y un fallo de `/dev/uhid` (E9) se propaga como
    /// error sin cambiar el estado.
    #[test]
    fn virtual_pad_toggle_requires_action_header_and_switches_state() {
        let listener = loopback_listener();
        let pad = Arc::new(AtomicBool::new(false));
        let deps = test_deps_with_pad(
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
            Arc::clone(&pad),
        );
        let page_off = render_page(&deps);
        assert!(page_off.contains("Mando virtual (DualSense):"));
        assert!(page_off.contains("Activar mando virtual"));
        assert!(page_off.contains("var padOn = false;"));
        assert!(!page_off.contains("__PAD"));

        // S1: sin cabecera de acción no hay efecto.
        let denied = response_of(
            &listener,
            &deps,
            "POST /virtual-pad HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 9\r\n\r\nenabled=1",
        );
        assert!(denied.contains("403 Forbidden"), "{denied}");
        assert!(!pad.load(Ordering::Relaxed));

        let accepted = response_of(
            &listener,
            &deps,
            "POST /virtual-pad HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\
Content-Length: 9\r\n\r\nenabled=1",
        );
        assert!(accepted.starts_with("HTTP/1.1 204"), "{accepted}");
        assert!(pad.load(Ordering::Relaxed));
        let page_on = render_page(&deps);
        assert!(page_on.contains("Desactivar mando virtual"));
        assert!(page_on.contains("var padOn = true;"));

        // E9: sin `/dev/uhid` el manager devuelve el motivo y no cambia nada.
        let mut failing = test_deps_with_pad(
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        failing.set_virtual_pad = Box::new(|_| {
            Err("el mando virtual DualSense solo está disponible en Linux (/dev/uhid)".to_string())
        });
        let error = response_of(
            &listener,
            &failing,
            "POST /virtual-pad HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\
Content-Length: 9\r\n\r\nenabled=1",
        );
        assert!(error.contains("500 Internal Server Error"), "{error}");
        assert!(error.contains("/dev/uhid"));

        let cleared = response_of(
            &listener,
            &deps,
            "POST /virtual-pad HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Twinpad-Action: 1\r\n\
Content-Length: 9\r\n\r\nenabled=0",
        );
        assert!(cleared.starts_with("HTTP/1.1 204"), "{cleared}");
        assert!(!pad.load(Ordering::Relaxed));
    }
}
