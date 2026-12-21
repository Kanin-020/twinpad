# DES-005 — Diseño de la interfaz local del Servidor PC (SPEC-010)

| | |
|---|---|
| ID | DES-005 |
| Title | Interfaz local del Servidor PC: tray + página HTTP loopback |
| Version | 0.14.0 |
| Status | `Approved` (CR-061; CR-063 apertura en webview del sistema; CR-129 menú simplificado; CR-154 distribución de la página; CR-221 bandeja de Windows; CR-224 superficies y métricas de Windows; CR-226 etiquetas del mando virtual por plataforma; CR-227 paquete Windows con ViGEmBus; CR-228 mando virtual DualSense por VIIPER; CR-229 icono y metadatos del ejecutable Windows; CR-230 aviso de permisos y elevación con editor Kanin) |
| Owner | Eng lead |
| Realizes | SPEC-010 (full) |
| Depends on | DES-001, ADR-010 |
| Last updated | 2026-12-21 |

## 1. Overview

Dos componentes nuevos en el adaptador ejecutable del Servidor PC
(crate `twinpad-server`, sin tocar `twinpad-core`):

- `server/src/tray.rs` — hilo de bandeja con `ksni` (StatusNotifierItem
  puro-Rust sobre D-Bus/zbus). Menú: «Abrir interfaz de gestión» (sin
  icono), «Iniciar al arrancar el equipo» (casilla), «Mando virtual
  (DualSense)» y «Detener servidor». Fail-soft: si el spawn falla, solo
  log y sin bandeja; la página local y la salida de URI de arranque
  siguen disponibles. «Abrir interfaz» (CR-063 0.2.0) lanza la página en
  el WEBVIEW del
  sistema: `flatpak-spawn --host python3 -c <script> URL` crea una
  `Gtk.Window + WebKit2.WebView` (WebKitGTK 4.1) en el escritorio del
  HOST (el binario corre en sandbox Toolbx sin GTK/WebKit; el host
  Fedora ya trae python3-gobject + webkit2gtk4.1). Cascada de fallback:
  `--app=URL` del Blink local/host → `xdg-open`/`gio open` (local/host).
  El arranque del server abre la ventana UNA vez por sí mismo
  (`main.rs`, fail-soft; CR-063 §2 0.1.1).
- `server/src/tray_windows.rs` (CR-221) — misma bandeja en Windows:
  `tray-icon` sobre `Shell_NotifyIcon` y menú `muda` con el repertorio de
  W1; desde CR-224 «Iniciar al arrancar el equipo» y desde CR-228 «Mando
  virtual (DualSense)» están habilitados y operan sobre el Registro y VIIPER.
  El ZIP de Windows incluye `viiper.exe` v0.10.1 sin modificar,
  `install-viiper.ps1/.cmd`, `LEEME-Windows.txt`, `VIIPER-LICENSE.txt`
  (GPL-3.0) y `VIIPER-CLIENT-LICENSE.txt` (MIT); el script instala VIIPER y
  usbip-win2 con UAC solo si faltan. Desde CR-230, `install-viiper.ps1`
  muestra antes un aviso con «Editor / publisher: Kanin (Twinpad)» y eleva
  `twinpad-server.exe --install-viiper <instalador> <script>` en lugar de
  PowerShell; `server/src/elevation_windows.rs` interpreta el subcomando y
  ejecuta el script con `-FromElevatedServer`. El workflow de release firma
  `twinpad-server.exe` si existen `WINDOWS_CERTIFICATE_BASE64` y
  `WINDOWS_CERTIFICATE_PASSWORD`. El
  icono exige un bucle
  de mensajes Win32 en el hilo que lo crea: `spawn_tray` (llamado desde el
  hilo de bandeja de `main.rs`) crea el icono y bombea mensajes hasta que
  el proceso termina. El rasterizador del icono vive en
  `server/src/brand_icon.rs` (RGBA) y lo comparten las dos bandejas:
  `tray.rs` lo convierte a ARGB32 para SNI y `tray_windows.rs` lo pasa
  tal cual a `tray-icon`. El mismo icono se exporta a
  `server/assets/twinpad.ico` y `server/build.rs` lo incrusta en el `.exe`
  de Windows con `winresource` (CR-229), junto con `ProductName` Twinpad,
  `FileDescription` Twinpad Servidor PC y `CompanyName` Kanin.
- `server/src/webui.rs` — hilo HTTP artesanal (std::net) en
  `127.0.0.1:WEBUI_PORT` (defecto 8430). `GET /` renderiza una página
  HTML estática con datos vivos (QR, URI, sesiones, juegos,
  resolución/bitrate); `GET /stop` activa el flag de parada compartido.
  `GET /qr` (CR-073 0.4.0) responde JSON `{uri, ttl_ms, svg}` del MISMO
  token vigente (W8) para el contador y la regeneración sin recargar
  (W9): 503 fail-soft si el SVG no es renderizable. `GET /qr/rotate`
  (CR-073 0.2.0) ROTA el token para «Regenerar QR»: invalida el vigente
  no consumido (`tokens::rotate_qr`, reutiliza §8.3) y emite uno nuevo.
  El markup vive como assets compilados (CR-063 0.2.1):
  `server/ui/index.html` + `server/ui/styles.css` inyectados con
  (CR-226/CR-228) etiqueta y nota del mando virtual sustituidas por plataforma
  (`webui.rs`: en ambas plataformas es un DualSense; en Windows requiere
  VIIPER y usbip-win2 y en Linux `/dev/uhid`);
  `include_str!` (tokens `__*__` sustituidos por datos vivos; sin
  HTML/CSS inline en Rust, sin rutas HTTP nuevas para la hoja: el CSS
  viaja inline en el `<style>` de la misma página).
- `server/src/autostart.rs` — instala/elimina el desktop entry XDG en
  `~/.config/autostart/twinpad-server.desktop`.
- `server/src/autostart_windows.rs` (CR-224) — implementa W5 en Windows:
  crea/consulta/borra el valor `TwinpadServer` en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con la ruta del
  ejecutable entrecomillada, por usuario, de forma idempotente y con error
  propagado (E5).
- `server/src/virtual_pad_windows.rs` (CR-228) — implementa W10 en Windows:
  `viiper-client` (MIT) habla con el servidor VIIPER local
  (`127.0.0.1:3242`) y publica un DualSense virtual (VID 054C:0CE6) por
  USBIP; traduce `InputMsg::InputReport` al estado de VIIPER (sticks,
  D-pad como bits, botones, gatillos, touchpad, IMU) y recibe el rumble de
  salida; si la API no responde intenta arrancar `viiper.exe server` desde
  la carpeta del servidor o `%LOCALAPPDATA%\VIIPER\viiper.exe`. Comparte el
  contrato de preferencia `virtual-pad` y `TWINPAD_VIRTUAL_PAD`; sin VIIPER
  o sin `usbip-win2` el servidor arranca y el encendido da error E9.
- `server/src/host_metrics.rs` (CR-224/CR-225) — ramas Windows del sampler de
  `host_metrics`: CPU con `GetSystemTimes`, RAM con
  `GlobalMemoryStatusEx`, GPU opcional con PDH
  (`\GPU Engine(*)\Utilization Percentage`, máximo por motor) y VRAM con
  PDH (`\GPU Adapter Memory(*)\Dedicated Usage`) más el tamaño del
  adaptador en el Registro del driver (`HardwareInformation.qwMemorySize`);
  las temperaturas se dejan vacías («sin dato»).

El QR renderizado en la página no usa dependencias nuevas: se reutiliza
`server::qr_render::encode_matrix` (matriz 0/1 del URI) y se compone en
SVG inline dentro del HTML.

**Distribución de la página (CR-154).** `GET /` sirve un dashboard de dos
zonas sobre la hoja de `server/ui/styles.css`. A la izquierda, la tarjeta
de vinculación: QR, contador mm:ss, «Regenerar QR» y el URI copiable con
«Copiar». A la derecha, dos tarjetas —«Estado» (sesiones activas, vídeo,
juegos compatibles) y «Servidor» (autoarranque, mando virtual y detener)—
con una fila por control: etiqueta y estado a la izquierda, acción a la
derecha. La cabecera es una barra de una línea con el nombre y el estado
«Servidor activo». El contenido es exactamente el de W2/W9/W10: la
distribución no añade rutas, tokens ni datos, y no obliga a hacer scroll
en una ventana de escritorio. Por debajo de 900 px la vinculación pasa
arriba y las dos tarjetas de la derecha se reparten el ancho restante.

## 2. Fit with the architecture

- Components touched: adaptador ejecutable del Servidor PC (`server`),
  capa de presentación; `twinpad-core` sin cambios.
- Boundary rules respected: la UI no lógica de protocolo; solo lee del
  `TokenStore` y del `SessionRegistry` existentes vía referencias `Arc`.
- New components introduced: `tray`, `webui`, `autostart` (módulos del
  mismo crate; decisión registrada en ADR-010).

## 3. Domain model

Sin entidades nuevas de dominio: consume los existentes (Token vigente,
Sesión activa, Juego compatible). El estado compartido es el flag
`shutdown: Arc<AtomicBool>` del proceso más los callbacks de estado.

## 4. Interfaces

| Interface | Contract | Notes |
|---|---|---|
| `webui::spawn_webui(listener, ctx)` | hilo; `ctx` = uref al `TokenStore` + `SessionRegistry` + `VideoConfig` del plugin + `Arc<AtomicBool>` de parada + modo autostart | bloqueante `std`-only; una conexión por petición |
| `UiDeps.current_uri` | `Fn() -> (uri, ttl_ms_restantes)` | reutiliza `ensure_fresh_qr_with_ttl` (tokens.rs, CR-073): ciclo R7 intacto (W8) |
| `UiDeps.rotate_uri` | `Fn() -> (uri, ttl_ms_restantes)` | reutiliza `tokens::rotate_qr` (tokens.rs, CR-073 0.2.0): invalida el vigente y emite nuevo (W9 manual) |
| `tray::spawn_tray(actions)` | `Result<(), String>` (fail-soft en caller) | Linux: `ksni::blocking` (callback de menú); Windows: `tray-icon` + bucle de mensajes Win32, que ocupa el hilo del caller (CR-221) |
| `tray::open_app_window(port)` | sin retorno; abre la página en una ventana del sistema | Linux: webview/`--app`/`xdg-open`; Windows: navegador predeterminado (`cmd /C start`, W12) |
| `brand_icon::rgba()` | `(u32, u32, Vec<u8>)` (RGBA) | rasterizador compartido del icono; `tray.rs` deriva ARGB32 para SNI |
| `autostart::install() / remove() / is_installed()` | idempotentes (SPEC-010 W5) | Linux: ruta `$XDG_CONFIG_HOME/autostart` (fallback `~/.config/autostart`); Windows: valor `TwinpadServer` en `HKCU\...\Run` (`autostart_windows.rs`, CR-224) |
| `shutdown flag` | `Arc<AtomicBool>`; el accept-loop de control lo consulta | semántica W4 |

## 5. Data model and persistence

| Store | Schema | Migrations | Retention |
|---|---|---|---|
| Desktop entry | INI `twinpad-server.desktop` (Exec/Type/Comment/Terminal=false) | n/a | vida del toggle |

## 6. Internal flows

```mermaid
sequenceDiagram
  Usuario->>Tray: «Abrir interfaz de gestión»
  Tray->>WebUI: GET 127.0.0.1:8430/
  WebUI->>TokenStore: ensure_fresh_qr()
  WebUI-->>Usuario: HTML (QR SVG + URI + estado + configs)
  Usuario->>WebUI: GET /stop
  WebUI->>Shutdown: store(true)
  Shutdown-->>AcceptLoop: termina proceso (W4)
```

- Consistency: snapshot por petición; los datos (sesiones/juegos) son
  estables salvo cambios concurrentes, aceptables para presentación.
- Continuidad del QR (CR-073 W9): la página consulta `GET /qr` al
  vencer el contador O con «Regenerar QR», y sustituye QR y casilla del
  URI juntos con el token de esa respuesta; fail-soft conservando el
  vigente si la consulta falla o responde 503.

## 7. Concurrency

| Concern | Approach |
|---|---|
| Accept-loop de control vs parada | timeout de 500 ms en `accept` (socket2 con nonblocking + poll) para checar el flag |
| Lecturas concurrentes del store | `TokenStore`/`SessionRegistry` ya son internamente sincronizados (`Mutex`) |
| Tray callback vs hilo ksni | acciones solo tocan flag/comandos compartidos (`Arc`), sin locks largos |
| Tray callback vs bucle de mensajes Win32 | el handler de `muda` corre en el hilo del bucle y solo toca flag/comandos compartidos (`Arc`), sin locks largos (CR-221) |

## 8. Error handling

| SPEC error | Mechanism |
|---|---|
| Puerto local ocupado (E1) | log + sin página; el resto sigue (W7) |
| Sin host de bandeja (E4) | `spawn_tray` falla → log, servidor continúa |
| Sin icono de bandeja en Windows (E4/E10) | `build_tray` falla → log, servidor continúa por stdout + página (CR-221) |
| Autostart no escribible (E5) | `install()` devuelve error → log en el toggle (Linux: archivo; Windows: Registro, `autostart_windows.rs`) |
| Mando virtual sin VIIPER o sin `usbip-win2` (E9) | `virtual_pad_windows.rs` devuelve error → toggle 500, estado sin cambiar y servidor vivo |
| Sin permisos de administrador para instalar VIIPER (W11, CR-230) | `install-viiper.ps1` muestra aviso con editor Kanin y eleva `twinpad-server.exe --install-viiper`; si se cancela o falla, el código de salida es distinto de 0 y Twinpad sigue sin mando virtual |

## 9. Caching

No aplica (cada petición re-lee estado; W8 exige frescura por consulta).

## 10. Algorithms

| Problem | Algorithm | Complexity | Justification |
|---|---|---|---|
| QR SVG en página | matriz de `encode_matrix` → `<rect>` por módulo oscuro | O(n²) | n ≤ 45 módulos; sin dep. de render |
| TTL restante del QR vigente | `issued_at_ms + QR VALIDITY_MS − now` (saturado, máx 300 000) | O(1) | contador de la página (W9, CR-073; reutiliza R3 frontera exacta) |
| Poll del accept | `set_nonblocking` + `poll` de socket2 con deadline de 500 ms | O(1) por tick | sin async runtime |

## 11. Patterns applied

- **Fail-soft en periferia (W7):** los fallos de presentación nunca
  impiden el servicio de sesión.
- **Injection of effects:** los puertos de tiempo/aleatoriedad siguen
  siendo los de `main.rs`; `webui` es trivialmente testeable porque solo
  depende de los stores compartidos.

## 12. Traceability

| SPEC aspect | Where realized | Test |
|---|---|---|
| W2/W8 (página: QR+URI+estado+configs) | `webui::render_page` | TEST-0135 |
| W9 (continuidad del QR: contador + regeneración sin recargar) | `webui` ruta `/qr` (`qr_payload`) + contador cliente de `server/ui/index.html` | TEST-0146 + manual (owner) |
| W9 manual («Regenerar QR» rota el token) | `webui` ruta `/qr/rotate` + `tokens::rotate_qr` | TEST-0147/0148 + manual (owner) |
| W4 (stop con gracia) | `webui` `/stop` + flag + menú tray | TEST-0136 |
| W5 (autoarranque idempotente) | `autostart::install/remove/is_installed` | TEST-0137 |
| W6 (solo loopback) | bind estricto a 127.0.0.1 | TEST-0135 (bind + aserción) |
| W1/W3/W7 | `tray.rs` fail-soft + acciones | TEST-0141 (argv modo app) + manual (bandeja del owner) |
| W12 (bandeja nativa de Windows) | `tray_windows.rs` (`tray-icon`/`muda`) + bucle de mensajes Win32; `brand_icon` compartido | TEST-0327 (manual, icono creado) + TEST-0328 (rasterizador) |
| W5 Windows (autoarranque por Registro) | `autostart_windows.rs` (valor `TwinpadServer` en `HKCU\...\Run`) | TEST-0331 |
| W10 Windows (mando virtual DualSense por VIIPER) | `virtual_pad_windows.rs` (`viiper-client`, preferencia `virtual-pad`, arranque de `viiper.exe`) | TEST-0333/0336 + `usbip-win2` pendiente de banco |
| W11 Windows (aviso de permisos y elevación con editor Kanin) | `elevation_windows.rs` (`--install-viiper`), `install-viiper.ps1`, firma opcional en `release.yml` | TEST-0337 + verificación manual del aviso/UAC |
| W11 Windows (métricas del host) | ramas `#[cfg(windows)]` de `host_metrics.rs` (CPU/RAM/GPU/VRAM) | TEST-0334 |

## 13. Related decisions

- ADR-010 — tray StatusNotifier + página loopback artesanal, sin
  framework web ni runtime async.

## 14. Open questions

- Empaquetado como servicio de sistema (systemd user unit) como
  alternativa al desktop entry — owner: Eng lead — abierto (no bloquea).

## Definition of Done

- [x] Realizes SPEC-010 completamente.
- [x] Respects architecture boundaries (sin core).
- [x] Every SPEC error has a handling mechanism.
- [x] Concurrency addressed; caching n/a.
- [x] Traceability maps W2/W4/W5/W6/W7 a TEST.
- [x] No copy of the SPEC's behavior.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-01 | Buffy (agente) | Initial (CR-061) |
| 0.2.0 | 2026-11-02 | Buffy (agente) | `Approved` — la action «Abrir interfaz» abre ventana web del sistema (`--app` Blink, fallback `xdg-open`); CR-063; TEST-0141 |
| 0.3.0 | 2026-11-02 | Buffy (agente) | `Approved` — la ventana es el WEBVIEW del sistema (WebKitGTK del host vía flatpak-spawn+PyGObject); navegadores bajan a fallback; TEST-0141/0142 |
| 0.3.1 | 2026-11-02 | Buffy (agente) | UI como assets compilados: server/ui/index.html + styles.css inyectados con include_str! en webui (sin HTML/CSS inline en Rust); sin cambio de comportamiento (TEST-0135 intacto) |
| 0.4.0 | 2026-11-04 | Buffy (agente) | Ruta GET /qr (JSON uri+ttl_ms+svg del mismo token, W8) + contador y regeneración sin recargar en la página (dashboard de 2 columnas); CR-073; TEST-0146 |
| 0.4.1 | 2026-11-04 | Buffy (agente) | «Regenerar QR» con rotación real: GET /qr/rotate + tokens::rotate_qr (invalida el vigente y emite nuevo; vencimiento automático sin rotación); CR-073 0.2.0; TEST-0147/0148 |
| 0.6.0 | 2026-11-28 | Owner + Buffy (agente) (CR-154) | Dashboard compacto de dos zonas: vinculación (QR, contador, regenerar, URI copiable) a la izquierda y tarjetas «Estado» y «Servidor» a la derecha con una fila por control; sin columna única ni scroll en escritorio, mismo contenido W2/W9/W10 |
| 0.7.0 | 2026-12-03 | Buffy (agente) (CR-221) | `tray_windows.rs` (bandeja nativa de Windows con `tray-icon` y bucle de mensajes Win32), `brand_icon.rs` compartido y ajustes de errores/concurrencia |
| 0.5.0 | 2026-11-26 | Owner + Buffy (agente) (CR-129) | «Abrir interfaz de gestión» sin icono y eliminación de «¿Dónde está el URI?» del menú del tray; la página de gestión y la salida URI al arrancar permanecen |
| 0.14.0 | 2026-12-21 | Owner + Buffy (agente) (CR-230) | `server/src/elevation_windows.rs` y `--install-viiper`; `install-viiper.ps1` muestra aviso con «Editor: Kanin» y eleva `twinpad-server.exe`; firma Authenticode opcional en release; TEST-0337 |
| 0.13.0 | 2026-12-21 | Owner + Buffy (agente) (CR-229) | `server/build.rs` incrusta `server/assets/twinpad.ico` y metadatos en `twinpad-server.exe` de Windows con `winresource` |
| 0.12.0 | 2026-12-21 | Owner + Buffy (agente) (CR-228) | `virtual_pad_windows.rs` usa VIIPER y publica un DualSense; paquete Windows con `viiper.exe` v0.10.1, licencias GPL-3.0/MIT e `install-viiper.cmd`; etiquetas DualSense en Windows |
| 0.11.0 | 2026-12-21 | Owner + Buffy (agente) (CR-227) | Paquete Windows con ViGEmBus 1.22.0, licencia BSD-3-Clause, aviso y script de detección/instalación con UAC |
| 0.10.0 | 2026-12-21 | Owner + Buffy (agente) (CR-226) | Etiquetas del mando virtual por plataforma en página y bandeja Windows (DualShock 4) y workflows solo en `main` |
| 0.9.0 | 2026-12-21 | Owner + Buffy (agente) (CR-225) | `host_metrics.rs` Windows añade VRAM por PDH + Registro del driver; temperaturas siguen vacías |
| 0.8.0 | 2026-12-21 | Owner + Buffy (agente) (CR-224) | `autostart_windows.rs`, `virtual_pad_windows.rs` (ViGEmBus DS4), ramas Windows de `host_metrics.rs`, ítems de bandeja habilitados y trazas TEST-0331..0334 |
