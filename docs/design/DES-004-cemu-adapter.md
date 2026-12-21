# DES-004 — Adaptador Cemu bidireccional (CR-005/CR-006/CR-007/CR-008/CR-009/CR-010/CR-012/CR-013/CR-014/CR-015/CR-016/CR-017/CR-018/CR-019/CR-020/CR-021/CR-034/CR-035/CR-038/CR-119)

| | |
|---|---|
| ID | DES-004 |
| Title | Realización del adaptador experimental Cemu bidireccional |
| Version | 1.26.0 |
| Status | `Draft` |
| Owner | Eng |
| Realizes | SPEC-003 §4–§16; SPEC-004 §4/§7/§12; SPEC-005 §8.4; SPEC-006 §3/§4/§7/§9/§12/§16 (CR-005/CR-006/CR-007/CR-008/CR-009/CR-010/CR-012/CR-013/CR-014/CR-015/CR-016/CR-017/CR-018/CR-019/CR-020/CR-021/CR-119/CR-126/CR-187) |
| Depends on | DES-003, ADR-007, ADR-008 |
| Last updated | 2026-12-12 |

## 1. Overview

Cemu es la primera integración host del Plugin SDK. Al cargar un título inicia `TwinpadClient` y solicita la conexión automáticamente contra el Servidor PC ya disponible; no inicia ni reutiliza el proceso del Servidor, no consulta el QR y no ofrece un inicio de conexión manual (CR-119). El menú Twinpad solo ofrece Configuraciones. El SDK/Plugin es headless.

Con sesión activa, Android selecciona el Plugin por `game_id`. Para Cemu, el readback DRC alimenta siempre el intento de H.264 hardware cuando existe un backend utilizable, con fallback a OpenH264 CPU; no hay preferencia local ni opción de GUI para desactivarlo (CR-186). CR-036: el readback Vulkan del DRC acepta los formatos RGB8/RGBA8/BGRA8 (unorm/srgb) hasta 4K (buffer de 3840×2160×4 por slot, 2 slots desde CR-042), convierte en una sola pasada a RGBA con los canales en el orden del wire, registra todo descarte en el log (una vez por sesión, con motivo) y repite el último frame del DRC cada ≤100 ms sin frame nuevo; el encoder no se recrea por cadencia medida. CR-189: cada slot terminado se publica una sola vez y en orden de secuencia en cuanto su command buffer termina, sin esperar al siguiente callback de captura del DRC. El encoder, la conversión y el escalado viven en el SDK (CR-182), que conserva la dependencia ffmpeg y su requisito de backend VAAPI completo en Linux/AMD (CR-039). La ruta hardware verifica el contrato AVC Baseline (66) o Main (77), nivel ≤4.2, 4:2:0, sin B-frames, Annex B e IDR con SPS/PPS (CR-041); si la inicialización, configuración o codificación no lo cumple, reinicia con OpenH264 CPU conservando dimensiones y FPS (todo dentro del SDK); el rate-control CPU limita su tasa máxima al bitrate configurado para no superar el crédito del relay UDP; el SDK publica las AU Annex B al Servidor, que las relaya cifradas sin transcodificar al Android que se autenticó por TCP 8425. Inputs y `stream_start/stop` siguen por el canal Pairing NDJSON. No se envía `session_key` a Cemu. Los callbacks de audio TV y DRC conservan las rutas locales/Android independientes de CR-012. Screenshots independientes de Cemu no cambian.

## 2. Fit with the architecture

- Components touched: Adaptador experimental Cemu y Servidor PC.
- Boundary rules respected: app → sesión autenticada → servidor → IPC localhost; Cemu no accede a la sesión LAN ni elude Pairing. El endpoint QR se enlaza a `127.0.0.1` solamente y queda para la web local/Decky; Cemu no lo consulta (CR-119).
- New components introduced: ninguno; `TwinpadClient` solo conecta al Servidor disponible y no gestiona su proceso ni dibuja QR.

## 3. Domain model

- `TwinpadInputState`: último snapshot válido y secuencia recibido del Servidor; se reinicia al terminar la conexión del título.
- `Cemu host lifecycle`: se conecta automáticamente al cargar el título, anuncia `cemu` y reintenta mientras el título siga activo; no inicia/reutiliza el Servidor ni presenta QR.
- `VPADStatus_t`: recibe el estado Twinpad más reciente cuando ese VPAD está mapeado con Twinpad (o no tiene controladores); controles locales de ese VPAD no se combinan. Un VPAD configurado solo con DualSense/SDL conserva la ruta normal de Cemu y el Servidor vuelve a espejar el `input_report` en el DualSense virtual (CR-187).
- `Temporary Player 1 VPAD`: InputManager crea un VPAD en memoria al conectarse Twinpad solo si no hay uno para Jugador 1; el objeto es propiedad temporal del adaptador, no se persiste y se retira al desconectar. Un VPAD existente nunca se reemplaza. `Twinpad 1/2` es la ruta directa recomendada (táctil, giro y dos jugadores); `DualSense` es el mando virtual estándar y sigue operativo si el usuario lo elige en Input Settings (CR-187).
- `DRC source`: textura GamePad publicada por el adaptador a la tasa configurada del stream, máximo 60 fps; Separate GamePad View permanece independiente.
- `Amiibo virtual`: tag NTAG215 leído por NFC del teléfono y montado en el HLE `nn::nfp` como tag virtual (CR-126). Se identifica por el UID de 7 bytes y su copia cifrada vive en `<userData>/twinpad/amiibo/<uid>.bin` (532 B); los cambios que el juego escribe van a esa copia, nunca al tag físico.
- `Twinpad gyro monitor`: preferencia local host opt-in (default false); conserva las muestras inerciales recibidas y el estado fusionado de VPAD, y los visualiza en una ventana wxWidgets externa y redimensionable (640×480 inicial, mínimo 480×360). Muestra aceleración Android en m/s², velocidad angular Android en rad/s y orientación fusionada VPAD en vueltas; el diagrama usa yaw verde, pitch rojo y roll azul. Sin muestras válidas indica espera; si la fusión no tiene salida indica espera VPAD. No envía mensajes ni toca los datos de juego.

## 4. Interfaces

| Interface | Contract | Notes |
|---|---|---|
| Host Cemu → Servidor PC | Conexión automática al cargar el título, CR-119 / SPEC-006 | cliente 8421; sin gestión del proceso ni QR |
| Android session → Servidor PC | SPEC-004 `input_report`; SPEC-006 `game_select` | sesión autenticada, selección por `game_id` |
| Servidor PC → Cemu Plugin | SPEC-006 `input_report` snapshot por NDJSON/LF | conexión primaria IPC; snapshot inicial + cada actualización aceptada |
| Cemu → Servidor PC | SPEC-006 anuncio + canal media del SDK (8426) | IPC localhost; el AU viaja como [header 32 B LE][Annex B] por el canal media del SDK (CR-182); `game_frame` NDJSON Base64URL queda de fallback |
| Servidor PC → Android media | SPEC-003 v1.5.0 §§4.2–4.3 | listener TCP 8425, mutual HMAC, HKDF-SHA256, AES-256-GCM, counter por conexión |
| Cemu → SDK (codec interno) | CR-182 / SPEC-003 §4.3 | El adaptador entrega píxeles RGB/RGBA/BGRA y el SDK hace conversión, encuadre, escalado y encoder (hardware con fallback OpenH264 CPU; contrato AVC Baseline/Main nivel ≤4.2, CR-041) con el framing del canal media |
| Cemu salida TV → dispositivo de audio PC | callback TV de Cemu y `g_tvAudio` | Solo salida local PC; no se captura ni publica en Twinpad; independiente del estado Android (CR-012) |
| Cemu audio DRC → Servidor PC | SPEC-005 / SPEC-006 `game_audio_*` | PCM estéreo GamePad/DRC por canal IPC de audio existente; única fuente de Cemu que se retransmite a Android |
| Cemu salida GamePad DRC → dispositivo PC | callback DRC de Cemu y `g_padAudio` | Conserva salida local y control de volumen DRC; además del PCM IPC, no combinado con TV (CR-012) |
| Servidor PC → Android | SPEC-003 / SPEC-005 | únicamente si el Plugin Cemu está confirmado para la sesión |
| Android session → Servidor → Cemu | SPEC-006 `amiibo_tag` (CR-126) | lectura NFC de solo lectura: `present`, `uid` (14 hex) y volcado NTAG215 de 540 B en base64url; Cemu consume 532 B |

## 5. Data model and persistence

| Store | Schema | Migrations | Retention |
|---|---|---|---|
| Estado del adaptador | `TwinpadInputState` + último `seq` en memoria | Ninguna | Reiniciado al conectar/desconectar o salir del título; incluye muestra `motion` y timestamp del último evento de sensor |
| Propiedad de input server | `Option<SessionId>` en memoria | Ninguna | Hasta desconexión de la sesión |
| Preferencia gyro del host | `twinpad_show_gyro_monitor: bool` en config local Cemu; default false | Config XML existente | Hasta que el usuario la cambie |
| Copia virtual de Amiibo (CR-126) | `<userData>/twinpad/amiibo/<uid>.bin`, 532 B (`AmiiboRawNFCData`, cifrado como un dump Amiibo) | Ninguna: si el archivo no existe se crea con los primeros 532 B del volcado físico; si existe no se reimporta | Indefinida; se conserva al retirar el tag, al desconectar y al cerrar Cemu |

## 6. Internal flows

```mermaid
sequenceDiagram
  participant H as Cemu host
  participant S as Servidor PC
  participant A as Android session
  participant C as Cemu Plugin
  participant V as VPADController
  H->>C: iniciar SDK/Plugin al cargar el título y solicitar conexión
  C->>S: game_announce + game_frame + game_audio_* (PCM DRC/GamePad solamente)
  C->>C: callback TV → salida local del PC; callback DRC → salida local GamePad + publicación IPC
  A->>S: game_select(game_id=cemu)
  S-->>A: game_selected(game_id=cemu)
  A->>S: input_report(seq creciente)
  S->>C: snapshot inicial y actualizaciones input_report
  C->>C: poll_input() consulta el snapshot más reciente
  C->>S: DRC GameFrame hasta 60 fps + PCM DRC
  S->>A: video/audio adaptados solo de Cemu
  C->>S: camera_request(on) en cada transición HLE de cámara del juego (CR-038)
  S->>A: camera_request encolado/coalesced y re-emitido a la sesión vigente
  A->>A: gating: stream camera_frame solo con «cemu» seleccionado Y demanda vigente Y toggle del drawer activo (lente frontal por defecto)
  A->>S: camera_frame (H.264 320x240, 30 fps; lente seleccionada)
  S->>C: camera_frame → TwinpadCameraDecoder → nv12 → superficie CAM
  C->>S: mic_request(on) en cada transición MICOpen/MICClose del HLE mic (CR-035, SOLO DRC0)
  S->>A: mic_request encolado/coalesced y re-emitido a la sesión vigente
  A->>A: gating mic + RECORD_AUDIO: captura AudioRecord 32 kHz solo con «cemu» seleccionado Y demanda vigente
  A->>S: mic_chunk (PCM s16le mono 32 kHz, samples 32–32000)
  S->>C: mic_chunk → cola s16 drop-old de 1 s del adaptador
  C->>C: mic_updateOnAXFrame consume 96 muestras (3 ms) solo con cola fresca (≤ 250 ms) y demanda vigente; sin ellas, caminos Cemu existentes
  C->>S: keyboard_request (on=true texto+techo) al abrir/cambiar el HLE `swkbd`; on=false al cerrar (CR-044)
  S->>A: keyboard_request encolado/coalesced y re-emitido a la sesión vigente
  A->>A: overlay de teclado en PairingActivity solo con «cemu» seleccionado Y demanda vigente
  A->>S: keyboard_input (update del texto completo por edición; confirm = OK/Done; cancel = «Cancelar»)
  S->>C: keyboard_input → hilo de render aplica update al formString; confirm queda decidido; cancel cierra sin decidir
  C->>C: el texto va al buffer del juego; la pantalla del teclado Cemu permanece apagada
  A->>A: lector NFC solo con Twinpad visible, sesión vinculada y «cemu» seleccionado; lee el tag (solo lectura)
  A->>S: amiibo_tag(present=true, uid, data=540 B NTAG215) al completar la lectura (CR-126)
  S->>C: amiibo_tag validado → solo al Cemu vivo seleccionado; sin destino se descarta
  C->>C: crea <userData>/twinpad/amiibo/<uid>.bin con los primeros 532 B si falta; si existe, conserva el progreso virtual
  C->>C: nnNfp_touchNfcTagFromFile + refresco de presencia cada ~250 ms (nnNfp_update desmonta a los 1500 ms)
  A->>S: amiibo_tag(present=false) al retirar el tag, salir, pausar o cambiar de juego
  S->>C: amiibo_tag(present=false) → nnNfp_unloadAmiibo; la copia y sus cambios se conservan
  S->>V: aplica snapshot al VPAD emulado
  V->>V: mapea motion AndroidDSU→DSU y alimenta WiiUMotionHandler/Mahony
  V-->>H: MotionSample fusionado actualiza VPADStatus
  Note over V: si falta VPAD Player 1, InputManager crea uno temporal en memoria
  Note over V: al desconectar retira solo el VPAD temporal; los perfiles no cambian
```

Audio/input/selección mantienen los contratos existentes. El video usa el framing cifrado binario SPEC-003; al cambiar fuente, dimensión o Pairing se cierra/reinicia el canal y el encoder comienza con IDR. El Servidor nunca captura, decodifica ni genera medios. El snapshot de input se consulta por polling; `InputManager` lo inyecta solo en el VPAD mapeado con Twinpad, y un VPAD configurado con DualSense/SDL usa su ruta normal mientras el Servidor espeja el reporte en el DualSense virtual (CR-187).

### 7.1 Micrófono del teléfono bajo demanda (CR-035)

El micrófono de la DRC0 se alimenta EXCLUSIVAMENTE bajo demanda (pedido del
owner): el HLE `mic` de Cemu emite `mic_request on=true/false` en las
transiciones MICOpen/MICClose del juego y `ConnectPrimary` lo re-emite tras
`game_announce` para sobrevivir reconexiones. Del lado Cemu, `mic_chunk` se
valida estrictamente (samples 32–32000, `2·samples` bytes s16le) y se
encola FIFO s16 con drop-old a 1 s; `ConsumeMicSamples` exige demanda
vigente y frescura ≤ 250 ms, y `mic_updateOnAXFrame` consume 96 muestras
por frame de AX con precedencia sobre el dispositivo del PC y el blow mic.
Del lado Android, la captura AudioRecord a 32 kHz (mono, s16, bloques de
480 muestras) arranca solo con juego «cemu» seleccionado Y `mic_request`
con demanda vigente; sin permiso `RECORD_AUDIO` se solicita una vez y sin
concesión no hay captura. Cambiar de juego, cerrar la sesión o una
desconexión reseatea la demanda y para la captura.

### 7.2 Cámara del teléfono bajo demanda (CR-034)

El video de cámara llega a Cemu por el canal de sesión como `camera_frame`
(H.264 320x240, 30 fps). Android solo envía si el juego «cemu» está
seleccionado Y `camera_request` tiene demanda vigente (CR-038) Y el usuario
activó el toggle `Enviar cámara al GamePad` del drawer (opt-in, frontal por
defecto, selector frontal/trasera persistente). El Servidor enruta la línea
solo al Plugin Cemu vivo. `TwinpadCameraDecoder` valida (320x240, base64url,
access unit no vacía) y decodifica: cada IDR lleva SPS/PPS delante y la
salida se convierte a NV12 (`ConvertToNv12`, Y plano + UV entrelazado); el
HLE `camera` copia el frame más reciente a la superficie CAM del juego
(`CopyLatestNv12`); sin frames nuevos el juego conserva la última imagen.

### 7.3 Teclado del juego: Android IME en lugar del teclado emulado (CR-044)

Cuando un juego abre el `swkbd` HLE y Twinpad está conectado (canal IPC
primario vivo), Cemu suprime el teclado emulado en pantalla y emite
`keyboard_request` con el estado vigente del form: `on=true` con el texto
completo en base64url UTF-8 y el techo de caracteres al aparecer/reaparecer y
en cada cambio del form (init, keyInput, update del teléfono);
`on=false` al desaparecer (confirm/cancel/cierre del juego). El Servidor
encola con coalescing (FIFO drop-old, techo 8) y re-emite la última demanda a
la sesión que (re)seleccione el juego. La app Twinpad muestra su overlay de
teclado (IME del sistema de Android en el campo de texto) solo con «cemu»
seleccionado Y demanda vigente, y responde con `keyboard_input` de texto
completo: `update` por cada edición (texto base64url vacío permitido, borra
todo el form), `confirm` del botón OK/acción Done y `cancel` de «Cancelar».
El adaptador valida el mensaje estrictamente (acción conocida, texto solo en
`update` ≤ 2048 bytes, hueco permitido, base64url inválido descartado), encola
las transiciones con descarte si excede 8 pendientes y las aplica en el hilo
de render: `update` sustituye el formString (changeString visible para el
juego y demanda reagrupada), `confirm` queda decidido y `cancel` cierra el
form sin decidir (el form queda sin validar; «retrocede»). Sin Twinpad, el
overlay local del swkbd funciona exactamente como siempre.

CR-165: con Twinpad conectado el teclado físico del PC NO alimenta el form.
Los manejadores de caracteres de la ventana principal y de la vista del
GamePad consultan `swkbd_localKeyboardInputAllowed()` (form activo Y sin
Twinpad conectado) antes de llamar a `swkbd_keyInput`; la acción Done del IME
del teléfono tampoco emite `confirm` —solo oculta el teclado del teléfono—,
así que el único texto que llega al formString es el `update` completo del
teléfono y no se duplica con lo tecleado en el PC.

### 7.5 HUD del teléfono con métricas por etapa (CR-053)

El Plugin promedia por ventana de 5 s solo las etapas que ejecuta el
adaptador (`readback_copy`, `readback_ready`, `pixel_convert`) y cuenta los
eventos de flujo (`drc_callback`, `capture_accepted`, `readback_queued`,
`readback_completed`, `readback_slot_busy`, `frame_queued`; ver §7.4 y
log `[TwinpadPerf]`). La conversión RGB→YUV, el escalado, el encoder
(`hardware_encoder`/`openh264`), el pipeline de encode, Base64/JSON y el IPC
ya no existen en Cemu: los ejecuta el SDK (CR-182) y su telemetría cuenta
publicados, codificados y bytes. En cada flush (hilo FrameLoop, misma pasada
`exchange(…,0)` que el log — snapshot único) compone una línea NDJSON
`{"type":"video_stage_stats","window_ms":5000,"stages":[…],"events":[…]}`
y la encola en la cola de envío del canal primario con la política drop-old
del video: es telemetría, nunca bloquea al encoder; si se pierde, la ventana
siguiente de 5 s repone datos.

CR-147 separa la cadencia del log de la del HUD. La ventana de 5 s sigue
siendo la del log (`[TwinpadPerf]`, resumen mic incluido), pero los detalles
de la línea se refrescan cada ≤1 000 ms (`kHudRefreshIntervalMs`) y además al
cerrar cada ventana: `twinpad_video_metrics::BuildStatsLine` (envoltorio de
`twinpad_client_build_stats_line`, que serializa la línea) es el único lugar
que la compone, con `hw` = `IsHardwareEncoderActive()` en el instante del
envío, `E`/`S` = geometría de entrada/salida del SDK y las etapas y eventos
de la última ventana cerrada (una línea de solo detalles ocultaría el chip de
etapas, que la app sustituye entero). Como el encoder y sus recreaciones
viven dentro del SDK, la ventana del adaptador no contiene etapas de encoder
y no necesita reiniciarse: `HW` es siempre el backend vigente al enviar.
Como la cola de envío del canal primario es de 4 posiciones con drop-old, una
línea de estadísticas con la cola llena se descarta a sí misma (CR-147): el
refresco siguiente repone los datos sin desplazar un AU de vídeo. TEST-0258.

El Servidor valida la línea con la variante `GameMsg::VideoStageStats` (dir:
ventana 10–10000 ms, catálogos canónicos, `count` 1–100000, `avg_us ≤ max_us`,
sin entradas repetidas, sin campos desconocidos; igual catálogo en
`core::game` y en el codec Android), retiene solo la última por juego en el
registro (la nueva reemplaza a la previa) y la drena a cada sesión del
teléfono con ese juego seleccionado — la misma ruta de demanda de
rumble/cámara/mic/teclado. La app (`VideoStageStatsCodec`) la muestra como
segunda línea del HUD bajo el chip de fps/Mbps con rótulos cortos:
«pix 0.2 ms (0.5 ms) · b64 55 µs (90 µs) · 120 ev»; sin datos vigentes la
línea se oculta. Atribución de tirones en vivo sin leer el log de Cemu.

### 7.6 Canal media binario Plugin→Servidor (CR-054)

El tramo Plugin→Servidor del video deja el NDJSON primario por un canal
binario dedicado en loopback, puerto **8426** (mapa: 8421 IPC primario,
8422 audio SDK, 8423 QR, 8424 hook E2E, 8425 media del teléfono, **8426
media del SDK**). El SDK abre la conexión, ejecuta el handshake NDJSON
de una línea `{"type":"game_media_start","game_id":"cemu"}` y a partir de
ahí envía cada AU H.264 como `[header de 32 bytes little-endian][anexo tal
cual]`:

| offset | tamaño | campo | válido |
|---|---|---|---|
| 0 | 2 | `magic` | `0x5457` («TW») |
| 2 | 8 | `gfn` | monotónico desde 0 por conexión |
| 10 | 8 | `ts_capture_us` | monotónico del encoder |
| 18 | 1 | `idr` | 0 o 1 |
| 19 | 2 | `w` | 16–3840 (SPEC-003 §4) |
| 21 | 2 | `h` | 16–2160 (SPEC-003 §4) |
| 23 | 4 | `len` | 1–4 MiB |
| 27 | 1 | `fmt` | 1 (H.264) |
| 28 | 4 | reservado | 0 |

Reglas del canal: el Servidor valida el handshake (`GameMsg::GameMediaStart`,
CR-054) y exige juego vivo (`has_live_game`, §14); un header inválido cierra
el canal; la ingest es idéntica a la rama H.264 NDJSON (`store_access_unit` +
`MediaHub::publish`, con la IDR-on-join de CR-051); **sin liveness propio** —
la vida del juego sigue siendo la conexión primaria y el EOF binario no
des-registra nada. El canal, el framing y el fallback viven en el SDK (CR-182): el adaptador
solo publica píxeles. El SDK abre el canal, envía cada `[header 32 B LE]
[anexo]` y deja la línea `game_frame` NDJSON para el fallback o para líneas
puras (`video_stage_stats` de §7.5, que nunca viajan por el binario). El
intento de conexión se repite en cada ciclo de reconexión del IPC; server sin
listener (o vuelo el canal) es silencioso y deja el NDJSON: peers mixtos
compatibles en ambos sentidos.

### 7.4 IDR inmediata al (re)conectar el canal media (CR-051)

SPEC-003 §8.2 manda que al (re)entrar un suscriptor al canal media el
servidor solicita IDR nueva. El Servidor dispara la solicitud justo tras
autenticar el cliente (después del nonce server): si el plugin Cemu está
vivo le envía una línea `{"type":"video_force_idr"}` por el IPC primario;
sin plugin o sin juego vivo la solicitud no tiene efecto. El adaptador
recibe la línea en su bucle de lectura, la valida (tipo exacto, sin más
campos relevantes) y marca la IDR del siguiente frame publicado
(`m_forceNextIdr`, atómica porque ahora cruza del hilo de lectura al de
encode): el primer AU que ve el teléfono es IDR con SPS/PPS en vez de
esperar la cadencia periódica de ~1 s del encoder. Sin cambio en el relay
binario ni en el perfil AVC; se añade esta línea server→Cemu al juego de
mensajes del IPC primario junto a `video_config`/`camera_frame`.

## 7. Concurrency

| Concern | Approach |
|---|---|
| Conexión automática | El host Cemu conecta al Servidor disponible al cargar cada título y reintenta cada 2 s; no gestiona el proceso ni presenta QR |
| Lectura/escritura IPC primary | TCP full-duplex; líneas NDJSON atómicas con LF |
| Escrituras al Plugin (CR-052) | El Servidor escribe con writer por entrada (`Arc<Mutex<TcpStream>>`) SUELTO del lock del registro: una escritura lenta (cámara/mic hasta ~4 MiB) bloquea solo su entrada; inputs, listas y bajas de cualquier juego nunca esperan detrás de un socket que no drena |
| Captura DRC, inputs y polling | La publicación DRC y el polling SDK no esperan por el socket Android; el snapshot input se protege con lock corto |
| Audio/input sobre Pairing | El Servidor serializa control/input como hoy; video H.264 usa TCP 8425 cifrado independiente, priorizado y ligado al Pairing |
| Encoder DRC | Hilo del adaptador procesa readback; intento hardware fijo con fallback OpenH264 CPU, reinicializado si cambia la configuración (CR-186); sin B-frames y respetando dimensiones/FPS configurados. CR-189: el frame se publica al terminar el command buffer del copy (hook de fence, mismo hilo de render), no en el siguiente callback de captura |
| Audio local Cemu vs stream Android (CR-012) | El callback TV alimenta solo `g_tvAudio`; el callback DRC alimenta `g_padAudio` y, en paralelo, el IPC PCM estéreo. No hay dependencia del socket de audio para alimentar el callback TV ni conversión de la salida TV a la fuente Android |
| Cambio de fuente | el estado de selección por sesión controla video/audio y el Plugin destino de input |
| Amiibo virtual (CR-126) | La lectura y la copia se aplican en el hilo del input loop del adaptador; `nnNfp_touchNfcTagFromFile`/`nnNfp_unloadAmiibo` toman el lock de `nn::nfp`, y el refresco de presencia lo toma `nnNfp_update` en el hilo del juego. El adaptador mantiene un único tag “presente” y no toca el archivo mientras `present` siga true. La copia se escribe solo desde `nnNfp_writeCurrentAmiibo` (hilo del juego, bajo el lock de nfp) |

## 8. Error handling

| SPEC error | Mechanism |
|---|---|
| Servidor ausente o reiniciado | reconectar y re-anunciar cada 2 s mientras el título permanezca activo |
| EOF, framing inválido o error de socket | marcar desconectado, descartar buffer parcial, resetear estado de input y reintentar |
| `seq` repetido/antiguo | descartar el reporte sin alterar VPAD |
| Muestra de sensor ausente o inactiva por más de 200 ms | no integrar datos incompletos/obsoletos; conservar la ruta local de movimiento y mostrar espera en monitor |
| Al salir del título | cerrar sockets y no reintentar hasta cargar otro título |
| Servidor no disponible | reintentar la conexión cada 2 s mientras el título permanezca activo; no iniciar el servidor ni mostrar QR |
| `amiibo_tag` inválido (campos extra, UID no hex de 14, volcado ≠ 540 B, `present:false` con datos) | el adaptador descarta la línea y no monta/desmonta nada; el estado vigente no cambia |
| Lectura NFC sin `nn::nfp` inicializado | el adaptador ignora el tag; el juego debe pedirlo de nuevo y el usuario vuelve a presentarlo |
| Copia virtual ilegible o corrupta al montar | `nnNfp_touchNfcTagFromFile` falla; el adaptador registra el error y no monta el tag (el archivo no se sobrescribe con el volcado físico si ya existía) |

## 9. Caching

| Cache | Invalidation | Failure mode |
|---|---|---|
| Último `TwinpadInputState` | nuevo socket, EOF o stop | regresar a controles locales luego de desconectar |
| Buffer NDJSON parcial | LF procesa línea; límite excedido/EOF lo descarta | desconectar y reintentar |

## 10. Algorithms

| Problem | Algorithm | Complexity | Justification |
|---|---|---|---|
| Enmarcado NDJSON | acumular bytes, extraer cada línea LF y parsear JSON completo | O(n) bytes | TCP no preserva límites de mensaje |
| Mapeo sticks | `int8 / 127.0f`, invertir Y para convención VPAD | O(1) | conserva rango −1…1 |
| Mapeo de touch | escalar 0…65535 a rectángulo TP del VPAD; al soltar conservar posición | O(1) | coincide con el rango de touch definido |
| Mapeo de muestras inerciales AndroidDSU a Cemu DSU | Android envía el marco AndroidDSU landscape exclusivo de la app (CR-022, CR-037); Cemu aplica gyro rad/s ×0.9 y aceleración m/s² ×(9.8066/100), y niega accel Y/Z antes de `processMotionSample` como DSUControllerProvider; `timestamp_us` determina Δt por muestra, que debe ser positivo y ≤200 ms. Cada muestra recibida entra en una cola FIFO acotada (32 slots, drop-old) en `TwinpadClient` y `VPADController::update_motion` drena la cola completa por frame, procesando cada muestra con su propio Δt a través de `WiiUMotionHandler`, que genera MotionSample fusionado para VPADStatus (CR-045) | O(1) por muestra, O(n) por frame con n muestras pendientes | Reutiliza la cadena de fusión Mahony/VPAD de Cemu; si Twinpad no es input activo la ruta local queda intacta (CR-021); en régimen estable quedan 0–1 muestras pendientes por frame |

## 11. Patterns applied

- **Snapshot de estado:** el VPAD no toma locks de red ni depende del framing/socket.

## 12. Traceability

| SPEC aspect | Where realized | Test |
|---|---|---|
| SPEC-004 touch y serialización del snapshot inercial | `core::input`, Kotlin `InputCodec`, `ProfileGyroController` | TEST-043, TEST-083 |
| Captura AndroidDSU→mapeo DSU→WiiUMotionHandler→VPADStatus | `TwinpadClient`, `TwinpadMotionMapper`, `VPADController::update_motion` | TEST-084 |
| CR-016/CR-017/CR-018 monitor Cemu externo con snapshot recibido, mapeo VPAD y colores semánticos compartidos | `TwinpadClient`, preferencia `wxCemuConfig`, `TwinpadGyroMonitorFrame` | TEST-079 |
| Diagrama Cemu muestra orientación de la fusión VPAD y colores yaw/pitch/roll | `TwinpadMotionMapper::ToMonitorEndPoint`, `TwinpadGyroMonitorFrame` | TEST-079, TEST-084 |
| Separación entre orientación local Android y muestras inerciales de wire | `GyroOrientationMapper`, `ProfileGyroController`, `InputCodec` | TEST-060, TEST-083 |
| Monitor Cemu de muestras recibidas y fusión VPAD | `TwinpadClient`, `TwinpadGyroMonitorFrame` | TEST-079, TEST-084 |
| SPEC-006 selección por sesión y relay A/V | `GameRegistry`, handler de sesión, escritor de streams | TEST-051 |
| SPEC-004/006 snapshot inicial, retención y polling SDK | sesión PC, IPC primary, `TwinpadGame::poll_input` | TEST-052 |
| SPEC-002 selección Android única/múltiple y liveness | `PairingViewModel`, `PairingActivity` | TEST-053 |
| Cemu host se conecta automáticamente, publica PCM y no gestiona Server/QR | `TwinpadClient`, renderer Cemu y server relay | TEST-054; build/E2E físico pendiente |
| H.264 hardware opcional/OpenH264 → relay binario autenticado → MediaCodec Surface | `TwinpadClient` + encoder del SDK, `server::media`, Android MediaCodec | TEST-071..074, TEST-082; CR-020 |
| Frame del DRC al SDK y canal media (CR-182/CR-054) | `TwinpadClient::PublishGamePadFrame` y `twinpad_yuv::SrgbToRgb`; conversión, escalado, encoder y framing en el SDK | TEST-0118, TEST-0119, TEST-0291; TEST-065 Deprecated |
| TV local independiente y PCM DRC/GamePad únicamente hacia Android, sin mezcla/dependencia de transporte | `AIInitDMA` / `AIInitDRCDMA`, `g_tvAudio` / `g_padAudio`, `TwinpadClient::PublishAudioBlock` | TEST-062; audición en banco físico pendiente |
| camera_frame de la lente seleccionada del teléfono → superficie CAM en NV12 (CR-034, §7.2) | `TwinpadCameraDecoder` (`DecodeLine`/`ConvertToNv12`/`CopyLatestNv12`), HLE `camera`, relay del Servidor y `CameraStreamEncoder` Android | TEST-093, TEST-094, TEST-095, TEST-096 |
| Ciclo Cemu, configuración, menú de solo Configuraciones y conexión automática | `MainWindow`, `TwinpadClient` | TEST-046, TEST-050 |
| VPAD Player 1 temporal cuando falta, restauración de asignación y no persistencia | `InputManager::update_twinpad_vpad`, `InputManager::save` | TEST-064; compilado en Cemu debug, assertions y smoke de título pendientes |
| Micrófono del teléfono bajo demanda: transiciones MICOpen/MICClose → `mic_request`, cola de PCM del SDK con colchón de jitter de 30 ms en el adaptador, consumo de 96 muestras por frame AX con precedencia sobre el micrófono local | `mic.cpp`, `TwinpadClient::PublishMicRequest/ConsumeMicSamples`, `twinpad_client_mic_pending`, `PairingMicController` | TEST-0101, TEST-0102, TEST-0103, TEST-0104, TEST-0291 |
| Teclado del juego como Android IME (CR-044, §7.3): transiciones del HLE `swkbd` → `keyboard_request` (texto+techo, `on=false` al cerrar suprimen el teclado emulado), overlay Twinpad con demanda vigente y `keyboard_input` (update/confirm/cancel) validado por el SDK y aplicado al formString en el hilo de render | `swkbd.cpp` (`swkbd_publishKeyboardRequest`, `swkbd_applyTwinpadKeyboardInput`, `swkbd_cancelInput`), `TwinpadClient::PublishKeyboardRequest/ConsumeKeyboardInput`, SDK (validación y FIFO de 8), `KeyboardCodec`, `KeyboardOverlayController` | TEST-0106, TEST-0107, TEST-0108, TEST-0109, TEST-0110, TEST-0291 |
| IDR inmediata al (re)conectar el canal media (CR-051, §7.4): `video_force_idr` server→Plugin marca la IDR del siguiente frame publicado | bucle del SDK (`twinpad_client_request_keyframe`), `GameRegistry::send_cemu_video_force_idr` y hook del listener media (Servidor) | TEST-0113, TEST-0291 |
| HUD por etapas del host (CR-053/CR-185, §7.5): flush de 5 s → `video_stage_stats` juego→server→app, drenaje de última línea vigente y línea HUD «rótulo avg (max)» | `twinpad_video_metrics::FlushIfDue`/`BuildStatsLine` (serializa el SDK) y `TwinpadClient::RecordVideoMetric/RecordVideoEvent`, `GameRegistry::push/pop_video_stage_stats`, drain de sesión (Servidor), `VideoStageStatsCodec`, `PairingViewModel/_videoStageStats`, `hud_stage` (PairingActivity) | TEST-0115, TEST-0116, TEST-0117, TEST-0258 |
| Amiibo por NFC del teléfono (CR-126, §5/§6): `amiibo_tag` validado, copia virtual por UID, montaje/refresco/desmontaje en el HLE `nn::nfp` y lectura NFC de solo lectura en Android | `TwinpadAmiiboChannel`, `nn_nfp.cpp` (`nnNfp_touchNfcTagFromFile`/`nnNfp_unloadAmiibo`/`nnNfp_refreshAmiiboTouch`), relay del Servidor, `AmiiboTagCodec` y `AmiiboNfcController` | TEST-0220, TEST-0221, TEST-0222, TEST-0223 |
| Canal media binario Plugin→Servidor (CR-054/CR-182, §7.6): `game_media_start` + AU H.264 como [header 32 B LE][anexo] en 127.0.0.1:8426, ingest = `store_access_unit`+`MediaHub::publish`, sin liveness propio; fallback NDJSON en el hilo de envío | canal y framing del SDK (CR-182), `server::game_media` (listener), `TwinpadClient::PublishGamePadFrame` como única entrada del adaptador | TEST-0118, TEST-0119, TEST-0291 |

## 13. Related decisions

- CR-004 — integración experimental Cemu; sus límites iniciales de 5 fps fueron reemplazados por CR-010.
- CR-005 — retry 2 s tras inicio y mapeo directo; el fallback de video fue supersedido por CR-010.
- CR-006 — preferencia persistente opt-in, start manual y menú de dos opciones; reemplazados por CR-119.
- CR-007 — inicio/reutilización del Servidor PC desde Cemu, consulta QR solo loopback y pregunta por detener el proceso propio al cerrar; retirados por CR-119.
- CR-008 — captura interna automática del DRC, sin ventana separada ni selección de pantalla; su máximo histórico de 5 fps fue supersedido por CR-010 (hasta 60 fps configurados).
- CR-009 — Cemu se anuncia antes del Pairing; la presentación de QR en Cemu fue retirada por CR-119.
- CR-119 — Cemu se conecta automáticamente al cargar el título, el menú Twinpad solo ofrece Configuraciones, no hay QR ni inicio manual, y H.264 queda activo por defecto.
- ADR-007 — primera ruta de inputs por sesión LAN autenticada.
- ADR-008 — IPC localhost TCP NDJSON.
- CR-016 — monitores de orientación opt-in en Android y Cemu, sin cambio de wire.
- CR-017 — ventana externa, redimensionable y ampliada para el monitor gyro Cemu.
- CR-019 — sensibilidad de orientación absoluta 0.5×; comportamiento VPAD supersedido por la muestra inercial fusionada de CR-021.
- CR-020 — encoder H.264 hardware con fallback OpenH264 CPU, sin cambios al perfil/wire ni degradación de dimensiones/FPS; la preferencia opt-in fue retirada por CR-186.
- CR-021 — muestras inerciales AndroidDSU a `WiiUMotionHandler`/Mahony y `MotionSample` fusionado para VPAD; monitor separa muestras recibidas y resultado fusionado.

## 14. Open questions

- Interoperabilidad de MediaCodec en modelos Android y rendimiento/latencia/energía reales: medir en banco físico (TEST-071..074; NFR-001/005/007). El contrato no promete 1080p60 sin esas mediciones.

## Definition of Done

- [x] Realizes SPEC-004 y SPEC-006 dentro del alcance CR-005.
- [x] Respeta la frontera sesión autenticada → servidor → IPC localhost.
- [x] Retry, desconexión, secuencia y framing descritos.
- [x] Auto-conexión fija y menú de solo Configuraciones descritos (CR-119).
- [x] Menú Twinpad descrito únicamente con “Configuraciones”, sin QR ni inicio manual.
- [ ] Probar visualmente ventana de ajustes, persistencia y conexión en vivo en Cemu; verificar la ventana gyro externa/redimensionable conforme a CR-017.
- [x] TEST-043/044, TEST-046/047, TEST-051…054, TEST-064/065, TEST-082, TEST-084 registrados en trazabilidad; assertions TEST-064/065/082/084 incorporadas al debug unit-test entrypoint; ejecución runtime pendiente.
- [ ] Verificar build Cemu y ejecutar assertions TEST-082; el rebuild requiere resolver el manifest/baseline vcpkg. Tests Rust/Clippy no son afectados por CR-020.
- [ ] Banco físico Cemu + Android: confirmar hasta 60 fps efectivos y desfase A/V ≤ ±150 ms.


## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.26.0 | 2026-12-12 | Owner + Buffy (agente) (CR-189) | §1/§7: el frame del DRC se publica en cuanto termina su readback (hook en `ProcessFinishedCommandBuffers`), no en el siguiente callback de captura: quita un período de frame del camino imagen PC→teléfono. Cada slot se publica una sola vez y en orden de secuencia (`fn` creciente). Se corrige «3 slots» a 2 (CR-042) |
| 1.25.0 | 2026-12-11 | Owner + Buffy (agente) (CR-187) | §1/§3/§6: Cemu deja de anunciar `input_consumption` y el Servidor vuelve a espejar el input en el DualSense virtual; la inyección directa de Twinpad solo sustituye a los controladores de un VPAD mapeado con Twinpad, y un VPAD con DualSense/SDL conserva su ruta normal; TEST-0289/TEST-0293 |
| 1.24.0 | 2026-12-11 | Owner + Buffy (agente) (CR-186) | §1/§3: Cemu intenta siempre H.264 hardware; se retira la preferencia `twinpad_hardware_acceleration`, su persistencia y el checkbox; el fallback OpenH264 CPU queda como garantía; el readback se convierte directamente a RGBA en una pasada |
| 1.23.0 | 2026-12-10 | Owner + Buffy (agente) (CR-185) | §1/§4/§7.5/§7.6/§12: el adaptador ya no ejecuta ni documenta el encoder, la conversión, el escalado, el framing, Base64/JSON ni el canal media (del SDK, CR-182); la línea `video_stage_stats` solo lleva las etapas del host (`readback_copy`, `readback_ready`, `pixel_convert`) |
| 1.22.0 | 2026-11-29 | Buffy (agente) (CR-165) | §7.3: con Twinpad conectado el teclado físico del PC no alimenta el swkbd (`swkbd_localKeyboardInputAllowed`); el único texto es el `update` del teléfono |
| 0.1.0 | 2026-10-18 | Product owner + Twinpad team | Diseño inicial para CR-005 aprobado |
| 0.2.0 | 2026-10-18 | Product owner + Twinpad team (CR-006) | Preferencia auto-connect opt-in, inicio manual, actualización en vivo y menú Twinpad |
| 0.3.0 | 2026-10-18 | Product owner + Twinpad team (CR-007) | Inicio/reutilización del Servidor PC, QR vigente presentado en Cemu y gestión de ciclo del proceso propio |
| 0.4.0 | 2026-10-18 | Product owner + Twinpad team (CR-008) | Readback DRC interno y automático independiente de la ventana separada; límite 5 fps, sin selección de pantalla |
| 0.5.0 | 2026-10-18 | Product owner + Twinpad team (CR-009) | Anunciar Cemu y confirmar su disponibilidad antes de mostrar QR; cancelar conexión manual y dejar desktop solo para pruebas |
| 0.6.0 | 2026-10-18 | Product owner + Twinpad team (CR-010) | Host Cemu inicia/reutiliza servidor y presenta QR; DRC hasta 60 fps; relay de fuente seleccionada y polling del snapshot input |
| 0.7.0 | 2026-10-19 | Product owner + Twinpad team (CR-012) | Precisa callbacks: audio TV local PC, PCM DRC/GamePad a Android y salidas independientes sin mezcla ni cambios wire |
| 0.8.0 | 2026-10-19 | Product owner + Twinpad team (CR-013) | VPAD temporal de Jugador 1 si falta, reutilización sin alterar el existente y limpieza sin persistencia |
| 0.8.1 | 2026-10-19 | Twinpad team | Base64URL de IPC Cemu usa salida preasignada; TEST-065 y medición aislada en 720p/1080p, sin cambio de wire |
| 0.9.0 | 2026-10-20 | Product owner + Twinpad team (CR-014) | Añade encoder OpenH264 y canal H.264 TCP autenticado/cifrado; screenshot independiente intacto |
| 1.0.0 | 2026-10-22 | Product owner + Twinpad team (CR-016) | Mapea orientación absoluta a VPAD y añade monitor Cemu persistente, opt-in, solo overlay TV |
| 1.1.0 | 2026-10-22 | Product owner + Twinpad team (CR-017) | Sustituye el overlay TV por ventana wxWidgets externa y redimensionable |
| 1.4.0 | 2026-10-26 | Product owner + Twinpad team (CR-022) | Mapeo de ejes AndroidDSU solo en Android; Cemu convierte unidades y niega accel Y/Z en la ruta Twinpad como en DSU |
| 1.5.0 | 2026-10-29 | Product owner + Twinpad team (CR-037) | El marco AndroidDSU de referencia pasa a landscape exclusivo; Cemu sin cambios de mapeo |
| 1.6.0 | 2026-10-29 | Product owner + Twinpad team (CR-038) | El HLE `camera` notifica transiciones OpenCam/CloseCam como `camera_request` Cemu→Servidor→Android; Android activa la cámara frontal solo con cambio de selección + demanda vigente |
| 1.7.0 | 2026-10-29 | Product owner + Twinpad team (CR-035) | Micrófono bajo demanda: el HLE `mic` emite `mic_request` en MICOpen/MICClose (DRC0); `mic_chunk` s16le mono 32 kHz encola en cola drop-old de 1 s y alimenta `mic_updateOnAXFrame` solo con cola fresca; Android captura con AudioRecord solo con juego «cemu» Y demanda vigente |
| 1.11.0 | 2026-10-30 | Product owner (CR-034) | Cámara del teléfono a Cemu: `camera_frame` decodificado a NV12 en la superficie CAM; envío opt-in del drawer con lente seleccionable (frontal por defecto); TEST-093..096 |
| 1.12.0 | 2026-10-30 | Product owner (CR-044) | Teclado del juego como Android IME: `kb_requestShow/Hide` del HLE `swkbd` suprime el teclado emulado, overlay de teclado en la app bajo demanda y `kb_event` (código virtual + modifiers) drenado en el hilo HLE; TEST-0106..0109 |
| 1.15.0 | 2026-10-31 | Buffy (agente) (CR-052) | Concurrency: escritos al Plugin fuera del lock global del registro (writer por entrada, lock por entrada para atomicidad NDJSON); un socket lento ya no congela el forwarding de inputs ni las ops de detección. TEST-0114 |
| 1.16.0 | 2026-10-31 | Buffy (agente) (CR-053) | HUD por etapas: `video_stage_stats` Plugin→Servidor→app (ventana 5 s, misma pasada de contadores que `[TwinpadPerf]`), validación estricta y drenaje a la sesión seleccionada; segunda línea del HUD con promedio (máximo) por etapa. TEST-0115/0116/0117 |
| 1.17.0 | 2026-10-31 | Buffy (agente) (CR-054) | Nuevo canal media binario Plugin→Servidor en 127.0.0.1:8426: handshake `game_media_start`, AU como [header 32 B LE][anexo] sin base64+JSON (§7.6); ingest idéntica a la NDJSON en `store_access_unit`+`MediaHub::publish`; el AU se encola sin serializar y la línea NDJSON queda de fallback en el hilo de envío; peers mixtos compatibles. TEST-0118/0119 |
| 1.18.0 | 2026-11-01 | Buffy (agente) (CR-058) | Degradación automática de bitrate por congestión en el relay media (R10): ventanas D/P de 2 000 ms por sesión (política pura `core::bitrate`), escalera [full → 1/2 → 1/4 → 1/8 → 500 kbps] con histéresis de salida 10 000 ms; ≥ 2 ventanas congestionadas bajan un rung reenviando `video_config` + IDR (`video_force_idr`); recuperación sube un rung sin superar el bitrate del usuario. TEST-0131/0132 |
| 1.14.0 | 2026-10-31 | Buffy (agente) (CR-051) | Latencia de re-join del video: el Servidor dispara `video_force_idr` hacia el plugin tras autenticar cada cliente media (SPEC-003 §8.2); el adaptador marca IDR del siguiente frame en vez de esperar la cadencia periódica (~1 s); SNDBUF/TCP_NODELAY del socket media acotados como la sesión NDJSON; el hub de media despierta al relay con Condvar en lugar de sondeo. TEST-0113 |
| 1.13.0 | 2026-10-30 | Buffy (CR-045) | Cola FIFO acotada (32 slots, drop-old) de muestras de motion en `TwinpadClient` y drenaje completo por frame del VPAD: cada muestra se procesa con su Δt propio; sin pérdida de muestras intermedias en giros rápidos (la captura en vivo midió 44 % → 1.4 % de descarte y 0 saltos de orientación); TEST-0111/0112 |
| 1.12.1 | 2026-10-30 | Product owner (CR-044) | Corrige §7.3, diagrama de secuencia y mapeo de componentes al mecanismo real implementado y aprobado (SPEC-006 1.23.2): `keyboard_request`/`keyboard_input` de texto completo (base64url UTF-8, techo en la demanda) sustituyen a `kb_requestShow/Hide` + `kb_event`, con cola drop-old 8 de transiciones aplicadas en el hilo de render al formString del HLE `swkbd`, `confirm` queda decidido y `cancel` cierra el form sin decidir; TEST-0106..0110 |
| 1.8.0 | 2026-10-29 | Product owner + Twinpad team (CR-036) | Readback del DRC acepta RGB8/RGBA8/BGRA8 (unorm/srgb) hasta 4K con conversión B↔R; descartes con log y repetición del último frame cada ≤100 ms; sin recreación de encoder por cadencia; dependencia ffmpeg requiere VAAPI en Linux/AMD (CR-039) |
| 1.9.0 | 2026-10-30 | Product owner + Twinpad team (CR-041) | Contrato de perfil AVC relajado a Baseline (66) o Main (77) nivel ≤4.2 para admitir el encoder VAAPI freeworld; fallback OpenH264 CPU intacto |
| 1.10.0 | 2026-10-30 | Product owner + Twinpad team (CR-043) | Codec: conversión RGB8→YUV SSSE3 con dispatch runtime y fallback escalar bit-exacto (TEST-0105, 4.36x a 1080p) y consumo NV12 directo del encoder hardware sin copias por filas ni interleave por píxel |
| 1.1.1 | 2026-10-22 | Product owner + Twinpad team (CR-018) | Alinea los colores yaw/pitch/roll de Cemu con Android y documenta la orientación absoluta reportada |
| 1.1.2 | 2026-10-22 | Product owner + Twinpad team (CR-018) | Corrige el signo de pitch en la conversión de Cemu al VPAD y afirma el signo en TEST-077 |
| 1.1.3 | 2026-10-22 | Product owner + Twinpad team (CR-018) | Elimina el desfase gráfico de 90° en roll y añade aserción de roll cero hacia la derecha en TEST-079 |
| 1.1.4 | 2026-10-22 | Product owner + Twinpad team (CR-018) | El gráfico Cemu usa ahora directamente yaw/pitch/roll recibidos en lugar del mapeo VPAD, y TEST-079 cubre los valores de roll casi cero de las capturas |
| 1.1.5 | 2026-10-22 | Product owner + Twinpad team (CR-019) | Aplica ganancia 0.5× al gyro que Cemu mapea al VPAD, sin cambiar wire ni monitor |
| 1.2.0 | 2026-10-23 | Product owner (CR-020) | Encoder hardware opt-in, fallback OpenH264 CPU y contrato AVC constante |
| 1.3.0 | 2026-10-24 | Product owner + Twinpad team (CR-021) | Mapea muestras inerciales AndroidDSU a la fusión Cemu VPAD y actualiza monitor/test traceability |
| 1.19.0 | 2026-11-25 | Owner (CR-119) | Cemu: auto-conexión fija al cargar el título, menú Twinpad de solo Configuraciones, sin QR ni inicio manual; H.264 activo por defecto |
| 1.21.0 | 2026-11-28 | Owner + Buffy (agente) (CR-147) | §7.5: el HUD refresca detalles en ≤1 s (no solo cada 5 s) y `hw` es el backend vigente al enviar; la recreación del encoder reinicia la ventana de métricas para que `hw` y `hardware_encoder` no se contradigan; TEST-0258 |
| 1.20.0 | 2026-11-26 | Buffy (agente) (CR-126) | Amiibo por NFC: `amiibo_tag` Android→Cemu, copia virtual por UID en `<userData>/twinpad/amiibo/<uid>.bin` (532 B, sin reimportar si existe), montaje con `nnNfp_touchNfcTagFromFile`, refresco de presencia cada ~250 ms y desmontaje al retirar el tag; TEST-0220..0223 |
