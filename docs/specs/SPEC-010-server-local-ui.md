# SPEC-010 — Interfaz local de gestión del Servidor PC (tray + página loopback)

> ⚠️ TEMPLATE — replaced; this SPEC was written new under CR-061.

> **What this is:** the precise, testable behavior of the Servidor PC's local control surface: StatusNotifier tray, loopback-only HTTP page, autostart toggle and graceful stop.
> **What it is NOT:** how it is built (see DES-005) or why (see REQ-001).

| | |
|---|---|
| ID | SPEC-010 |
| Title | Interfaz local de gestión del Servidor PC |
| Version | 0.17.0 |
| Status | `Approved` |
| Owner | Eng lead |
| Implements | REQ-001 (AC-1, AC-2), operación/detención de CR-061, plataforma Windows de CR-220, bandeja nativa de Windows de CR-221, superficies Windows de CR-224, mando virtual DualSense por VIIPER de CR-228 y aviso de permisos con editor Kanin de CR-230 |
| Realized by | DES-005 |
| Verified by | TEST-0135, TEST-0136, TEST-0137, TEST-0146, TEST-0147, TEST-0148, TEST-0204, TEST-0205, TEST-0323, TEST-0326, TEST-0327, TEST-0328, TEST-0331, TEST-0332, TEST-0333, TEST-0334, TEST-0336, TEST-0337 |
| Last updated | 2026-12-21 |

## 1. Purpose

Define el comportamiento de la superficie de control local del Servidor
PC: bandeja del sistema persistente, página HTTP restringida a loopback
con el QR copiable y las configs vigentes, autoarranque conmutado por el
usuario y parada con gracia (CR-061). En Windows el Servidor arranca,
sirve la página y muestra la bandeja nativa del sistema (W12); el
autoarranque usa el Registro de usuario y el mando virtual usa VIIPER
con un DualSense y fail-soft si falta VIIPER o usbip-win2 (W11, CR-228).

## 2. Definitions

- **Tray:** icono en la bandeja del sistema que persiste mientras el
  Servidor PC corre: StatusNotifierItem en Linux y bandeja nativa del
  sistema en Windows (W12). See CTX glossary for Servidor PC.
- **Página de gestión:** página HTTP servida exclusivamente en
  `127.0.0.1:<puerto_local>` que muestra el estado del servidor.
- **Puerto_local:** puerto TCP en 127.0.0.1 distinto de los puertos de
  sesión (8420) y de los IPC del SDK (8421–8423, 8426); valor por defecto
  8430, configurable por argumento.
- **URI de vinculación:** ver SPEC-001 §4.1 (`twinpad://v1#…`).
- **Ruta /qr:** subruta HTTP del puerto_local (loopback only, W6) que
  devuelve el vencimiento del QR vigente en JSON (`{uri, ttl_ms, svg}`);
  el `svg` es el QR del MISMO token que el `uri` (W8, CR-073).
- **Ruta /qr/rotate:** subruta del mismo puerto (CR-073 0.2.0) que ROTA
  el token: invalida el vigente NO consumido y emite uno nuevo de
  inmediato (reutiliza §8.3 de SPEC-001); respuesta idéntica en formato.

## 3. Preconditions

- El Servidor PC está en ejecución (checked where: proceso principal).
- Existe un QR vigente en el `TokenStore` (SPEC-001 §7; el store lo
  regenera solo al vencer los 300 s de R7).

## 4. Inputs

| Input | Type | Domain | Semantics |
|---|---|---|---|
| Puerto local de la página | CLI | 1024–65535 | fallback 8430 si se omite o es inválido (E8) |
| `GET /` | HTTP request | desde 127.0.0.1 | render de la página (§5) |
| `GET /stop` (botón) acción stop | HTTP request | desde 127.0.0.1 | activa la parada con gracia (§5 W6) |
| `GET /qr` (contador/regeneración) | HTTP request | desde 127.0.0.1 | vencimiento JSON del QR vigente (§5 W9) |
| `GET /qr/rotate` (botón «Regenerar QR») | HTTP request | desde 127.0.0.1 | rotación del QR vigente (§5 W9 manual, CR-073 0.2.0) |
| Menú del tray | usuario local | {Abrir interfaz de gestión (sin icono), Iniciar al arrancar el equipo, Mando virtual (DualSense), Detener servidor} | §5 W1–W4, W10 |
| Toggle de autoarranque | usuario local | off/on | instala/elimina entrada XDG autostart (§5 W5) |
| Toggle del mando virtual (página, tray o panel Decky) | usuario local | off/on | crea/destruye el mando virtual del servidor (DualSense por `/dev/uhid` en Linux y DualSense por VIIPER en Windows) y persiste la elección (§5 W10; panel Decky CR-132) |

## 5. Behavior (rules)

- **W1 — Tray persistente:** mientras el Servidor PC corre, existe un
  icono de bandeja. En Linux es un StatusNotifierItem; en Windows es el
  icono nativo de la bandeja del sistema (W12). Su tooltip indica el estado
  «Twinpad — activo» y el URI vigente queda accesible en la página (W2).
  En Linux el icono puede aparecer DESPUÉS que el proceso (el host de
  bandeja aún no existe) y debe reaparecer si el host se reinicia: el
  servicio de bandeja no se rinde ante un `StatusNotifierWatcher` ausente
  (CR-114; ver W7).
- **W2 — Página muestra estado:** `GET /` desde loopback responde 200 con
  contenido HTML que incluye: (a) el QR de vinculación vigente renderizado
  como imagen; (b) el URI en una casilla de texto copiable; (c) el estado
  del servidor: «activo», número de sesiones activas y lista de juegos
  compatibles; (d) la resolución y el bitrate de video configurados
  actualmente para el encoder del Plugin.
- **W3 — Abrir interfaz:** la acción «Abrir interfaz de gestión» del menú
  del tray, sin icono, abre la página de gestión (solicitud HTTP GET al
  puerto local, desde el propio PC) en una
  ventana del sistema: por defecto el WEBVIEW DEL SISTEMA del escritorio
  del host (WebKitGTK vía `flatpak-spawn --host` + PyGObject en el host —
  CR-063 0.2.0; ventana propia sin barra de direcciones ni pestañas); el
  navegador del PC queda SOLO como fallback (modo app Blink →
  predeterminado normal). Al arrancar, el Servidor PC abre la ventana una
  vez por sí mismo (fail-soft sin entorno de escritorio); la URL queda
  impresa en stdout como vía alternativa (CR-063 §2 0.1.1).
- **W4 — Detener servidor:** la acción de menú del tray y el botón de la
  página detienen el servidor con gracia: no se aceptan nuevas sesiones
  y el  proceso termina. Los clientes vivos de la app observan el cierre por su
  canal de control, exactamente como un EOF de línea (SPEC-001 §4.3 HB6:
  mismo fin observable).
- **W5 — Iniciar al arrancar el equipo (off/on):** al activar el toggle,
  el servidor instala una entrada de autoarranque de escritorio (desktop
  entry) que lanza el Servidor PC al inicio de sesión del usuario; al
  desactivarla, la elimina. Operación idempotente: activar dos veces no
  duplica la entrada; desactivar sin entrada previa es un no-op. En
  Windows (CR-224) la entrada es el valor `TwinpadServer` en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, con la ruta
  del ejecutable entrecomillada, por usuario y sin privilegios de
  administrador; repetir es idempotente y un fallo del Registro se propaga
  a quien llama (E5).
- **W6 — Solo loopback:** la página de gestión SOLO se sirve en el
  interfaz loopback (`127.0.0.1`). Cualquier consulta desde otro interfaz
  es rechazada (conexión no establecida) — la página no expone tokens ni
  configs a la LAN (NFR-004).
- **W7 — Fail-soft del tray:** si el entorno no ofrece (todavía) un host de
  StatusNotifier/bandeja, el servidor arranca igual, imprime el URI por
  stdout (comportamiento previo intacto) y la página de gestión sigue
  operativa. La ausencia del host NO es un fallo definitivo: el servicio de
  bandeja espera y registra el icono en cuanto el host aparece, y vuelve a
  registrarlo si el host se reinicia (CR-114). Los fallos duros (sin bus de
  sesión, p. ej. dentro de un sandbox) se reintentan unas pocas veces y, si
  persisten, el log lo dice junto con la URL local de la página. En
  Windows, un fallo al crear el icono nativo deja el servidor igual (W12).
- **W8 — QR siempre fresco:** la página (y el URI del tooltip) muestran
  el URI vigente del momento de la consulta; si el token de 300 s (R7)
  venció, la consulta fuerza la emisión de uno nuevo. El QR en pantalla y
  el URI copiable pertenecen AL MISMO token de la respuesta.
- **W9 — Continuidad del QR sin recargar (CR-073):** la página muestra
  un contador (mm:ss) con los ms restantes de validez del QR vigente; al
  vencer, la página consulta `GET /qr` (UNA consulta por ciclo del
  token) y sustituye EL QR Y LA CASILLA DEL URI JUNTOS con el MISMO
  token nuevo (W8), sin recargar la página. El vencimiento automático
  NO rota: únicamente reconsulta `GET /qr` (R7 intacto). El botón
  «Regenerar QR» ROTA el token (CR-073 0.2.0): consulta `GET /qr/rotate`,
  que invalida el token vigente NO consumido y emite uno nuevo de
  inmediato — los reintentos con el URI anterior quedan fuera (E2/E3).
  Mientras la página está visible también consulta `GET /qr` con cadencia
  acotada (2 s) para reflejar de inmediato el consumo del token por una
  vinculación (CR-219): recibe el token nuevo vigente y sustituye QR y URI
  juntos, sin rotar (R7/R2 intactos) y sin esperar al contador. Con la
  pestaña oculta no consulta; al volver a ser visible actualiza. Fail-soft
  (W7): sin respuesta
  válida (incluido 503 cuando el SVG no es renderizable), la página
  conserva el QR y el URI vigentes y reintenta con cadencia fija (15 s;
  el reintento SOLO consulta, no rota).
- **W10 — Mando virtual on/off desde la página (CR-114; panel Decky CR-132):** la página muestra
  «Mando virtual (DualSense): Activado|Desactivado» en Linux y Windows (CR-226/CR-228) y un botón que conmuta el
  HID del servidor por `POST /virtual-pad` con cuerpo
  `enabled=1|0` y cabecera `X-Twinpad-Action` (misma regla S1 que W5).
  Encender crea el DualSense de SPEC-004 §8.4 (Linux por `/dev/uhid`; Windows
  por VIIPER); apagar lo destruye de inmediato.
  El menú del tray ofrece el mismo interruptor con marca de verificación,
  leyendo siempre el estado vigente del servidor.
  La elección se persiste en la carpeta de datos (fichero `virtual-pad` con
  `on`/`off`) y manda sobre la variable de entorno en el siguiente arranque;
  sin fichero, el mando nace activado y `TWINPAD_VIRTUAL_PAD=0|off|none` lo
  desactiva (CR-146). En Windows (CR-228) el mando virtual es un DualSense
  (VID 054C:0CE6) publicado por VIIPER sobre USBIP, con el mismo contrato
  de preferencia, `POST /virtual-pad`, bandeja y página; Twinpad se conecta
  al servidor VIIPER local (`127.0.0.1:3242`) y, si no responde, intenta
  iniciar `viiper.exe` desde su carpeta o `%LOCALAPPDATA%\VIIPER\viiper.exe`.
  Si VIIPER o el driver `usbip-win2` no están disponibles o fallan, el
  servidor arranca igual y el encendido falla en fail-soft con el motivo
  (E9). El paquete Windows (CR-228) incluye el binario VIIPER v0.10.1 sin
  modificar, su licencia GPL-3.0, la licencia MIT de `viiper-client` y el
  script `install-viiper.cmd`, que instala VIIPER y `usbip-win2` con UAC
  solo si faltan. Antes de UAC (CR-230), `install-viiper.cmd` muestra un
  aviso de Twinpad con «Editor / publisher: Kanin (Twinpad)» que explica
  qué se instala (VIIPER y `usbip-win2`), a qué accede (driver USB/IP,
  servicio y API local en `127.0.0.1:3242`; descarga de `usbip-win2` si
  falta) y por qué requiere permisos de administrador. Si el usuario acepta,
  el script eleva `twinpad-server.exe --install-viiper <instalador> <script>`
  (no `powershell.exe`) para que UAC muestre el icono, el nombre y el editor
  de Twinpad; el publisher verificado «Kanin» en el UAC requiere firma
  Authenticode con certificado de código confiable a nombre de Kanin
  (firma opcional en el release con `WINDOWS_CERTIFICATE_BASE64` y
  `WINDOWS_CERTIFICATE_PASSWORD`). Si el mando no se puede crear (`/dev/uhid` ausente o sin
  permiso en Linux, o VIIPER/`usbip-win2` ausentes en Windows), la respuesta
  es 500 con el motivo, el estado no cambia y la nota del panel muestra el
  error (E9). El mismo interruptor, con su marca de verificación, está en el
  menú del tray («Mando virtual (DualSense)» en Linux y Windows) y comparte
  estado y preferencia con la página. El panel de Decky
  (QAM, Linux) ofrece el mismo interruptor «Mando virtual (DualSense)»: lee el estado de `GET /` (ancla `id="pad-state"`) y conmuta
  con el mismo `POST /virtual-pad` y cabecera S1. Si no puede leer el estado,
  el interruptor queda deshabilitado; si el servidor responde 500 (E9),
  muestra el motivo y no cambia el estado local por su cuenta.
- **W11 — Plataforma Windows (CR-220/CR-224):** en Windows no existen XDG,
  StatusNotifierItem, `/dev/uhid` ni BlueZ. El Servidor PC arranca, sirve
  la página (W2), muestra la bandeja nativa (W12) y abre la página en el
  navegador del sistema (W3, último escalón de la cascada). El
  autoarranque (W5) usa el Registro de usuario y el mando virtual (W10) usa
  VIIPER con un DualSense; ambos quedan en fail-soft (E5/E9) sin afectar al
  pairing. Las
  métricas del host (SPEC-006 §4) usan `GetSystemTimes` (CPU),
  `GlobalMemoryStatusEx` (RAM), PDH opcional (GPU y VRAM usada) y el
  Registro del driver para la VRAM total; las temperaturas se omiten
  («sin dato», CR-225) y FPS sigue viniendo del Plugin. El QR de SPEC-001
  omite `b` (SPEC-012 BT-1) y la sesión sigue por TCP en la LAN
  (SPEC-001). La carpeta de datos es `%LOCALAPPDATA%\twinpad` (fallback
  `%APPDATA%\twinpad`), que no tiene XDG. El ejecutable
  `twinpad-server.exe` incluye como recurso PE el icono de marca (`brand_icon`)
  y metadatos de versión y autor (`ProductName` Twinpad, `CompanyName` Kanin;
  CR-229).
- **W12 — Bandeja nativa de Windows (CR-221/CR-224):** mientras el
  Servidor PC corre, existe un icono en la bandeja del sistema de Windows,
  creado con el icono de marca de la app (el mismo de W1) y con el mismo
  repertorio de menú de W1: «Abrir interfaz de gestión» (sin icono),
  «Iniciar al arrancar el equipo», «Mando virtual (DualSense)» (CR-226/CR-228)
  y «Detener servidor». «Abrir interfaz de gestión» abre la página en el navegador
  predeterminado del PC (último escalón de la cascada de W3, CR-220);
  «Detener servidor» activa el mismo flag de parada que W4. En Windows los
  ítems «Iniciar al arrancar el equipo» y «Mando virtual (DualSense)» están
  habilitados y operan sobre W5 (Registro) y W10 (VIIPER) con su
  fail-soft (E5/E9) sin afectar al pairing. El icono vive en un hilo propio
  con el bucle de mensajes Win32 que la plataforma exige (ENG §4, excepción
  FFI declarada); si el icono no se puede crear, el servidor sigue por
  stdout y la página HTTP (W7/E4).

## 6. Outputs

| Output | When | Observable |
|---|---|---|
| Página HTML | `GET /` (200) | W2 |
| Vencimiento JSON | `GET /qr` (200) | W9 |
| QR rotado JSON | `GET /qr/rotate` (200) | W9 manual |
| Respuesta de parada | `GET /stop` | 200 al cliente y proceso en fin de gracia |
| Respuesta del mando virtual | `POST /virtual-pad` | 204 al conmutar; 500 con motivo si el HID no está disponible (W10) |
| Entrada de autoarranque | W5 on | archivo de desktop entry presente bajo la configuración de usuario (Linux) o valor `TwinpadServer` en `HKCU\...\Run` (Windows) |
| Ausencia de entrada | W5 off | archivo o valor ausente |
| URI por stdout | W7 (sin bandeja) | línea con `twinpad://v1#…` en el terminal |
| Icono de bandeja | proceso activo | W1 (Linux) / W12 (Windows) |

## 7. Edge cases and limits

- **E1 — Puerto local ocupado → (E8):** no se puede abrir el puerto local;
  el servidor continúa (tray + stdout intactos) y registra el fallo.
- **E2 — QR vencido en consulta:** la página emite un QR nuevo antes de
  responder (W8); nunca sirve un URI consumido.
- **E3 — Consulta no-local (W6):** rechazo; sin contenido.
- **E4 — Sin entorno de bandeja (W7):** tray ausente, servidor vivo.
- **E5 — Autostart sin directorio de config de usuario:** se crea el
  directorio necesario; si el SO lo impide, el toggle responde con el
  error y el estado del servidor no cambia.
- **E6 — Varías sesiones activas en el stop:** el proceso termina tras
  activar la bandera de parada; los loops de sesión salen por su propio
  fin de stream (W4).
- **E7 — SVG no renderizable en `GET /qr`:** 503; la página conserva el
  QR y el URI vigentes en pantalla (W7) hasta la próxima consulta.
- **E9 — Mando virtual no disponible (W10):** `/dev/uhid` ausente, sin
  permiso o fuera de Linux, o VIIPER/`usbip-win2` ausente/fallido en Windows; el toggle
  (página o menú del tray) informa del motivo, el estado del mando NO cambia
  y el servidor sigue vivo.
- **E10 — Superficie Windows no disponible (W11/W12):** una operación de
  autoarranque (Registro) o de mando virtual (VIIPER) falla en Windows; el
  fallo se informa (E5/E9), el estado del servidor no cambia y la página
  sigue operativa. La bandeja tiene su regla propia (W12) y su fail-soft
  (W7).

## 8. Errors

*(No se introducen códigos E nuevos de SPEC-001: la pagina es una
superficie de presentación. El fallo del puerto local queda registrado
en el log del server (E1/W7) y no afecta al pairing.)*

| Condition | Mechanism |
|---|---|
| Puerto local ocupado | log explicativo, servidor continúa (E1) |
| Sin host de bandeja | servidor continúa con stdout (E4) |
| Directorio autostart no escribible | error propagado al usuario en la acción (E5) |
| `/dev/uhid` no disponible | 500 con motivo en la página y aviso en el log desde el tray; mando apagado (E9) |

## 9. Acceptance criteria (testable)

- AC-1: dado el server activo, `GET /` en el puerto local responde 200 con el URI vigente presente en la respuesta, y el mismo URI sirve al QR renderizado (W2, W8).
- AC-2: dado el server activo, la página muestra el número de sesiones activas y los juegos compatibles (W2).
- AC-3: dada la acción de parada (tray o botón), el proceso del server termina y no se aceptan nuevas sesiones (W4).
- AC-7: dado el servidor activo con `/dev/uhid` disponible (Linux) o VIIPER y `usbip-win2` disponibles (Windows), el toggle del mando virtual (página, tray o panel Decky) responde 204 y el dispositivo HID existe o deja de existir según el estado; apagado y con el fichero de preferencia `off`, un arranque posterior no lo crea (W10). TEST-0231 cubre el parseo de estado y la petición del panel Decky; TEST-0336 cubre el mapeo DualSense de VIIPER y TEST-0333 el contrato de preferencia; la validación física del QAM y del DualSense por VIIPER queda en banco.
- AC-4: dado el toggle de autoarranque activado, la entrada de autoarranque existe; desactivado, ausente; repetir no duplica (W5).
- AC-5: dado el server activo, `GET /qr` desde loopback responde 200 con JSON que contiene el uri vigente, ttl_ms ∈ (0; 300 000] y el svg del MISMO token (W8); desincronizar QR y casilla es imposible por diseño (misma respuesta, única consulta). TEST-0146. La cadencia del contador y el swap visual sin recarga son verificación manual (owner).
- AC-6: dado el server activo, `GET /qr/rotate` desde loopback invalida el token vigente no consumido, emite uno nuevo (distinto por llamada) y es idempotente en la condescendencia (sin vigente: emite); el URI anterior queda fuera (E2/E3 via `lookup`). TEST-0147/0148.
- AC-8: dado Windows, el proceso del Servidor PC arranca, `GET /` en loopback responde 200 con el URI vigente y el QR se renderiza (W2/W11); el autoarranque usa el Registro de usuario (TEST-0331), el mando virtual usa VIIPER con fail-soft E9 sin driver (TEST-0333/0336) y la carpeta de datos se publica bajo `%LOCALAPPDATA%\twinpad` (W11). TEST-0326.
- AC-9 (CR-219): dado el server activo con un QR consumido por una vinculación, `GET /qr` emite y sirve un token nuevo no consumido (distinto del consumido) y las consultas siguientes devuelven el mismo token nuevo sin rotarlo; la página visible actualiza QR y URI con ese token en un máximo de 2 s (el refresco visual queda en verificación manual). TEST-0323.
- AC-10: dado Windows, el proceso del Servidor PC arranca y crea el icono de bandeja nativo con el menú de W1; «Abrir interfaz de gestión» abre la página y «Detener servidor» termina el proceso;   «Iniciar al arrancar el equipo» y «Mando virtual (DualSense)» aparecen habilitados y operan con W5/W10 y fail-soft E5/E9; sin icono el arranque continúa (W7/W12, E10). TEST-0327. El rasterizador compartido del icono lo cubre TEST-0328.

## 10. Non-functional concerns

- NFR-003 (bajo consumo): la página es estática en su carga; consulta
  `GET /qr` como máximo cada 2 s mientras está visible (para reflejar el
  consumo del token, CR-219), al vencer el contador y por regeneración
  manual (W9); con la pestaña oculta no consulta. Sin polling de estado de
  sesiones, juegos ni del server; el tray no sondea.
- NFR-004: loopback-only (W6).

## 11. Related docs

- DES-005 (realización), ADR-010 (gestión de bandeja), CR-061 (origen).
- REQ-001 (requisito implementado).
- CR-220 (plataforma Windows del Servidor PC: W11, E10, AC-8).
- CR-221 (bandeja nativa de Windows: W12, AC-10; excepción FFI en ENG §4).
- CR-224 (superficies Windows: autoarranque por Registro, mando virtual ViGEmBus, métricas nativas y TEST-0331..0334).
- CR-228 (mando virtual DualSense por VIIPER en Windows en lugar de ViGEmBus; Linux sigue con DualSense por `/dev/uhid`; TEST-0336).
- CR-230 (aviso previo de permisos con editor Kanin, elevación mediante `twinpad-server.exe` y firma Authenticode opcional; TEST-0337).

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.8.0 | 2026-12-16 | Owner + Buffy (agente) (CR-219) | W9/NFR-003/AC-9: la página consulta `GET /qr` cada 2 s visible para mostrar el QR nuevo tras consumirse el token (segundo dispositivo/multigamepad); sin rotar; TEST-0323 |
| 0.1.0 | 2026-11-01 | Buffy (agente) | Initial (CR-061) |
| 0.2.0 | 2026-11-02 | Buffy (agente) | `Approved` — W3 abre en ventana web del sistema (modo `--app` de navegador Blink, fallback navegador normal); CR-063; TEST-0141 |
| 0.3.0 | 2026-11-02 | Buffy (agente) | `Approved` — W3 abre en el WEBVIEW del sistema (WebKitGTK del host vía flatpak-spawn+PyGObject); navegadores bajan a fallback (0.2.0 CR-063); TEST-0141/0142 |
| 0.4.0 | 2026-11-04 | Buffy (agente) | W9: continuidad del QR sin recargar (contador + regeneración automática/manual, `GET /qr`, E7/AC-5; NFR-003 reescrito); CR-073; TEST-0146 |
| 0.4.1 | 2026-11-04 | Buffy (agente) | W9 manual corregido por decisión del owner: «Regenerar QR» ROTA el token (`GET /qr/rotate`; §8.3 reutilizada; el vencimiento automático no rota); AC-6; CR-073 0.2.0; TEST-0147/0148 |
| 0.5.0 | 2026-11-25 | Owner + Buffy (agente) (CR-114) | W10: mando virtual DualSense on/off desde la página y el menú del tray (`POST /virtual-pad`, preferencia persistida, E9/AC-7); W1/W7: la bandeja espera al host SNI y se re-registra si reaparece |
| 0.7.0 | 2026-11-28 | Owner + Buffy (agente) (CR-146) | W10: sin preferencia guardada el mando virtual nace activado; `TWINPAD_VIRTUAL_PAD=0\|off\|none` lo desactiva |
| 0.6.0 | 2026-11-26 | Owner + Buffy (agente) (CR-129) | Menú del tray: «Abrir interfaz de gestión» sin icono y eliminación de «¿Dónde está el URI?»; la página local y el URI de arranque no cambian |
| 0.7.0 | 2026-11-26 | Owner + Buffy (agente) (CR-132) | W10: el panel Decky añade el interruptor «Mando virtual (DualSense)» reutilizando `GET /` y `POST /virtual-pad`; TEST-0231 |
| 0.8.0 | 2026-12-03 | Owner + Buffy (agente) (CR-220) | W11: plataforma Windows del Servidor PC — arranca y sirve W2/W3; bandeja W1, autoarranque W5 y mando virtual W10 ausentes en fail-soft (E4/E5/E9); QR sin `b` (SPEC-012 BT-1); carpeta de datos `%LOCALAPPDATA%\twinpad`; E10 y AC-8; TEST-0326 |
| 0.9.0 | 2026-12-03 | Owner + Buffy (agente) (CR-221) | W12: bandeja nativa de Windows (`tray-icon`) con el menú de W1, ítems Linux-only deshabilitados y parada W4; W1/W7/W11 y E10 precisados; AC-10; TEST-0327/0328 |
| 0.10.0 | 2026-12-20 | Owner + Buffy (agente) | Merge de `main` en `windows`: se combinan CR-219 (W9/AC-9) con CR-220/CR-221 (W11/W12/AC-8/AC-10); CR Windows renumerados a CR-220..CR-222 y TEST a TEST-0326..TEST-0329 por colisión con `main` |
| 0.17.0 | 2026-12-21 | Owner + Buffy (agente) (CR-230) | W10/W11: aviso previo con «Editor / publisher: Kanin (Twinpad)» antes de UAC, elevación mediante `twinpad-server.exe --install-viiper`, firma Authenticode opcional en release; TEST-0337 |
| 0.16.0 | 2026-12-21 | Owner + Buffy (agente) (CR-229) | W11: `twinpad-server.exe` de Windows incrusta el icono de marca y metadatos de versión/autor (Kanin) como recurso PE |
| 0.15.0 | 2026-12-21 | Owner + Buffy (agente) (CR-228) | Windows: mando virtual DualSense (VID 054C:0CE6) por VIIPER sobre USBIP en lugar de ViGEmBus; Linux mantiene DualSense por `/dev/uhid`; etiquetas DualSense en ambas plataformas; paquete con viiper.exe v0.10.1, licencias GPL-3.0/MIT e `install-viiper.cmd`; TEST-0336 |
| 0.14.0 | 2026-12-21 | Owner + Buffy (agente) (CR-227) | Paquete Windows incluye ViGEmBus 1.22.0 con licencia, aviso y script de detección/instalación con UAC; fail-soft E9 se mantiene |
| 0.13.0 | 2026-12-21 | Owner + Buffy (agente) (CR-226) | W1/W10/W12/AC-10: la etiqueta y la nota del mando virtual nombran el mando real por plataforma (DualShock 4 en Windows, DualSense en Linux); workflows solo en `main` |
| 0.12.0 | 2026-12-21 | Owner + Buffy (agente) (CR-225) | W11: en Windows la VRAM se informa por PDH + Registro del driver; temperaturas siguen «sin dato» |
| 0.11.0 | 2026-12-21 | Owner + Buffy (agente) (CR-224) | W5/W10/W11/W12/E9/E10/AC-7/AC-8/AC-10: autoarranque por Registro de usuario, mando virtual DualShock 4 por ViGEmBus con E9 sin driver, ítems de bandeja habilitados y métricas Windows CPU/RAM/GPU; TEST-0331..0334 |
