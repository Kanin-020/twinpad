# SPEC-002 — App Android: escaneo del QR y pantalla de Pairing

> **What this is:** the precise, testable behavior the system must exhibit for one capability. It is the contract that both tests and implementation must satisfy, and the reference an AI agent implements against.
> **What it is NOT:** a description of code structure (see `design/`) or of why the capability exists (see the REQ it implements).

| | |
|---|---|
| ID | SPEC-002 |
| Title | App Android: escaneo del QR y pantalla de Pairing |
| Version | 1.41.0 |
| Status | `Approved` |
| Owner | Eng lead |
| Implements | REQ-002; selección de Plugin de REQ-004/005/006 (CR-010) |
| Realized by | DES-002 (implementado en `android/app`; decodificador de cámara diferido — §14) |
| Verified by | TEST-010 … TEST-014, TEST-053, TEST-055, TEST-059, TEST-069, TEST-078, TEST-089, TEST-0124, TEST-0130, TEST-0131, TEST-0134, TEST-0177, TEST-0180, TEST-0181, TEST-0182, TEST-0214, TEST-0237, TEST-0238, TEST-0263, TEST-0265, TEST-061 (registrados en `testing/traceability.md`) |
| Last updated | 2026-12-15 |

## 1. Purpose

Define el comportamiento observable de la app Twinpad en Android para vinculación y selección de Plugin por sesión. El Handshake de Pairing sigue reutilizando sin cambios SPEC-001; tras U4, la app presenta la lista de Plugins vivos conforme a SPEC-006 y selecciona automáticamente la única fuente disponible.

## 2. Definitions

- **Pairing**, **QR de vinculación**, **Handshake** (del lado app), **Sesión autenticada**: ver CTX §8 y SPEC-001 §2. El contrato wire es exclusivamente el de SPEC-001 §12 — este SPEC no lo duplica ni modifica.
- **Pantalla de escaneo**: vista de la app que activa la cámara y decodifica QRs.
- **Pantalla de Pairing**: vista que muestra el estado de la vinculación (mensajes y transiciones de §6).
- **Intento de vinculación**: desde el escaneo válido de un QR hasta la salida a S1 (éxito o error).

## 3. Preconditions

- App instalada en Android 12+ (CTX-C1) con cámara operativa **o** el usuario puede copiar/escribir el código de vinculación (§8.4; CR-060).
- PC y celular en la misma LAN (CTX-C2); la integración host del Plugin inició/reutilizó el Servidor PC y presenta un QR vigente (REQ-006/CR-010).
- Ningún permiso concedido previamente: la cámara se solicita según §11-R2 (solo en la vía de escaneo).

## 4. Inputs

| Input | Tipo | Constraints | Origen |
|---|---|---|---|
| Contenido del QR escaneado | string | debe cumplir SPEC-001 §4.1 (`twinpad://v1#…`) | cámara |
| Código de vinculación escrito | string | debe cumplir SPEC-001 §4.1 (idéntico al contenido del QR); blancos al inicio/fin se recortan antes de validar | entrada manual de la Pantalla de Pairing (§8.4) |
| Acción "escanear QR" | evento de usuario | — | Pantalla de Pairing |
| Acción "cancelar" | evento de usuario | solo en Escaneando o Handshake | Pantalla de Pairing |
| Acción "reintentar" | evento de usuario | solo tras error E1–E5 | Pantalla de Pairing |
| Permiso de cámara | evento del sistema | concedido / denegado | Android SO |
| App pasa a segundo plano | evento del sistema | durante Escaneando o Handshake | Android SO |
| Mensajes del servidor | SPEC-001 §4.2 (`pair_challenge`, `pair_ack`, `pair_error`) y SPEC-006 (`games_available`, `game_selected`) | NDJSON en sesión | TCP |
| Plugins vivos | lista completa de SPEC-006 §4 | actualizada al cambiar liveness | sesión |
| Acción seleccionar Plugin | evento de usuario | solo si hay más de un Plugin vivo | pantalla de sesión |

## 5. Outputs

| Result | Value / shape | Condition |
|---|---|---|
| Estado de pantalla | uno de §6 (Inicio, Escaneando, Handshake, Vinculado, Error) | siempre visible en la Pantalla de Pairing |
| Orientación de la app | landscape habitual fijo | la app está visible; no se permite verticalidad ni rotación automática |
| Monitor de orientación gyro | vista opcional superpuesta en Pairing y en la sesión, con rectángulo, ejes X/Y/Z etiquetados y valores yaw/pitch/roll absolutos en tiempo real del dato de pantalla que envía la app; yaw verde, pitch rojo, roll azul | el usuario lo activa en ajustes; apagado por defecto, preferencia local persistente (CR-016/CR-018) |
| Barras del sistema | estado y navegación ocultos en modo inmersivo | PairingActivity tiene foco; Android puede mostrarlas transitoriamente por gesto del usuario |
| Solicitud de permiso de cámara | diálogo del SO | al entrar a Escaneando sin permiso (§11-R2) |
| Conexión TCP + Handshake cliente | mensajes exactos de SPEC-001 §4.2 lado app | tras escaneo válido (§7) |
| Mensaje de error | tabla exacta de §9 | según código del error |
| Estado Vinculado | sesión activa en memoria con `session_id` y clave de sesión (SPEC-001 §5, §8.2) | tras `pair_ack` |
| Fuente de sesión | Plugin confirmado por `game_selected`, o sin selección | tras selección única automática o confirmación del servidor |
| Solicitud elegir Plugin | `game_select {type, game_id}` | al recibirse lista con más de un Plugin, por acción de usuario |
| Sección «Transporte» | bloque del drawer de ajustes con las opciones Auto, Bluetooth y LAN, más el aviso de canal no operativo (SPEC-002 R25) | siempre visible con el drawer abierto, como primera sección tras «Ajustes de transmisión» |
| Preferencia de transporte | `transport_mode` local persistente (`AUTO`, `BLUETOOTH`, `LAN`) | al elegir una opción del selector; no viaja por el wire |
| Botón de teclado de la sesión | `ImageButton` con icono de teclado bajo el botón de ajustes; abre el IME y envía `keyboard_input` por la sesión (R27) | vista de sesión con sesión viva (U4/U6) |

## 6. States

Estados de la Pantalla de Pairing (mapean a SPEC-001 §6): `U1 Inicio`, `U2 Escaneando`, `U3 Handshake`, `U4 Vinculado`, `U5 Error`, `U6 Reconectando` (CR-056: degradación de U4 mientras la ligadura está en retención, SPEC-001 §8.2/S4).

| From | Event | To | Side effects |
|---|---|---|---|
| U1 | Acción "escanear QR" | U2 | solicita permiso de cámara si no está concedido (§11-R2) |
| U1 | código escrito válido (§8.4) | U3 | abre TCP a `server_addr:server_port` (SPEC-001 §7 paso 4); sin cámara |
| U1 | código escrito inválido (E5, §9) | U5 | mensaje "QR no válido"; sin cámara |
| U1 | Error previo + "reintentar" | U2 (permiso ok) o U1 (denegado) | limpia el mensaje de error |
| U2 | QR válido decodificado (§4.1) | U3 | abre TCP a `server_addr:server_port` (SPEC-001 §7 paso 4) |
| U2 | QR inválido (E5) | U5 | mensaje "QR no válido" |
| U2 | "cancelar" | U1 | libera la cámara |
| U3 | `pair_ack` (SPEC-001 §7 paso 10–11) | U4 | guarda `session_id` y clave de sesión en memoria (§8.2 de SPEC-001) |
| U3 | `pair_error` E1–E4 o fallo de conexión | U5 | mensaje según §9 |
| U3 | "cancelar" | U1 | cierra la conexión |
| U4 | corte de conexión, retención posible (SPEC-001 §8.2/S4) | U6 | entra «Reconectando»: envía `pair_resume` con `nonce_c` fresco y proof HMAC (SPEC-001 §4.2/§8.2); sin cámara ni dialogo |
| U6 | `pair_ack` con el mismo `session_id` | U4 | retoma la sesión; conserva credenciales media (SPEC-003) |
| U6 | ventana de retención vencida (> 60 000 ms) | U1 | mensaje "Sesión terminada"; exige re-scan del QR |
| U6 | `pair_error` E3 | U1 | mensaje "Vinculación rechazada" (ligadura desconocida o proof inválido) |
| U4 | `games_available` con exactamente un Plugin | U4 | envía `game_select` automáticamente |
| U4 | `games_available` con varios Plugins | U4 | muestra lista; envía `game_select` al elegir |
| U4 | `game_selected` | U4 | marca el Plugin confirmado como fuente activa |
| U4 | la fuente activa desaparece | U4 | borra el frame/audio de esa fuente y procesa lista vigente |
| U4 | selección solicitada ya no disponible | U4 | conserva la fuente previamente confirmada si sigue viva; procesa la lista vigente |
| U4 | acción «Desconectar dispositivo» | U1 | cierra la sesión y vuelve a U1; no envía `pair_revoke` ni borra la vinculación local, que permanece en «Conexiones guardadas» como inactiva (CR-209) |
| U5 | "reintentar" | U1 | limpia el error; el usuario re-escanea |
| U2/U3 | app a segundo plano | U1 | cancela el intento y libera recursos (§10) |

Invariante: U4 es el único estado con sesión activa; todo error devuelve a U5 y de ahí a U1/U2 por acción del usuario. En U4 se envía automáticamente `game_select` si hay un único Plugin vivo; si hay varios se muestra una lista. Solo se considera activa una fuente tras `game_selected`. U6 conserva las credenciales de la sesión (`session_id` + `session_key` en memoria) y solo reintenta `pair_resume`: sin Heartbeat ni discovery del canal media mientras dura la degradación (el canal media anclado sigue vivo si el Servidor está en S4, SPEC-003).

## 7. Main flow

1. El usuario pulsa "escanear QR": la app solicita permiso de cámara si no está concedido y muestra la Pantalla de escaneo (U2).
2. La app decodifica el QR; si el payload no cumple SPEC-001 §4.1 → E5 (§9) y termina el intento.
3. La app resuelve `s` del QR (IP literal directa; nombre vía mDNS, SPEC-009/CR-057) y abre conexión TCP a `server_addr:server_port`; sin respuesta en 5 s → E1 (§9).
4. La app envía `pair_request` (SPEC-001 §7 paso 5) y espera `pair_challenge`.
5. La app deriva la clave de sesión y computa el proof exactamente según SPEC-001 §7 paso 8 (HKDF-SHA256 + HMAC-SHA256, transcript idéntico) y envía `pair_proof`.
6. La app recibe `pair_ack` con `session_id` → U4 "Vinculado", sesión activa en memoria (SPEC-001 §5).
7. La app muestra "Vinculado" y recibe `games_available`.
8. Si la lista contiene exactamente un Plugin, envía `game_select` para ese `game_id`; si contiene más de uno, muestra los nombres para que el usuario elija. La app considera activa una fuente solo al recibir `game_selected`.
9. Al cambiar la lista elimina opciones desaparecidas; una fuente única se selecciona automáticamente, una lista de varias se presenta para selección, y lista vacía significa sin fuente audiovisual.

## 8. Alternative flows

### 8.1 Permiso de cámara denegado

- **Trigger:** el SO reporta permiso denegado al entrar a U2.
- **Flow:** la app muestra el mensaje de §9 (PERMISO) y permanece en U1; "reintentar" vuelve a solicitar el permiso.
- **Result:** no se accede a la cámara ni se intenta conexión.

### 8.2 Cancelación

- **Trigger:** el usuario pulsa "cancelar" en U2 o U3.
- **Flow:** la app libera cámara/conexión y vuelve a U1 sin mensaje de error.
- **Result:** el intento queda abortado; el servidor verá la conexión caer (su comportamiento es el de SPEC-001 §9/§10, no de este SPEC).

### 8.3 App a segundo plano

- **Trigger:** el SO manda la app a segundo plano durante U2 o U3.
- **Flow:** la app cancela el intento (cámara y socket liberados) y vuelve a U1; al volver a primer plano muestra U1 sin error.
- **Result:** intento abortado limpio; re-escanear inicia uno nuevo.

### 8.4 Entrada manual del código sin cámara (CR-060)

- **Trigger:** el dispositivo no tiene cámara (o su cámara no es usable) y el usuario elige la acción "vincular sin cámara" en U1.
- **Flow:** la app presenta un cuadro de entrada; el usuario escribe o pega el payload textual que el Servidor PC muestra junto al QR (SPEC-001 §4.1). La app recorta blancos al inicio y al final y valida con el parser estricto §4.1 (E5 si falla, incluido cualquier blanco en el medio). Válido → pasa directo a U3 (Handshake del §7, mismos pasos 3–6); la cámara NUNCA se solicita en esta vía.
- **Result:** un intento de vinculación equivalente al del escaneo; sin cambios de wire, token ni criptografía; el permiso R2 no aplica.

## 9. Errors

| Code | Condition | Mensaje exacto en pantalla |
|---|---|---|
| E1 | conexión TCP rechazada o sin respuesta en 5 s (SPEC-001 §9, lado app) | "Servidor no disponible" |
| E2 | `pair_error` con código E2 (SPEC-001 §9) | "QR expirado, generar uno nuevo" (REQ-002 AC-3) |
| E3 | `pair_error` con código E3 | "Vinculación rechazada" |
| E4 | mensaje del servidor no parseable o fuera de constraints (SPEC-001 §4.2/SPEC-006) | "Respuesta no válida" |
| E5 | payload no conforme a SPEC-001 §4.1, recibido por cámara O por código escrito (§8.4) | "QR no válido" |
| PERMISO | permiso de cámara denegado (§8.1) | "Se necesita la cámara para escanear el QR" |
| SESIÓN | ventana de retención U6 vencida (SPEC-001 §8.2, CR-056) | "Sesión terminada" |

La app muestra exactamente estas cadenas, no el campo `message` del `pair_error` (ese campo queda para diagnóstico del servidor; SPEC-001 §4.2).

## 10. Edge cases

| Case | Expected behavior |
|---|---|
| Se escanea un QR de otra app (esquema distinto a `twinpad://v1`) | E5: "QR no válido" |
| Se re-escanea el mismo QR tras una vinculación exitosa | el servidor responde E3 (token consumido, R2 de SPEC-001): "Vinculación rechazada" |
| Dos escaneos seguidos con QRs distintos | cada intento es independiente: el segundo parte de U1 tras cerrar el primero |
| Rotación o cambio de configuración durante U2/U3 | el intento continúa sin reiniciarse (el estado del intento sobrevive a la re-creación de la vista) |
| `pair_error` con código desconocido (≠ E1–E5) | la app lo trata como E4: "Respuesta no válida" (SPEC-001 §4.2) |
| Servidor cierra la conexión a mitad del Handshake | E1: "Servidor no disponible" |
| QR válido pero del `token` de longitud incorrecta | E5 (falla la validación de §4.1 antes de abrir conexión) |
| Código escrito con blancos al inicio/fin (CR-060) | la app los recorta antes de validar; blancos en el medio son E5 "QR no válido" |
| Sistema sin cámara, código escrito elegido (CR-060) | la app no consulta la cámara ni muestra el preview; el flujo es U1 → U3 |

## 11. Business rules

- **R1:** La app habla exactamente el contrato wire de SPEC-001 §4.1/§4.2/§12; no define campos, códigos ni mensajes nuevos en la red.
- **R2:** El permiso de cámara se solicita únicamente al entrar a U2 sin permiso previo (ENG §8: permisos mínimos; sin almacenamiento amplio ni otros permisos).
- **R3:** Token, clave de sesión y proof jamás se muestran en UI ni se registran en logs (SPEC-001 R5/R6, ENG §7).
- **R4:** Las cadenas de §9 viven en recursos de Android (i18n-ready, ENG §13 P13); no hay strings de UI hardcodeadas.
- **R5:** Un intento de vinculación = un escaneo; no hay reintentos automáticos silenciosos. Reintentar es siempre acción explícita del usuario.
- **R6:** La clave de sesión y `session_id` residen solo en memoria del proceso (SPEC-001 §8.2/§8.3); morir el proceso, muere la sesión.
- **R7 (CR-010):** la integración host del Plugin inicia/reutiliza el Servidor PC y presenta el QR; la app no arranca el servidor.
- **R8 (CR-010):** solo se aceptan medios tras `game_selected`; selección única automática y lista seleccionable para múltiples Plugins vivos.
- **R9 (CR-011):** PairingActivity permanece en landscape habitual fijo, sin verticalidad ni autorrotación.
- **R10 (CR-011):** las barras de estado y navegación se ocultan con immersive mode; Android puede revelarlas temporalmente mediante gesto y se vuelven a ocultar al recuperar foco.
- **R12 (CR-025, revisado por CR-205):** la Segunda pantalla se encuadra siempre conservando la relación de aspecto del video y centrada en su contenedor, con barras negras si hace falta. La app no ofrece opciones de escalado ni guarda preferencia para ello: las claves antiguas se ignoran al cargar y se limpian al guardar.
- **R13 (CR-025, revisado por CR-205):** el mapeo táctil usa el rectángulo donde se dibuja el video. Los toques sobre las barras negras se ignoran y no alteran `touch_x`, `touch_y` ni `touch_pressed`. Las coordenadas 0…65535 cubren exactamente la imagen.
- **R14 (CR-026):** durante la presentación del stream de video (V1/V2 de SPEC-003) la app no muestra ningún texto superpuesto sobre la imagen ni el marco de la superficie de controles. El mensaje de estado y la lista de juegos compatibles reaparecen cuando la vista vuelve a un estado sin stream (V0). El chip HUD y los controles editables siguen sus reglas propias (preferencia local y SPEC-008).
- **R15 (CR-027):** el drawer de ajustes sustituye el slider de calidad JPEG por uno de bitrate objetivo del encoder H.264: 1.000–30.000 kbps (por defecto 30.000, CR-031). Es preferencia local persistente; al cambiarlo, la app conserva el valor y lo envía en caliente dentro de `video_config` como `bitrate_kbps` (reenvío a Cemu según SPEC-003 §3/§8.1). El ajuste de calidad JPEG queda discontinuado.
- **R11 (CR-016/CR-018):** el monitor opcional de orientación se superpone tanto en la pantalla Pairing como durante la sesión, representa yaw/pitch/roll absoluto remapeado al marco de pantalla con ejes X/Y/Z etiquetados, y se actualiza con las lecturas del sensor. Yaw es verde, pitch rojo y roll azul. No cambia el reporte ni la experiencia de input; está apagado si no hay preferencia y conserva la activación local elegida.
- **R16 (CR-029):** el drawer de ajustes no expone selector de fps: la Segunda pantalla emite sin tope de tasa ni pacing (SPEC-003 §4.1). `video_config` no lleva `fps`; el valor del wire es metadata informativa que no configura la app.
- **R17 (CR-030, CR-074, CR-156, CR-205):** la única resolución disponible es la nativa. La app envía siempre `video_config` con `w=0` y `h=0`; no existe selector de resolución en el drawer ni preferencia persistente de resolución. Las claves antiguas `stream_width` y `stream_height` se ignoran al cargar y se limpian al guardar. No cambia la resolución general del juego en la TV; el bitrate sigue derivándose de la dimensión real anunciada por `stream_start` (R15, CR-087).
- **R18 (CR-031, CR-156, CR-162, revisado por CR-213 y CR-214):** el interruptor "Mostrar botones" (controles táctiles) es una preferencia local persistente (R14 y SPEC-008), **activado** por defecto; las preferencias ya persistidas se conservan. El chip de FPS, las métricas en texto y las métricas avanzadas se gobiernan por el slider único de niveles excluyentes de R33, que nace en el nivel 0 (sin métricas).
- **R19 (CR-196, revisado por CR-211, sustituye el texto de CR-032):** el drawer de ajustes incluye la sección «Distribución» con una lista de una sola elección de las distribuciones de fábrica: Twinpad (**por defecto**), XBOX, PlayStation y Nintendo. La elección es una preferencia local persistente; una preferencia guardada por CR-032 (interruptor Nintendo encendido) se lee como Nintendo, y sin elección se aplica Twinpad. Elegir una distribución se aplica en caliente a la superficie táctil y al mando físico conectado al teléfono (CR-028). El cambio reevalúa también una tecla física ya sostenida y emite el reporte con el intercambio vigente, sin esperar a otra pulsación (CR-211). La Signature HID de SPEC-004 §4 no cambia. Ver TEST-0301, TEST-0313.
- **R20 (CR-060):** la entrada manual del código (§8.4) no solicita permiso de cámara (R2 se exige solo en la vía de escaneo) y no registra el texto del código en logs (R3).
- **R21 (nota, CR-077 — update a texto definitivo pendiente):** el drawer de ajustes incluye el interruptor «Métricas de la PC» (desmarcado: Gamepad), preferencia local persistente (`metrics_source_host`, default PC): define el origen de los 4 gauges de la ventana de espera de CR-076 — activado, los gauges muestran las métricas del HOST que corre `twinpad-server` (`host_metrics` de SPEC-006 §4); desmarcado, miden el propio teléfono Gamepad (CPU delta `/proc/stat`, GPU busy del driver si existe, RAM de ActivityManager, FPS del render por Choreographer) al menos cada segundo. Al STREAMING o sesión terminada el muestreo del teléfono se detiene. Sin dato («—») se muestra sin inventos (CR-076). Asimismo, la app aplica los tokens de `docs/design/DESIGN.md` (Featurebase dark: Void Canvas, Charcoal, Signal Violet acento restringido, Inter 400–700, radios 12/16 dp) a la actividad principal, drawer, botones, chip HUD y gauges. Ver TEST-0158.
- **R22 (CR-085/CR-086):** la retícula de gauges de la ventana de espera/slot del stream toma la presentación de la referencia `reference/AYN-Thor-18.jpg`, compacta: una fila con los CUATRO ANILLOS GPU · CPU · RAM · VRAM (`GaugeView` donut, con color propio por gauge) y debajo la tarjeta FPS EN GRANDE a la izquierda (texto, sin anillo) y la tarjeta de stats a la derecha con la temp CPU y la temp GPU (°C). Las etiquetas son CPU, GPU, RAM, VRAM y FPS.
  - El anillo RAM muestra la RAM usada en el centro y su proporción usada/total en el arco; el anillo VRAM muestra la VRAM usada con el mismo formato del centro y la proporción VRAM usada/total en el arco (CR-086).
  - FAN no existe: la app no muestra ni decodifica ningún indicador de ventilador (CR-086).
  - Todas las lecturas vienen del `host_metrics` de SPEC-006 §4. Sin dato —campo ausente, VRAM sin par completo/coherente, RAM total < 1 o gauge de teléfono sin sensor— el anillo queda atenuado con «—» (nunca inventos). En origen teléfono, VRAM y las dos temps son siempre «—».
  - Al llegar una muestra nueva, el arco de cada anillo transita desde su valor vigente hasta el nuevo en 700 ms (acelerar-desacelerar); una muestra posterior sustituye la transición anterior. El centro y la etiqueta se actualizan de inmediato con el valor de la muestra.
  - Con dato, un brillo de 36° recorre el arco lleno en sentido horario de forma continua, una vuelta cada 1800 ms (estilo carga de batería): es la señal de que la lectura sigue viva aunque el valor no cambie. El brillo nunca se dibuja sobre la pista vacía; con «—» el anillo queda quieto. Se detiene mientras el gauge no está visible (hoja plegada, vista oculta o actividad en segundo plano) y se reanuda al volver a mostrarse.
  - Ver TEST-0177, TEST-0180, TEST-0181, TEST-0182.
- **R24 (CR-209, sustituye el texto de CR-102):** «Desconectar dispositivo» cierra la sesión y la UI vuelve a U1 sin enviar `pair_revoke` ni borrar la vinculación local; la conexión permanece en «Conexiones guardadas» como inactiva y se puede reanudar con «Conectar». «Olvidar» (fila inactiva) envía `pair_revoke` (SPEC-001 §4.2/§8.3) con `session_id` y proof HMAC "twinpad.v1 revoke" en un socket nuevo como primera línea y a continuación quita la vinculación local; el envío es best-effort: si la red falla, la vinculación local se quita igual y el servidor conserva la ligadura hasta que se revoque desde la PC. Ver TEST-0195, TEST-0312, TEST-0219.
- **R25 (CR-142, revisado por CR-146 y CR-205):** el drawer de ajustes incluye la sección «Transporte» con las opciones Auto, Bluetooth y LAN; el resto de los ajustes del drawer conserva su sitio y su comportamiento (volumen de audio, HUD y controles R18, distribución R19; resolución nativa fija R17 y sin opciones de escalado R12). La opción decide la ruta de control e inputs (SPEC-004 §8.3) y la sesión (SPEC-012): Bluetooth es solo control e inputs; el vídeo y el audio de la Segunda pantalla viajan siempre por LAN (SPEC-003/SPEC-005) y la app declara la ruta con `media_route` (SPEC-003 §4.1).
- **R26 (CR-146, ampliado por CR-147, revisado por CR-214):** la línea de detalles de «Métricas avanzadas» atribuye cada flujo a su transporte con solo lo conocido — `Vídeo: LAN·UDP`, `Vídeo: LAN·TCP` o `Vídeo: —`; `Audio: LAN` o `Audio: —`; `Inputs: BT`, `Inputs: LAN` o `Inputs: —` — junto a `HW: sí|no` (backend del encoder activo del Plugin), `E: ancho×alto` (entrada al encoder, pre-escala) y `S: ancho×alto` (salida del stream). Un dato ausente no se inventa: los flujos sin dato se rotulan «—» y `HW`/`E`/`S` se omiten si faltan. Con el nivel 4 activo (R33) el bloque de «Métricas avanzadas» se muestra siempre; si no hay mensaje de etapas, `hud_stage` pinta «Métricas avanzadas» con «—» y `hud_stage_details` pinta los flujos conocidos.
  - **`Inputs` (CR-148)** rotula el medio real de los `input_report`: `BT` cuando la sesión enlazada viaja por el canal SPP de Bluetooth (SPEC-012) o cuando la ruta del gamepad es el HID de Bluetooth (SPEC-004 §8.3), `LAN` cuando la ruta es la sesión, `—` sin ruta. La preferencia de R25 no se rotula: si el canal elegido no está operativo, se muestra la ruta vigente.
- **R26a (CR-147, revisado por CR-185):** los detalles de esa línea reflejan la configuración vigente en ≤1 s: el Plugin reenvía `hw`/`E`/`S` como máximo cada 1 000 ms (además de al cerrar cada ventana de métricas), no solo una vez cada 5 s. `HW` es el backend del encoder vigente que reporta el SDK en el momento del envío. El encoder, el escalado y la conversión viven en el SDK (CR-182): el Plugin solo aporta sus etapas de host (`readback_copy`, `readback_ready`, `pixel_convert`) y la línea no incluye una etapa `hardware_encoder` del Plugin. Las etapas mostradas son las de la última ventana cerrada y `window_ms` declara esa ventana.
  - «Transporte» es preferencia local persistente `transport_mode` con default **Auto**; una clave ausente o desconocida equivale a Auto (sin migración).
  - **Auto** conserva la política de ruta vigente (SPEC-004 §8.3): BT HID operativo primero, LAN como respaldo.
  - **Bluetooth** prefiere la ruta BT mientras el canal HID esté operativo y cae a LAN con sesión viva cuando no lo esté.
  - **LAN** prefiere la ruta LAN con sesión viva y cae a BT cuando no haya sesión.
  - El selector nunca activa una ruta inexistente (sin canal operativo los controles no se envían, H0 de SPEC-004) ni altera el wire: no se reenvía `video_config` por cambiar de transporte. El mando virtual del Servidor (CR-130) sigue teniendo prioridad y solo usa LAN.
  - El cambio aplica en caliente a la ruta del siguiente `input_report`; no reinicia sesión, stream ni canal BT. Ver TEST-0237.
  - Bajo el selector, el drawer avisa cuando el transporte elegido no tiene canal operativo: «Bluetooth sin canal operativo: los controles salen por la sesión LAN» cuando falta el canal BT y hay sesión; «Sin sesión LAN: los controles salen por Bluetooth» cuando falta la sesión y hay canal BT; «Sin ruta disponible» cuando no hay ninguno. Auto sólo muestra el aviso de «sin ruta». El aviso se actualiza en vivo con el estado de los canales y desaparece en cuanto el canal elegido está operativo. Ver TEST-0238.
  - **Receptor de sesión (CR-150):** con el transporte en **Bluetooth** y un Plugin que solo consume el `input_report` de la sesión (Cemu, SPEC-004 §8.3), elegir Bluetooth no usa el HID del sistema: si la sesión viva va por LAN, el aviso dice «Cemu recibe los inputs por la sesión: vincula por Bluetooth para enviarlos por ese canal»; si la sesión ya viaja por el canal SPP, no hay aviso. Ver TEST-0238.
- **R23 (CR-121):** con sesión viva (U4 o U6) la app mantiene el servicio en primer plano de la sesión, que es lo que permite seguir transmitiendo al cambiar de app. Su notificación es la señal visible en segundo plano: al entrar en sesión, en Android 13+ la app pide `POST_NOTIFICATIONS` (negarlo solo deja la sesión sin notificación; el servicio y el stream siguen) y el texto depende del estado del stream (§6 de SPEC-003): «Transmitiendo la Segunda pantalla al teléfono» con frames en V1/V2 y «Segunda pantalla y controles conectados al PC» sin frames (V0). Tocar la notificación vuelve a la app y la notificación desaparece al terminar la sesión. Ver TEST-0214.
- **R27 (CR-153):** la vista de sesión muestra un botón de teclado con icono justo debajo del botón de ajustes. Al pulsarlo se abre el teclado del teléfono (IME) con el campo de la sesión sin esperar `keyboard_request`, y el texto se envía como `keyboard_input` (SPEC-006 §4, CR-044) por la sesión viva —LAN o canal SPP de Bluetooth—, es decir, por el medio que resuelva la sección «Transporte» (R25); no hay mensaje, transporte ni ruta nuevos. La apertura manual admite hasta 512 caracteres (cabe en `KEYBOARD_TEXT_MAX_BYTES`) y no se cierra por falta de demanda mientras haya sesión con Plugin elegido; con el overlay abierto el botón lo cierra enviando `cancel` (igual que «Cancelar»), y el overlay también se cierra con `keyboard_request on=false` del Plugin, al perder el Plugin o al terminar la sesión. **CR-165:** la acción Done del IME («Listo») oculta solo el teclado del teléfono sin enviar `keyboard_input`: el panel y el texto siguen abiertos y editables, tocar el campo vuelve a mostrar el teclado, y `confirm` queda reservado al botón «Aceptar». **CR-199:** si en ese momento no hay ninguna demanda `keyboard_request` vigente del juego (apertura manual), lo tecleado se escribe en la PC —la ventana con el foco— con un teclado virtual del Servidor, «Aceptar» pulsa Enter y «Cancelar» pulsa Esc; con demanda del juego el texto sigue yendo al form del `swkbd` (SPEC-006 §4). El wire y la app no cambian. Ver TEST-0263, TEST-0268, TEST-0304.
- **R31 (CR-165):** activar el interruptor NFC, Micrófono o Cámara de la sección «Gamepad» cuando el teléfono no tiene ese hardware no enciende el ajuste: la app muestra un toast que nombra el dispositivo ausente («Este teléfono no tiene NFC», «… micrófono», «… cámara») y el interruptor vuelve a apagado sin persistir el encendido. No se registra demanda, no se pide permiso de captura y el lector NFC no se activa. Con el hardware presente el interruptor conserva el comportamiento de R30 (persistencia y efecto en caliente). La comprobación usa las capacidades declaradas por el sistema del teléfono y no bloquea el arranque: la preferencia persistida se restaura tal cual. Ver TEST-0267.
- **R32 (CR-166, CR-168):** cada tarjeta de «Conexiones guardadas» muestra siempre un nombre visible en la línea principal y la dirección del servidor (IP o nombre mDNS) en la línea inferior. El nombre es el persistido en la vinculación, que la app rellena con el `device_name` del `pair_ack` (SPEC-001 §4.2, CR-168: el nombre del PC tal como lo anuncia el servidor); si el servidor no envía el campo, se conserva el nombre ya guardado y, en su defecto, la etiqueta local («Servidor Twinpad», string de recursos). El nombre se actualiza también al reanudar la sesión (§6). La IP no se oculta ni se sustituye por el nombre: las tarjetas nunca muestran solo la dirección. Ver TEST-0269, TEST-0271, TEST-0272.
- **R33 (CR-198, revisado por CR-213, CR-214 y CR-215):** la sección «HUD» del drawer muestra un slider «Métricas en pantalla» de 4 niveles excluyentes (0..3), con el nivel seleccionado visible. Todas las variantes del HUD viven en un mismo contenedor superior (`hud_metrics_container`, ancho completo) y comparten posición y alineación derecha; el nivel solo cambia el contenido visible dentro de él. Cada nivel muestra **solo** su capa; no acumula las capas anteriores:
  - **0 — Sin métricas** (por defecto): no se muestra nada de métricas en el HUD.
  - **1 — FPS**: muestra solo el chip de FPS/kbps actual.
  - **2 — Métricas en texto**: muestra solo una línea delgada a ancho completo en la parte superior de la sesión (fondo `bg_metrics_line`, texto claro monoespaciado 11 sp, sin salto de línea, con elipsis final y **alineado a la derecha**) con los MISMOS datos del panel visual: porcentaje de CPU y GPU, RAM usada/total en GB, VRAM usada/total en MB, FPS del juego y temperatura de CPU y GPU, separados por ` · `. Un dato que el host no reporta se pinta «—», igual que los gauges.
  - **3 — Métricas avanzadas** (nivel 4): muestra solo las líneas de «Métricas avanzadas» (`hud_stage` y `hud_stage_details`, R26), siempre visibles en este nivel; sin mensaje de etapas, `hud_stage` pinta «Métricas avanzadas» con «—» y `hud_stage_details` pinta los flujos conocidos.
  Los tres interruptores anteriores («Mostrar FPS», «Mostrar métricas en texto» y «Mostrar métricas avanzadas») se retiran. «Mostrar slider de métricas» (hoja de gauges, CR-079/R22) permanece como ajuste separado y no lo controla este slider. La fuente de las métricas en texto es la misma del panel: el `host_metrics` del Servidor (CR-076 v2); nunca se muestran las métricas del teléfono. El bloque no abre la hoja ni depende de ella y se refresca con el mismo tick de ≤1 s del chip de fps. El nivel se persiste como `metrics_level` (`OFF`/`FPS`/`TEXT`/`ADVANCED`); en instalaciones antiguas, sin esa clave, se toma el nivel más alto activo de `show_hud`, `metrics_text_over_stream` y `show_advanced_metrics` (avanzadas > texto > FPS), y esas claves se limpian al guardar. Sin cambio de wire, de mensajes ni de Servidor. Ver TEST-0303, TEST-0314, TEST-0315, TEST-061.
- **R28 (CR-158):** el monitor de espera del slider de métricas (la retícula de gauges a pantalla completa de R22) solo se abre cuando **no hay conexión**: con la sesión viva (U4/U6) el slider conserva el modo vigente aunque no lleguen cuadros, de modo que `INTERRUPTED` (timeout de 2 000 ms de SPEC-003 §6) no tapa el vídeo. La pérdida de conexión se confirma tras un margen anti-parpadeo de 2 500 ms: si la sesión vuelve dentro del margen, el monitor no llega a abrirse y la hoja sobre el vídeo se queda como estaba. Con transmisión, el modo sigue siendo la hoja (o `HIDDEN` con el slider apagado en el drawer). Ver TEST-0265.
- **R29 (CR-160, revisado por CR-205 y CR-212):** el drawer incluye «Ajustes de transmisión» con Transporte (Auto/Bluetooth/LAN) **debajo de HUD** y antes de «Debug»; no hay selectores de resolución ni de escalado. Ver R30 para el orden completo y los rótulos exactos. El volumen es un ajuste local persistente.
- **R30 (CR-161, revisado por CR-212 y CR-213):** el drawer presenta, en este orden: «Gamepad» con Volumen, NFC, Micrófono y Cámara; «Controles» con Mostrar botones, Distribución, el grupo «Controles táctiles» y su acción «Remapear botones táctiles», seguido del grupo «Controles físicos» y su acción «Remapear botones físicos»; «HUD» con el slider «Métricas en pantalla» de 4 niveles y su nivel visible, seguido del interruptor «Mostrar slider de métricas» (hoja de gauges, CR-079); «Ajustes de transmisión» con Transporte (Auto/Bluetooth/LAN) y su aviso; «Debug» permanece al final y conserva su contenido. Los grupos de distribución, mapeador y datos del dispositivo solo cambian de posición o rótulo: sus IDs, comportamiento y persistencia no cambian. Los interruptores del drawer ocupan el ancho del contenido, de modo que sus controles quedan alineados sobre el mismo borde derecho, como el slider y los botones de ancho completo (CR-162). Ver TEST-061.

## 12. Contracts

| Contract | Canonical source | Notes |
|---|---|---|
| Payload del QR | SPEC-001 §4.1 | referencia; ninguna copia local |
| Mensajes del Handshake | SPEC-001 §4.2 | referencia; el cliente es interoperable con cualquier implementación conforme |
| Tabla de mensajes de UI | este SPEC §9 | canónica para la app; cambio de texto → CR |
| Selección y lista de Plugins | SPEC-006 §4/§12 | `game_select`/`game_selected`; la app no trata una fuente como activa hasta su confirmación |

## 13. Examples (Given / When / Then)

```gherkin
Scenario: Vinculación exitosa desde la app
  Given permiso de cámara concedido y Servidor PC activo con QR vigente
  When el usuario escanea el QR y el Handshake de SPEC-001 §7 se completa
  Then la app muestra "Vinculado" y queda en U4 con la sesión activa en memoria

Scenario: QR de otra aplicación
  Given la cámara apuntando a un QR cuyo contenido no empieza con twinpad://v1
  When la app decodifica el QR
  Then muestra "QR no válido" (E5) y no abre ninguna conexión

Scenario: Servidor no disponible
  Given un QR válido cuyo server_addr:server_port no responde en 5 s
  When la app intenta la conexión TCP
  Then muestra "Servidor no disponible" (E1) y vuelve a U5 — REQ-001 AC-3

Scenario: QR expirado reportado por el servidor
  Given un QR escaneado más de 300 s después de emitido según el servidor
  When el servidor responde pair_error E2
  Then la app muestra "QR expirado, generar uno nuevo" (E2) — REQ-002 AC-3

Scenario: Permiso de cámara denegado
  Given el permiso de cámara no concedido
  When el usuario pulsa "escanear QR" y deniega el permiso
  Then la app muestra "Se necesita la cámara para escanear el QR" y permanece en U1
```

## 14. Invariants

- U4 solo se alcanza con un `pair_ack` recibido y verificado (SPEC-001 §7); jamás por timeout ni por escaneo solo.
- Ninguna cadena de §9 contiene token, clave de sesión ni proof (R3).
- Tras cualquier error, la app queda en U5 con el mensaje exacto de la tabla §9 y sin recursos de cámara/socket abiertos.
- El campo `message` del `pair_error` nunca se muestra en UI (§9).

## 15. What "complies" means

An implementation complies with this SPEC if and only if: all preconditions are honored, all flows produce the defined outputs, every error row is reproduced by its trigger, every edge case behaves as defined, all invariants hold, and all verification tests (§16) pass. Anything not defined here is NOT required — do not invent requirements.

## 16. Verification

| Aspect | Verified by |
|---|---|
| Main flow (escaneo → Vinculado) | TEST-010 |
| Selección y estado de fuente tras Pairing | TEST-053 |
| E1 Servidor no disponible | TEST-011 |
| E5 QR inválido + PERMISO denegado | TEST-012 |
| E2/E3 mensajes desde `pair_error` | TEST-013 |
| Edge cases: cancelar, segundo plano, código desconocido, rotación | TEST-014 |
| Auto-selección con una fuente, lista con varias y fuente confirmada | TEST-053 |
| Selección obsoleta eliminada ante cambio de liveness | TEST-055 |
| Landscape habitual fijo, barras del sistema inmersivas | TEST-059 |
| Monitor gyro opt-in dibuja orientación absoluta de sensor y paleta semántica (CR-016/CR-018) | TEST-078 |
| Lista «Distribución»: default Twinpad, migración del interruptor Nintendo y sin efecto sobre el wire (CR-196) | TEST-0301 |
| Entrada manual del código (§8.4: U1 → U3 y E5, sin cámara; trim §10) (CR-060) | TEST-0124 |
| Cuatro anillos GPU · CPU · RAM · VRAM con VRAM usada/total y sin FAN (CR-086) | TEST-0177, TEST-0180, TEST-0181 |
| Brillo de carga continuo sobre el arco lleno, sin gasto con la vista oculta (CR-086 v2) | TEST-0182 |
| Sección «Transporte» del drawer: persistencia de `transport_mode` y efecto Auto/Bluetooth/LAN en la ruta (CR-142) | TEST-0237 |
| Aviso del drawer cuando el transporte elegido no tiene canal operativo (CR-142) | TEST-0238 |
| Botón de teclado de la sesión: apertura manual, cierre y visibilidad frente a `keyboard_request` (CR-153) | TEST-0263 |
| Bloque de métricas en texto con los datos del panel visual y «—» sin dato (CR-198) | TEST-0303 |

## 17. Open questions

- Ninguna abierta. Fuera de alcance declarado: reutilización de sesión en segundo plano (SPEC-001 §8.2 la define en el protocolo; su UX específica llegará con su propio SPEC si se requiere), Motor HID (REQ-003) y Segunda pantalla (REQ-004).

## Definition of Done

- [x] Deterministic: two readers cannot reasonably interpret any statement differently.
- [x] All flows, errors and edge cases enumerated — no "etc.", "and so on", "as appropriate".
- [x] Every error and edge case has exact expected behavior.
- [x] Inputs/outputs fully enumerated with types and constraints.
- [x] No implementation detail (frameworks, file names, SQL, endpoints' internals) beyond the boundary contract.
- [x] Every aspect has a TEST row; rows mirrored in traceability.md.
- [x] No contradictions with the implementing REQ.
- [x] No placeholders; Status updated.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.41.0 | 2026-12-15 | Owner + Buffy (agente) (CR-215) | R33: todas las variantes de métricas del HUD en un contenedor único superior, misma posición y alineación derecha; sin cambio de lógica |
| 1.40.0 | 2026-12-15 | Owner + Buffy (agente) (CR-214) | R18/R26/R33: niveles excluyentes (solo la capa indicada), nivel 4 avanzado siempre visible con «—» sin datos y línea de métricas en texto alineada a la derecha; TEST-0315 |
| 1.39.0 | 2026-12-15 | Owner + Buffy (agente) (CR-213) | R18/R30/R33: slider único de 4 niveles para las métricas del HUD, retiro de los tres interruptores, persistencia `metrics_level` con migración y métricas en texto en una sola línea delgada superior; TEST-0303/0314/061 |
| 1.38.0 | 2026-12-15 | Owner + Buffy (agente) (CR-212) | R29/R30: «Ajustes de transmisión» (Transporte) se mueve debajo de HUD y antes de Debug; TEST-061 |
| 1.37.0 | 2026-12-15 | Owner + Buffy (agente) (CR-211) | R19: cambiar la distribución en caliente reevalúa el estado pulsado del mando físico y emite el reporte con el intercambio vigente; TEST-0313 |
| 1.36.0 | 2026-12-15 | Owner + Buffy (agente) (CR-209) | §6 U4/R24: «Desconectar» cierra la sesión y conserva la conexión guardada; «Olvidar» revoca en el servidor y borra la vinculación local; TEST-0195/0312/0219 actualizados |
| 1.35.0 | 2026-12-15 | Owner + Buffy (agente) (CR-205) | R12/R13/R17/R25/R29: sin selectores de resolución ni escalado; resolución nativa fija (`w/h=0/0`), encuadre automático con relación de aspecto y limpieza de preferencias retiradas; TEST-061/069/086/0151/0152/0183 actualizados |
| 1.30.0 | 2026-12-10 | Owner + Buffy (agente) (CR-185) | R26a: `HW` lo reporta el SDK y la línea no incluye etapa `hardware_encoder` del Plugin; se retira el reinicio de ventana por recreación del encoder (vive en el SDK) |
| 1.28.0 | 2026-11-29 | Owner + Buffy (agente) (CR-166) | R32: las tarjetas de conexiones guardadas muestran nombre + IP |
| 1.29.0 | 2026-11-29 | Owner + Buffy (agente) (CR-168) | R32: el nombre visible sale del `device_name` del `pair_ack` (nombre del PC); la etiqueta local queda como respaldo; TEST-0271/0272 |
| 1.27.0 | 2026-11-29 | Owner + Buffy (agente) (CR-165) | R27: la acción Done del IME solo oculta el teclado (sin `confirm`) y R31: interruptor sin hardware → toast y apagado |
| 1.26.0 | 2026-11-29 | Owner + Buffy (agente) (CR-162) | R18/R30: el interruptor del HUD se rotula «Mostrar FPS» y todos los interruptores del drawer ocupan el ancho del contenido para alinear sus controles; TEST-061 |
| 1.4.0 | 2026-10-27 | Product owner (CR-025) | R12/R13: modo de escalado contain/expand local y toque filtrado a la imagen visible |
| 1.5.0 | 2026-10-27 | Product owner (CR-026) | R14: pantalla limpia durante V1/V2, sin textos superpuestos ni marco de controles || 1.6.0 | 2026-10-27 | Product owner (CR-027) | R15: el drawer cambia el slider de calidad JPEG por bitrate objetivo (1.000–30.000 kbps, default 8.000) enviado en `video_config.bitrate_kbps` | 1.7.0 | 2026-10-28 | Product owner (CR-029) | R16: el drawer elimina el selector FPS; emisión sin tope de tasa y `video_config` sin fps |
| 1.8.0 | 2026-10-28 | Product owner (CR-030) | R17: la opción de resolución del drawer define la resolución de emisión del GamePad (DRC), reenviada vía `video_config` w/h y aplicada en Cemu |
| 1.9.0 | 2026-11-04 | Product owner (CR-074) | R17: upscale bidireccional del DRC y opción «Nativa» (0/0) en el drawer; default intacto (1080p) |
| 1.9.0 | 2026-10-28 | Product owner (CR-031) | Defaults de fábrica: 1920×1080 (R17), contain (R12), bitrate 30.000 kbps (R15); R18: "Mostrar fps" y "Mostrar botones" activados por defecto |
| 1.10.0 | 2026-10-28 | Product owner (CR-032) | R19: interruptor "Distribución Nintendo" en el drawer (preferencia local persistente, apagado por defecto), táctil y mando físico, wire sin cambios; TEST-089/090 |
| 1.31.0 | 2026-12-14 | Owner (CR-196) | R19: el interruptor pasa a lista de distribuciones de fábrica (Twinpad por defecto, XBOX, PlayStation y Nintendo), con migración de la preferencia anterior; TEST-0301 |
| 1.32.0 | 2026-12-14 | Owner (CR-196) | R19: se retira DS de la lista; quedan Twinpad, XBOX, PlayStation y Nintendo |
| 1.33.0 | 2026-12-14 | Owner + Buffy (agente) (CR-198) | R33: interruptor «Mostrar métricas en texto» con los datos del panel visual (CPU, GPU, RAM, VRAM, FPS y temperaturas del host) como líneas sobre el vídeo; TEST-0303 |
| 1.11.0 | 2026-11-01 | Buffy (agente) (CR-060) | Entrada manual del código de vinculación sin cámara (§3, §4, §8.4, §9-E5, §10, §11-R20); wire y criptografía sin cambios; TEST-0124 |
| 1.12.0 | 2026-11-01 | Buffy (agente) (CR-056 + CR-057) | U6 «Reconectando»: corte en U4 entra a U6 e intenta `pair_resume` mientras la retención de 60 000 ms viva (SPEC-001 §8.2); U2→U3 y U1→U3 resuelta `s` vía mDNS (SPEC-009) antes de abrir TCP; TEST-0130/0131/0134 |
| 1.14.0 | 2026-11-26 | Buffy (agente) (CR-121) | R23: notificación de la sesión visible en segundo plano — permiso `POST_NOTIFICATIONS` pedido al entrar en sesión y texto que distingue transmisión (V1/V2) de sesión conectada; TEST-0214 |
| 1.17.0 | 2026-11-28 | Owner + Buffy (agente) (CR-146) | R25 revisada (Bluetooth = solo control e inputs; medios siempre LAN) y R26 nueva: transporte por flujo en «Métricas avanzadas» junto a `HW`/`E`/`S` |
| 1.18.0 | 2026-11-28 | Owner + Buffy (agente) (CR-147) | R26a: los detalles de «Métricas avanzadas» se refrescan en ≤1 s y `HW` describe el backend vigente (ventana de métricas reiniciada al recrear el encoder) |
| 1.19.0 | 2026-11-28 | Owner + Buffy (agente) (CR-148) | R26: `Inputs:` rotula la ruta real de los `input_report` (sesión SPP de Bluetooth o HID de Bluetooth), nunca la preferencia del drawer; TEST-0259 |
| 1.21.0 | 2026-11-28 | Owner + Buffy (agente) (CR-153) | §5 + R27: botón de teclado bajo el botón de ajustes que abre el IME sin `keyboard_request` y envía `keyboard_input` por la sesión (LAN o SPP según «Transporte»)
| 1.23.0 | 2026-11-29 | Owner + Buffy (agente) (CR-158) | R28: el monitor de espera solo se abre sin conexión (un corte fugaz con la sesión viva no tapa el vídeo) y la pérdida de sesión espera 2 500 ms antes de abrirlo; TEST-0265 |
| 1.25.0 | 2026-11-29 | Owner + Buffy (agente) (CR-161) | R30: Gamepad (Volumen, NFC, Micrófono, Cámara) antes de Controles (botones, distribución, remapeos táctil/físico); rótulos solicitados y orden de HUD; Debug intacto; TEST-061 |
| 1.24.0 | 2026-11-29 | Owner + Buffy (agente) (CR-160) | R29: drawer reorganizado en Transporte antes de Escalado, luego Controles, Gamepad (incluye volumen), HUD y Debug; solo cambia agrupación y orden; TEST-061 |
| 1.22.0 | 2026-11-29 | Product owner + Buffy (agente) (CR-156) | R17/R18: defaults de instalación nueva Nativa (`0/0`) y «Mostrar fps» apagado; botones táctiles activados, preferencias ya persistidas conservadas; TEST-069/0151 |
| 1.20.0 | 2026-11-28 | Buffy (agente) (CR-150) | R25: aviso cuando el receptor solo consume la sesión (Cemu) y la sesión viva va por LAN con Bluetooth elegido; sin cambio de wire; TEST-0238 |
| 1.15.0 | 2026-11-26 | Buffy (agente) (CR-102) | R24/§6: «Desconectar dispositivo» envía `pair_revoke` en un socket nuevo y olvida la vinculación sin esperar `pair_ack`; TEST-0195 |
| 1.16.0 | 2026-11-27 | Buffy (agente) (CR-142) | §5 + R25: sección «Transporte» (Auto/Bluetooth/LAN) en el drawer de ajustes, persistente y aplicada a la ruta de SPEC-004 §8.3, con aviso en vivo cuando la opción elegida no tiene canal operativo; TEST-0237/0238 |
| 1.13.0 | 2026-11-06 | Buffy (agente) (CR-085 + CR-086) | R22 definitiva: cuatro anillos compactos GPU · CPU · RAM · VRAM con color propio, FPS grande y temps CPU/GPU; FAN se retira de la UI; VRAM como RAM (usada al centro, arco usada/total) con «—» sin par válido, transición circular de 700 ms y brillo de carga continuo de 1800 ms que solo corre con dato y vista visible (v2); TEST-0177/0180/0181/0182 |
| 0.1.0 | 2026-10-07 | Twinpad team | Initial draft: lado app de REQ-002 (escaneo + Pairing UI) sobre el contrato de SPEC-001 |
| 1.0.0 | 2026-10-07 | Twinpad team | `Approved` (decisión del dueño, 2026-10-07); DoD verificado |
| 1.1.0 | 2026-10-18 | Product owner + Twinpad team (CR-010) | Auto-selección de Plugin único, lista de elección para varios y confirmación antes de presentar sus medios |
| 1.2.0 | 2026-10-18 | Product owner + Twinpad team (CR-011) | Landscape habitual fijo y modo inmersivo sin barras de estado/navegación |
| 1.3.0 | 2026-10-22 | Product owner + Twinpad team (CR-016) | Monitor gyro opt-in persistente en la app Android, sin alterar inputs ni protocolo |
| 1.3.1 | 2026-10-22 | Product owner + Twinpad team (CR-018) | Precisa paleta común y muestra la orientación absoluta que Android reporta |
