# SPEC-006 — Detección de juego con SDK Twinpad (modelo B)
| | |
|---|---|
| ID | SPEC-006 |
| Title | Detección de juego con SDK Twinpad (REQ-006) |
| Version | 1.55.0 |
| Status | `Approved` |
| Owner | Eng lead |
| Implements | REQ-006 (AC-1..AC-7) |
| Realized by | DES-004 (CR-005/CR-006/CR-007/CR-008/CR-009/CR-010/CR-012/CR-013/CR-015/CR-016/CR-017/CR-119, Draft; adaptador Cemu) |
| Verified by | TEST-021, TEST-044, TEST-046, TEST-047, TEST-048, TEST-049, TEST-050, TEST-051, TEST-052, TEST-053, TEST-054, TEST-055, TEST-062, TEST-064, TEST-079, TEST-092, TEST-093, TEST-094, TEST-095, TEST-096, TEST-097, TEST-098, TEST-099, TEST-0100, TEST-0101, TEST-0102, TEST-0103, TEST-0104, TEST-0106, TEST-0107, TEST-0108, TEST-0109, TEST-0110, TEST-0220, TEST-0221, TEST-0222, TEST-0223, TEST-0226, TEST-0227, TEST-0228, TEST-0229, TEST-0230, TEST-0275, TEST-0276, TEST-0277, TEST-0278, TEST-0279, TEST-0282, TEST-0283, TEST-0284, TEST-0285, TEST-0286, TEST-0289, TEST-0291, TEST-0292, TEST-0293, TEST-0302, TEST-0305, TEST-0306, TEST-0307, TEST-0308, TEST-0309, TEST-0310, TEST-0311 |
| Last updated | 2026-12-15 |

## 1. Purpose

Define el registro de Plugins vivos, su selección por sesión Android y el relay de audio/video e inputs entre el Plugin y el Android device. El Servidor PC solo retransmite/adapta medios publicados por el Plugin; no captura escritorio ni genera demo. Implementa detección y salida audiovisual de REQ-006.

Para terceros, el SDK Twinpad es la vía principal del giroscopio: el snapshot `input_report` con `motion` llega al Plugin mediante `poll_input()`. Las Config externas y el gamepad estándar no transportan giroscopio.

## 2. Definitions

- **Juego compatible**: juego con SDK Twinpad integrado en ejecución en el PC Host.
- **Anuncio**: identificación que el juego entrega al Servidor al arrancar (nombre, id de juego, capacidades).
- Ver CTX §8: Plugin, SDK Twinpad, Servidor PC.

## 3. Preconditions

- La integración host que usa Pairing por QR inicia/reutiliza el Servidor PC y presenta el QR de vinculación. Cemu no gestiona el proceso ni muestra QR (CR-119).
- Un juego con SDK integrado arranca en el mismo PC; el SDK conecta y anuncia su Plugin (Cemu es la primera integración host; el fork Dusklight es la segunda, CR-091).
- El host de Dusklight arranca su cliente contra el canal primario (`127.0.0.1:8421`), sin gestionar el proceso del Servidor ni presentar QR: el inicio es manual y la conexión se reintenta cada 2 s (R14).

## 4. Inputs

| Field | Type | Constraints | Required |
|---|---|---|---|
| `game_id` | string | 1–64 chars, `[a-z0-9_.-]`, único por juego | yes |
| `game_name` | string | 1–128 chars legibles | yes |
| `capabilities` | conjunto | subconjunto de `second_screen`, `audio`, `input_consumption` | yes |
| Inicio host del Servidor PC | acción de integración host con Pairing por QR | inicia si falta, reutiliza si está activo y presenta QR vigente; Cemu no realiza esta acción (CR-119) | al comenzar Pairing |
| `game_select` | mensaje Android→Servidor de sesión | `type:"game_select"`, `game_id` de 1–64 chars válido | al seleccionar fuente |
| `game_selected` | mensaje Servidor→Android de sesión | `type:"game_selected"`, `game_id` vivo previamente solicitado | sí, al aceptar selección |
| `games_available` | mensaje Servidor→Android de sesión | lista completa ordenada de Plugins vivos | al conectar sesión y al cambiar liveness |
| `virtual_pad_state` | mensaje Servidor→Android de sesión (CR-130) | `type:"virtual_pad_state"`, `on:boolean` exactamente, sin campos extra | después de registrar una sesión nueva o reanudada; en cada transición efectiva del estado del mando virtual; el estado refleja si el HID DualSense virtual está realmente creado |
| `rumble` | mensaje Cemu→Servidor→Android de sesión (CR-033) | `type:"rumble"`, `length` 0–120, `data` base64url de exactamente `length` bytes; `length` 0 = parar | por cada patrón aceptado de `VPADControlMotor` del Jugador 1 mientras Cemu está conectado; no persistido; Android lo ignora si el dispositivo no tiene vibrador |
| `rumble_motors` | mensaje Servidor→Android de sesión (CR-131) | `type:"rumble_motors"`, `strong` y `weak` enteros 0–255 exactamente, sin campos extra; `0/0` = parar | por cada output report `0x02` del DualSense virtual con rumble válido o con sus tres flags a cero; solo a la sesión dueña de inputs; no persistido; Android lo ignora si el dispositivo no tiene vibrador |
| `camera_frame` | mensaje Android→Servidor→Cemu de sesión (CR-034) | `type:"camera_frame"`, `w:320`, `h:240`, `ts_capture_us:u64` monotónico desde el inicio del encoder, `idr:boolean`, `data` base64url de una access unit H.264 no vacía; sin persistir | por cada access unit de la lente seleccionada del teléfono (frontal por defecto; selector frontal/trasera en el drawer, CR-034) a 30 fps solo mientras Cemu está seleccionado **Y** hay demanda vigente de cámara del juego (CR-038: `camera_request on=true`) **Y** el usuario activó el toggle `Enviar cámara al GamePad` (opt-in del drawer, CR-034); Cemu la descarta si no hay decodificador |
| `camera_request` | mensaje Cemu→Servidor→Android de sesión (CR-038) | `type:"camera_request"`, `on:boolean` exactamente | en cada transición del número de instancias HLE de cámara abiertas por el juego (a demanda/vigente al anunciar o re-seleccionar); no persistido; encola con coalescing en el Servidor (tope 8) y se re-emite a la sesión Android vigente/reconectada |
| `mic_chunk` | mensaje Android→Servidor→Plugin de sesión (CR-035/CR-175) | `type:"mic_chunk"`, `samples:uint16` en [32, 32000] (1 ms–1 s @ 32 kHz), `data` base64url de exactamente 2·`samples` bytes PCM s16le mono 32 kHz | por cada bloque de captura AudioRecord del teléfono a 32 kHz solo mientras hay un Plugin seleccionado **Y** hay demanda vigente de micrófono del juego (CR-035: `mic_request on=true`) **Y** el interruptor «Enviar micrófono al GamePad» del drawer está activado (CR-090; activado por defecto); no persistido; el Plugin lo valida estrictamente y lo encola con drop-old de 1 s |
| `mic_request` | mensaje Plugin→Servidor→Android de sesión (CR-035/CR-175) | `type:"mic_request"`, `on:boolean` exactamente | en cada transición de demanda de micrófono del juego: MICOpen/MICClose del HLE `mic` del DRC0 en Cemu, o `open_mic`/`set_mic_state`/`close_mic` de `retro_microphone_interface_t` en RetroArch (a demanda/vigente al anunciar o re-seleccionar); no persistido; encola con coalescing en el Servidor (idem `camera_request`) y el teléfono solo captura — y pide permiso `RECORD_AUDIO` — con un Plugin seleccionado Y demanda vigente |
| `keyboard_request` | mensaje Cemu→Servidor→Android de sesión (CR-044) | `type:"keyboard_request"`, `on:boolean`; con `on` true además `text` (texto vigente del form en base64url UTF-8, vacío permitido pero no ausente) y `max_length` (1–4096); con `on` false exactamente sin `text` ni `max_length` | al aparecer el teclado HLE (`SwkbdAppearInputForm`/`SwkbdAppearKeyboard`), en cada cambio del texto del form y al desaparecer (`SwkbdDisappearInputForm`/`SwkbdDisappearKeyboard`; vigente al anunciar o re-seleccionar); no persistido; encola FIFO con drop-old 8 en el Servidor (idem `camera_request`) y re-encola el último estado a la sesión Android vigente/reconectada; Android solo muestra el IME con juego «cemu» seleccionado Y demanda vigente; con Twinpad conectado el teclado físico del PC no alimenta el form del swkbd (CR-044, aplicado por CR-165) |
| `keyboard_input` | mensaje Android→Servidor→Cemu de sesión (CR-044) | `type:"keyboard_input"`, `action` en `update`/`confirm`/`cancel`, `text` base64url UTF-8 del texto COMPLETO del form (≤ 2048 bytes; vacío permitido con `update` para borrar todo el texto; `confirm`/`cancel` exactamente vacíos) | por cada edición del campo del IME Android (`update`), al pulsar «Aceptar» (`confirm`) y al descartar con «Cancelar» (`cancel`); la acción Done del IME solo oculta el teclado del teléfono y no envía ningún `keyboard_input` (CR-165); no persistido; solo llega al Plugin Cemu vivo seleccionado y Cemu lo aplica al formString del HLE `swkbd` (changeString visible para el juego); `confirm` cierra el form aceptando (decide OK) y `cancel` lo cierra SIN decidir — retrocede sin validar el texto (CR-044); CR-199: si la sesión no tiene ninguna demanda `keyboard_request` vigente con `on:true` (teclado abierto a mano, CR-153) el Servidor no reenvía la línea al Plugin: escribe el texto en la PC con un teclado virtual del sistema (`/dev/uinput`, distribución `us+altgr-intl`), aplicando la diferencia contra lo ya tecleado, traduce `confirm` a Enter y `cancel` a Esc, y sin `/dev/uinput` accesible descarta el texto sin cerrar la sesión; el wire no cambia |
| `amiibo_tag` | mensaje Android→Servidor→Plugin de sesión (CR-126/CR-200) | `type:"amiibo_tag"`, `present:boolean` exactamente; con `present:true`, `uid` (14 hex minúscula = UID NTAG215 de 7 bytes) y `data` base64url de EXACTAMENTE 540 bytes (volcado completo de páginas 0–134); con `present:false`, exactamente sin `uid` ni `data` | al completar la lectura NFC de un Amiibo (una por presentación; lectura de solo lectura, nunca escritura del tag físico) y al retirarlo; solo con Twinpad visible, sesión vinculada, juego «cemu» o «retroarch» seleccionado y el ajuste «Activar envío NFC» activado en la app (CR-137/CR-200; apagarlo desmonta el tag vigente); no persistido ni reintentado; el Servidor lo reenvía solo al Plugin vivo y seleccionado; Cemu monta un tag virtual con copia por UID en `<userData>/twinpad/amiibo/<uid>.bin` (creada con los primeros 532 bytes del volcado si no existe; si existe, se conserva el progreso virtual) y la desmonta con `present:false` o al desconectar, conservando la copia; en RetroArch el plugin escribe los primeros 532 bytes seguidos de 8 bytes cero (540 B) en un archivo puente local (`TWINPAD_NFC_FILE`, si no `$XDG_RUNTIME_DIR/twinpad-nfc.bin`, si no temporal) y lo borra con `present:false`, desconexión o cierre, y el core Azahar parcheado (CR-200) monta y desmonta ese archivo en su HLE `nfc:u`; sin core parcheado el archivo se escribe pero el juego no recibe tag |
| Input Plugin→SDK | mensaje NDJSON por IPC primary | `InputMsg::InputReport` de SPEC-004 §4 con `player` opcional (entero 1..10) añadido por el Servidor; el campo se omite cuando el jugador no se asigna | cuando existe snapshot retenido para el Plugin seleccionado |
| `host_metrics` | mensaje Servidor→Android de sesión | `type:"host_metrics"`, `cpu_percent:u8` en [0, 100], `gpu_percent:u8` opcional en [0, 100], `ram_used_mb:uint32` con 0 ≤ used ≤ total, `ram_total_mb:uint32` ≥ 1, `game_fps:f32` opcional ≥ 0, `cpu_temp_c:u8` opcional (°C del hwmon, CR-085), `gpu_temp_c:u8` opcional (°C del hwmon, CR-085), `vram_used_mb:uint32` y `vram_total_mb:uint32` opcionales y solo como par con 0 ≤ usado ≤ total ≥ 1 (CR-086) | por muestra del Servidor a 2 s durante la sesión (reemplaza la muestra previa; NO persistido). CPU/RAM de `/proc` del host; `gpu_percent` solo si el driver lo expone por sysfs (ausente = «sin dato»); `game_fps` = tasa de publicación (Δgfn/Δs) del Plugin vivo seleccionado, omitido sin juego/frames frescos; CR-085: `cpu_temp_c` del chip de CPU del hwmon (k10temp/zenpower/coretemp, máx de `temp*_input`), `gpu_temp_c` del chip de GPU (amdgpu ou nvidia/nouveau); ausente = «sin dato» (solo hwmon expuesto; card «—», nunca inventos); CR-086: `vram_used_mb`/`vram_total_mb` son el par DRM `mem_info_vram_used`/`mem_info_vram_total` de la tarjeta de video en MiB — presentes solo juntos y coherentes, omitidos ambos si el host no expone el par; no existe `fan_percent`; los gauges de la ventana de espera Android muestran «—» sin dato (CR-076) |

Los mensajes de selección de §12 y `virtual_pad_state` viajan por la conexión autenticada de sesión Android. El servidor envía el estado vigente del mando virtual después de registrar cada sesión nueva o reanudada, y difunde cada transición efectiva a las sesiones activas. Android usa ese estado para seleccionar la ruta LAN y suspender/restaurar su perfil HID Bluetooth (SPEC-004 §8.3). `rumble_motors` viaja solo a la sesión dueña de inputs: el Servidor lee el output report USB del DualSense virtual y le reenvía las intensidades de los dos motores (SPEC-004 §8.4); no se difunde a las demás sesiones. El SDK consulta el último `input_report` recibido por su conexión primaria. Canal Plugin→Servidor: TCP localhost NDJSON. `game_announce`, `game_frame` e inputs encaminados por el Servidor usan la conexión primaria SDK al listener `127.0.0.1:8421` (ADR-008). Un `game_frame` H.264 añade obligatoriamente `ts_capture_us:u64` (monotónico desde el inicio del encoder) e `idr:boolean` (true si la AU contiene un IDR), según CR-015; otros formatos no incluyen estos campos. `gfn` sigue siendo el contador del Plugin, independiente del contador de presentación del stream SPEC-003. CR-036: si el Plugin Cemu está conectado y no llega un frame nuevo del DRC en 100 ms, Cemu vuelve a codificar y publicar el último frame ya escalado (RGB8) al mismo ritmo de repetición; el contrato del `game_frame` no cambia. CR-036: el readback del DRC acepta los formatos RGB8/RGBA8/BGRA8 (unorm/srgb) hasta 4K y ningún descarte es silencioso (se registra el motivo en el log de Cemu, una vez por sesión). La fuente PCM abre una segunda conexión a `127.0.0.1:8422`, independiente de los frames, que envía `game_audio_start`, `game_audio_chunk` y `game_audio_stop`, con `game_id` y PCM decodificado máximo 16 KiB por chunk. Solo se acepta audio de un `game_id` vivo anunciado y con capability `audio`; una segunda conexión de audio del mismo juego o juego desconocido se cierra. El SDK consume la fuente callback en hilo dedicado y usa una cola acotada de 8 chunks: al llenarse descarta el chunk más antiguo, sin bloquear `push_frame`.

El Servidor acepta `input_report` solo por una sesión autenticada; conserva su último snapshot válido por sesión incluso antes de elegir Plugin. Al aceptar una selección, entrega ese snapshot inicial a la conexión primary del Plugin seleccionado y enruta allí cada actualización posterior aceptada. `poll_input()` del SDK devuelve una copia del snapshot más reciente disponible, o `None` si aún no se recibió input; no bloquea ni devuelve una cola histórica de eventos. Estados intermedios pueden coalescerse. Con `multigamepad:false`, el Servidor añade `player` (1..10) a cada `input_report` que entrega al Plugin: el jugador se asigna de forma estable por sesión y `game_id`, y dos sesiones del mismo juego reciben jugadores distintos. El `player` que pudiera venir de Android se rechaza (E4); Android nunca lo envía y el Servidor siempre lo sobrescribe. El Plugin filtra `seq` por jugador. El vídeo y el audio son compartidos por todas las sesiones del juego; el táctil compartido es el del Jugador 1 y los `touch_*` de jugadores >1 no se aplican al panel táctil del host.

Para selección de medios: `game_select` selecciona un Plugin vivo identificado por `game_id`; `game_selected` confirma ese mismo id. Si el id no está vivo, el Servidor conserva la selección previa si aún vive y devuelve `games_available` con la lista actual; si la previa ya no vive, queda sin fuente seleccionada. Una selección obsoleta no interrumpe una fuente vigente. Mensajes desconocidos/malformados violan el contrato estricto de la sesión (E4, SPEC-001).

## 5. Outputs

| Result | Value / shape | Condition |
|---|---|---|
| Juego detectado | aparece como "juego compatible disponible" en el estado del server (visible por logs/UI y por la app) | anuncio válido mientras el proceso viva |
| Juego detectado publicado a la app | mensaje de sesión que lista el juego disponible | sesión autenticada activa |
| Juego desaparecido | deja de estar disponible al terminar su proceso (crash incluido) | el server verifica liveness |

## 6. States

- `D0 NoGame`: ningún juego compatible en ejecución.
- `D1 Available`: ≥ 1 juego compatible detectado y vivo.

| From | Event | To | Side effects |
|---|---|---|---|
| `D0` | anuncio válido | `D1` | el juego se lista como disponible |
| `D1` | el proceso del juego termina (cualquier causa) | `D0` si era el único | deja de estar disponible; streams que dependían de él se detienen con `stream_stop`/`audio_stop` (SPEC-003/005) |

Invariant: solo juegos con anuncio vivo figuran como disponibles; un crash nunca deja un "fantasma". Cada sesión tiene como máximo un `game_id` seleccionado; sin selección viva no recibe audio ni video.

## 7. Main flow

1. La integración host que usa Pairing por QR solicita iniciar o reutilizar el Servidor PC y presenta el QR vigente. El SDK Rust es headless y no administra procesos ni UI. Cemu no ejecuta este paso: se conecta automáticamente al cargar el título contra el servidor disponible, sin QR ni inicio manual (CR-119).
2. Tras el Pairing, el SDK envía `game_announce` con `game_id`, `game_name` y `capabilities`. El Servidor registra liveness y publica `games_available` al conectar una sesión y ante cambios.
3. Android autoelige el Plugin único o presenta una lista si hay varios; envía `game_select`. El Servidor valida liveness y confirma el id con `game_selected`. Si el id ya no está vivo, envía `games_available` vigente y conserva la fuente previamente confirmada si aún vive.
4. El Plugin seleccionado publica `game_frame` y PCM. Para `fmt:"h264"`, `game_frame` incluye además `ts_capture_us` e `idr`; el Servidor retransmite la AU y esta metadata conforme a SPEC-003 sin sustituir el reloj del encoder. El Servidor adapta/retransmite únicamente esos medios. Sin fuente seleccionada no transmite video ni audio, no captura escritorio ni genera demo/PCM sintético.
5. Android envía `input_report`. El Servidor conserva el último snapshot válido por sesión incluso antes de una selección, envía el snapshot inicial al Plugin al seleccionarlo y reenvía cada actualización posterior aceptada. Con `multigamepad:false`, cada sesión del juego recibe un jugador estable (1..10) y el snapshot que llega al Plugin lleva `player`; el Plugin aplica el estado al mando de ese jugador y filtra `seq` por jugador. Vídeo, audio, rumble, demandas del juego y telemetría se comparten entre las sesiones de ese juego; el táctil es el del Jugador 1. `poll_input()` devuelve ese snapshot o `None`; los estados intermedios pueden coalescerse y el polling no bloquea la publicación A/V.
6. Al cambiar de Plugin, el Servidor detiene los streams previos antes de iniciar los nuevos. Si la fuente seleccionada desaparece, detiene sus streams y Android procesa la nueva lista.
7. Cemu publica el framebuffer DRC/GamePad internamente sin tope de framerate (sin pacing: cada frame en cuanto captura+encoder lo permiten, CR-029) y PCM DRC, sin ventana separada ni selector, y consume los snapshots de input enviados por el Servidor. Si Twinpad se conecta y Jugador 1 no tiene VPAD emulado, Cemu crea uno temporal en memoria; si ya hay VPAD, lo reutiliza. El temporal no se persiste y se retira al desconectar sin alterar un perfil/asignación configurados. Conforme a CR-012, la salida TV del juego continúa local en Cemu/PC; la única fuente PCM de Cemu que se publica al Plugin SDK y se retransmite a Android es GamePad/DRC. La ausencia o fallo del stream Android no silencia TV y las rutas no se mezclan. El wire de SPEC-005 no cambia.

El host de Eden Duo (CR-167) usa el mismo canal primario y el mismo contrato, sin tocar el wire: se anuncia como `game_id="eden-duo"`, publica siempre la Segunda pantalla del juego como `game_frame` H.264 —la cuña inline del frame presentado o, cuando el juego no la dibuja en la ventana de este PC, el lienzo del mod; nunca la TV completa— y aplica cada `input_report` al Npad de su `player` (1..10 → Npad 0..9), dejándolo neutro al desconectar; su táctil va a la capa táctil de esa Segunda pantalla (coordenadas normalizadas a la imagen publicada) y, con la Segunda pantalla presente, también al panel táctil de la consola que lee el juego —la paridad con `tpData` de Cemu (CR-173)—, y su inercia al sensor del gamepad virtual de ese jugador. El táctil de jugadores >1 no se aplica al panel compartido. Mientras el lienzo no cambia (menús, pausa) el host reenvía el último frame a 10 Hz para que el teléfono nunca se quede sin imagen. El adaptador vive en el submódulo (`src/twinpad/`) para no acoplarse al emulador y se puede apagar con `EDEN_TWINPAD`.

El host de RetroArch (CR-175) usa el mismo canal primario y el mismo contrato, sin tocar el wire: se anuncia como `game_id="retroarch"`, publica la Segunda pantalla como `game_frame` H.264 y aplica cada `input_report` al puerto `player`−1. Expone a los cores `retro_microphone_interface_t` a través de `RETRO_ENVIRONMENT_GET_MICROPHONE_INTERFACE`: `open_mic` fija la tasa solicitada, `set_mic_state` publica `mic_request on/off` y `read_mic` entrega PCM s16le mono de una cola drop-old de 1 s alimentada por `mic_chunk`, resampleado linealmente desde 32 kHz a la tasa pedida. Sin demanda vigente no se publica `on` ni se consume la cola; al cerrar o desconectar se publica `off` y se descarta el PCM pendiente. El mismo host (CR-197) expone a los cores `retro_sensor_interface_t` a través de `RETRO_ENVIRONMENT_GET_SENSOR_INTERFACE`: `get_sensor_input` responde con la inercia del teléfono del puerto (jugador `port`+1), convertida a la convención de `RETRO_SENSOR_*` —acelerómetro en g y giroscopio en rad/s, ejes sin cambio— sin tocar el wire ni añadir capabilities, y conserva la última muestra cuando un reporte llega sin `motion`; sin muestra del teléfono el core lee el driver de sensores de RetroArch, y sin el ajuste `Input → Sensors` activo el core no recibe la interfaz. CR-200: con el layout de Twinpad, el recorte de pantalla y el táctil distinguen 3DS de DS por relación de aspecto —3DS apilado 5:6 recorta la inferior centrada al 80% del ancho (`x=0.1, w=0.8`), 3DS lado a lado 3:1 reparte la superior en 5/9 y la inferior en 4/9; DS conserva mitades completas—; con el plugin Twinpad cargado, `set_sensor_state` de acelerómetro/giroscopio (`ENABLE`/`DISABLE`) se acepta aunque el driver nativo de sensores no esté disponible, para que el core pida los ejes que entrega `get_sensor_input`; el manifiesto declara `amiibo_tag` y el plugin escribe el puente NFC local descrito en §4 (CR-200); el lector NFC de Android se habilita para Cemu o RetroArch con la misma condición de sesión y ajuste. CR-201: `Screen Layout = Twinpad` sigue siendo una opción global (también con cores de 3DS como Azahar); con el plugin cargado, el host selecciona `Twinpad` al conectarse al Servidor y lo devuelve a `Vertical` (valor por defecto) al desconectarse. CR-202: con render por GPU (p. ej. Azahar) el host aplica el layout Twinpad también a los cuadros de hardware mediante un mapa de vistas sintético con una sola vista (la superior) y lee el FBO completo del core con el callback opcional `read_hw_frame_bgrx` del driver (`glcore` lee `hw_render_fbo` en BGRX) para pasarlo al plugin, que recorta la inferior del teléfono; el wire no cambia. CR-208: en DS lado a lado con layout Twinpad (relación 2:1..2,83:1, segundo layout `Left/Right` de melonDS DS) el reparto se invierte: el teléfono recibe la mitad izquierda (pantalla superior) y el PC la mitad derecha (pantalla inferior), con origen x/y en el recorte de software y en el mapa de vistas de hardware; el táctil del teléfono sigue apuntando a la pantalla táctil (mitad derecha); DS apilado, pantalla única y 3DS no cambian.

El host de Dusklight (CR-091) usa el mismo canal primario y el mismo contrato, sin tocar el wire. Al conectar, Twinpad se selecciona como dispositivo del puerto 1 en Ajustes → Controles → Device (`game.twinpadInputPort`): se suelta el mando SDL o el teclado que ocupara el puerto y cada `input_report` se aplica solo a ese puerto mediante el pad virtual. Al desconectar se libera el pad y se restaura el dispositivo previo; elegir otro dispositivo en «Device» devuelve el control al usuario. La Segunda pantalla se publica como `game_frame` con `fmt:"h264"` (Annex B, Baseline y nivel ≤4.2, SPS/PPS precediendo a cada IDR) con `ts_capture_us` e `idr`, emite un keyframe de respaldo cada ~2 s y, si recibe `video_force_idr`, fuerza un IDR en el siguiente frame (hoy el Servidor solo lo dirige a Cemu); nunca emite JPEG, conforme a SPEC-003 §4.

El menú Twinpad de Cemu solo ofrece Configuraciones y Cemu se conecta automáticamente al cargar cada título, sin QR ni inicio manual (CR-119). Bajo CR-016/CR-017, Configuraciones permite activar un monitor de orientación en una ventana Cemu separada y redimensionable, inicialmente apagado; muestra yaw/pitch/roll recibido y su mapeo al VPAD desde el último snapshot. Sin gyro válido, la ventana indica que espera entrada. No se superpone al juego ni requiere cambiar inputs o contrato wire.


## 8. Alternative flows

### 8.1 Varios Plugins vivos

- **Trigger:** hay más de un Plugin vivo cuando se vincula Android o cambia la lista.
- **Flow:** Android presenta las entradas recibidas en `games_available`; al tocar una envía `game_select`.
- **Result:** solo el Plugin confirmado por `game_selected` alimenta medios e inputs de esa sesión.

### 8.2 Plugin desaparece durante una selección

- **Trigger:** se cierra la conexión primary de un Plugin seleccionado.
- **Flow:** el Servidor deja de considerarlo vivo, envía `stream_stop` y `audio_stop` según corresponda y publica la lista vigente. Android elimina la selección obsoleta; si queda exactamente una fuente, la selecciona automáticamente; si quedan varias, presenta la lista.
- **Result:** no se presentan medios retenidos de la fuente desaparecida; hasta una nueva selección no hay fuente audiovisual.

## 9. Errors

| Condition | Observable behavior | Error code / message |
|---|---|---|
| Anuncio con campos fuera de constraints | anuncio rechazado; el juego no aparece disponible | sin código de sesión (error local del SDK) |
| `game_select` referencia un Plugin que ya no está vivo | Servidor envía la lista `games_available` vigente; conserva la selección previa si sigue viva y de otro modo queda sin selección | sin error de sesión |
| `game_id` duplicado de un juego ya vivo | el segundo anuncio se rechaza | error local del SDK |
| `game_audio_*` sin juego/capability `audio`, o conexión PCM duplicada | conexión de audio rechazada sin afectar la sesión | cierre de conexión IPC |
| Fuente callback sin datos durante el jitter buffer | se mantiene el último estado de audio; al finalizar se envía `game_audio_stop` | sin error final |
| El juego crashea | deja de estar disponible; la sesión (pairing) no se rompe; los streams envían `*_stop` | sin error al usuario |
| La integración host no inicia/reutiliza el servidor o no obtiene el QR vigente | el host informa el fallo y no inicia Pairing | error observable local del host |
| `amiibo_tag` inválido (campos extra, `uid` no hex de 14, `data` de tamaño distinto de 540, `present:false` con `uid`/`data`) | el Servidor descarta la línea sin cortar la sesión; el Plugin no monta ni desmonta nada | sin error de sesión (log del Servidor) |
| Lectura NFC fallida o Amiibo ilegible | el teléfono no envía `amiibo_tag`; el tag anterior, si estaba montado, sigue vigente hasta su retiro | sin error al usuario |
| `amiibo_tag present:true` sin `nn::nfp` inicializado en Cemu | Cemu ignora la lectura; el juego sigue esperando tag | sin error de sesión |
| `amiibo_tag` en RetroArch con core Azahar sin el parche NFC de CR-200 | el plugin escribe el puente local; el core no lee el archivo y el juego sigue esperando tag | sin error de sesión |

## 10. Edge cases

| Case | Expected behavior |
|---|---|
| Anuncio con capacidades vacías | el juego figura como compatible pero sin streams; la app muestra "sin segunda pantalla activa" |
| El server se reinicia con el juego vivo | el juego re-anuncia (el SDK reintenta); mientras no haya anuncio, no disponible |
| Capacidad declarada que luego no se usa | sin efecto: las capacidades son declarativas |

## 11. Business rules

- **R1:** la integración host que usa Pairing por QR solicita el Servidor/QR; Cemu se conecta sin ese paso. Una vez establecida la conexión del Plugin, el anuncio y liveness son automáticos y no requieren habilitación manual por juego.
- **R2:** la disponibilidad exige anuncio vivo (liveness verificado por el server).
- **R3:** el crash de un juego jamás rompe la sesión de SPEC-001 (REQ-006 §8).
- **R4 (CR-006/CR-119):** Cemu se conecta automáticamente al cargar el título; no existe preferencia de auto-connect ni inicio manual. El menú Twinpad solo ofrece Configuraciones.
- **R5 (CR-007/CR-009/CR-010/CR-119):** la integración host que usa Pairing por QR inicia/reutiliza el Servidor PC y presenta el QR vigente; el SDK Rust no incorpora UI ni gestión de procesos. Cemu no muestra QR, no gestiona el proceso del Servidor y se conecta automáticamente al cargar el título. El endpoint QR permanece loopback-only para la web local y Decky.
- **R6 (CR-008/CR-010/CR-029):** Cemu publica internamente la textura DRC/GamePad sin tope de framerate ni pacing (la tasa es la que sostengan captura+encoder); no abre ni requiere “Separate GamePad View” y no altera el render visible normal.
- **R7 (CR-010):** el Servidor retransmite únicamente los medios del Plugin confirmado para la sesión; ningún medio audiovisual se captura/genera en el Servidor.
- **R8 (CR-010/CR-174):** el snapshot válido más reciente de input se retiene por sesión, se entrega al Plugin seleccionado y se consulta con polling no bloqueante en el SDK; los estados intermedios pueden coalescerse. Con `multigamepad:false` el snapshot entregado lleva `player` (1..10) y el Plugin filtra `seq` por jugador.
- **R9 (CR-010):** una selección obsoleta no interrumpe la fuente actual si aún sigue viva; el Servidor devuelve la lista vigente.
- **R10 (CR-010/CR-119):** el host de cada Plugin SDK que usa Pairing por QR inicia/reutiliza el Servidor PC y presenta el QR; Cemu queda fuera de ese flujo. La librería SDK permanece headless.
- **R11 (CR-012):** en el adaptador Cemu, TV solo usa la salida local PC y PCM Android procede solo de DRC/GamePad. Las salidas y volúmenes son independientes; no se mezclan ni se altera TV cuando el transporte Android se detiene. No se añade un segundo stream de sesión.
- **R12 (CR-013/CR-174/CR-178/CR-187):** al conectar Cemu/Twinpad, crear un VPAD temporal en memoria para cada jugador Twinpad (1 y 2) solo si no existe uno; reutilizar sin modificar el VPAD existente; nunca persistir el temporal; retirarlo al desconectar y preservar cualquier controlador configurado que haya reemplazado ese temporal. El `input_report` con `player:1` va al VPAD 0 y `player:2` al VPAD 1; jugadores >2 no se aplican en Cemu. Cemu se anuncia con `game_id="cemu"` y `capabilities` [second_screen, audio]; el Servidor sigue espejando el `input_report` en el DualSense virtual (SPEC-004 §8.4). La inyección directa de Twinpad solo sustituye a los controladores de un VPAD mapeado con Twinpad (o sin controladores); un VPAD configurado solo con DualSense/SDL conserva la ruta normal y ese mando sigue operativo. CR-178 queda revertido para Cemu; RetroArch, Eden Duo y Dusklight conservan `input_consumption`.
- **R13 (CR-016/CR-017):** el host Cemu permite activar por preferencia local un monitor visual de orientación en una ventana wxWidgets independiente y redimensionable (640×480 inicial, mínimo 480×360), inicialmente apagado. Presenta el snapshot recibido y las tres vueltas mapeadas al VPAD; se actualiza al llegar nuevos snapshots. Sin gyro válido indica que espera entrada. Desactivar la preferencia o cerrar la ventana la cierra y deja la preferencia apagada; habilitarla abre la ventana. No cambia input, A/V, selección ni contrato wire.
- **R15 (CR-167/CR-174):** el host de Eden Duo usa el mismo canal primario y el mismo contrato, sin tocar el wire: inicio manual (sin gestionar el Servidor ni presentar QR), anuncio con `game_id="eden-duo"` y `capabilities` [second_screen, input_consumption], reintento cada 2 s mientras no haya conexión y `video_force_idr` → IDR en el siguiente frame. Publica siempre la Segunda pantalla del juego como `game_frame` con `fmt:"h264"` (Annex B, SPS/PPS por IDR, `ts_capture_us`/`idr`, keyframe de respaldo cada ~2 s **de reloj de pared**, no cada N frames) y aplica `input_report` al Npad de su `player` (1..10 → Npad 0..9); al desconectar deja el Npad neutro. El táctil de jugadores >1 no alimenta el panel compartido. La fuente es la cuña inline cuando el panel companion se dibuja dentro de la ventana y, si el juego no la muestra en este PC, el lienzo del mod (o su composición GPU); el cuadro principal nunca se publica por sí mismo. Mientras el teléfono es la única salida, cuenta como Segunda pantalla presente para el runtime del mod aunque no haya ventana auxiliar ni cuña, de modo que el lienzo se siga generando y publicando; al desconectar se retira esa presencia y el runtime vuelve a la rama de pantalla oculta. Ver TEST-0270 y TEST-0275. Aplica `video_config` (`w`/`h` con `0/0` = nativo y `bitrate_kbps` clampeado a 1.000–30.000). **Consume el táctil del `input_report`** (`touch_x`/`touch_y`/`touch_pressed`, SPEC-004 §4) traduciéndolo a los gestos down/move/up de la capa táctil de la Segunda pantalla, con las coordenadas normalizadas a la imagen publicada: cuando el teléfono es la única salida, el panel que el runtime usa para el táctil es el propio lienzo (mapa panel→lienzo identidad); con una salida local (ventana o cuña) se usa su rect. El táctil nativo del panel sigue operativo y gana el último que escriba. **Mientras el juego corre con la Segunda pantalla presente** (`SecondScreenPresent`), el mismo dedo alimenta **también el panel táctil de la consola** (`InputCommon::TouchScreen`, lo que en Cemu es `tpData` del GamePad, CR-173), con las mismas coordenadas normalizadas 0..1 que entrega el ratón: un toque del teléfono no es solo la página del mod cuando el juego compatible puede leerlo. Sin Segunda pantalla el dedo no toca la consola y el táctil del juego lo sigue dando el ratón. Los `input_report` se aplican por `seq` (SPEC-004 R2) y una serie nueva —la app reabierta, que vuelve a 0 aunque el canal primario siga abierto— se reconoce y se aplica. **Consume la inercia** (`motion`: `timestamp_us`, `accel` en m/s² y `gyro` en rad/s, SPEC-004 §4) llevando cada muestra al sensor del gamepad virtual del jugador que envía, en las unidades y ejes que espera ese pad; sin `motion` en el reporte o al desconectar, el sensor queda en cero. **Mantiene vivo el stream**: si el lienzo no cambia durante más de 100 ms (menús, pausa, página estática), reenvía el último lienzo ya codificable al mismo ritmo de repetición que Cemu (CR-036), de modo que el teléfono sigue recibiendo frames y un `video_force_idr` de reconexión no espera a un cambio de contenido. El plazo del respaldo de keyframe se cumple aunque el juego dibuje poco: el Servidor solo anuncia `stream_start` —y el relay media solo entrega su primera access unit— cuando ve un IDR, así que un plazo medido en frames dejaría al teléfono en negro decenas de segundos en el título, los menús y la pausa, donde el lienzo cambia a 1–9 fps. La captura del cuadro, la inyección en el Npad y el táctil son los tres enganches del emulador, documentados en el README del adaptador; el módulo no añade capabilities, mensajes ni campos. Ver TEST-0270, TEST-0275, TEST-0276, TEST-0277, TEST-0278 y TEST-0279.
- **R14 (CR-091/CR-092/CR-174):** el host de Dusklight mantiene el inicio manual (sin gestionar el Servidor ni presentar QR), se anuncia con `game_id="dusklight"` y reintenta la conexión cada 2 s. Al conectar selecciona Twinpad como dispositivo del puerto 1 **solo si ese puerto está libre** (ni mando SDL asignado ni teclado con bindings); si lo ocupa otro control no lo desaloja y Twinpad queda sin asignar hasta que el usuario lo elija a mano en «Device», elección que sí libera el puerto. Los `input_report` de `player` 1..4 se aplican al puerto configurado + (`player`−1), sin desalojar puertos ocupados por otro control; los jugadores cuyo puerto no está libre no se aplican; al desconectar libera los pads virtuales y el dispositivo auto-seleccionado. Publica el panel como H.264 Annex B (Baseline, nivel ≤4.2, SPS/PPS por IDR) con `ts_capture_us`/`idr` y nunca JPEG; un `video_force_idr` recibido produce un IDR en el siguiente frame, y sin él hay un keyframe de respaldo cada ~2 s. **Consume el táctil del `input_report` del Jugador 1** (`touch_x`/`touch_y`/`touch_pressed`, SPEC-004 §4) traduciéndolo a los gestos de su capa táctil local (down/move/up, coordenadas normalizadas); el táctil nativo del companion sigue operativo y gana el último que escriba; los `touch_*` de jugadores >1 se ignoran. **Aplica `video_config`** (SPEC-003 §4): `w`/`h` con `0/0` = nativo, escalado nearest-neighbor antes de codificar, y `bitrate_kbps` clampeado a 1.000–30.000, reiniciando el encoder con IDR al cambiar. No cambia el wire ni añade capabilities.
- **R16 (CR-174):** con `multigamepad:false`, todas las sesiones del mismo `game_id` comparten vídeo, audio, rumble, demandas del juego (`camera_request`, `mic_request`, `keyboard_request`) y telemetría (`video_stage_stats`); cada sesión recibe un `player` estable de 1..10 (primer hueco libre, reutilizado al desconectar) y el Servidor lo añade a los `input_report` que entrega al Plugin. El wire Android→Servidor no cambia: un `player` recibido de Android es E4. El Plugin filtra `seq` por jugador y aplica el estado al mando de ese jugador; el táctil compartido es solo el del Jugador 1. Los datos del dispositivo (`camera_frame`, `mic_chunk`, `amiibo_tag`, `keyboard_input`) se aceptan solo de la sesión con `player:1`; el volumen local no viaja en el wire. Con `multigamepad:true` se conserva el comportamiento histórico de un único dueño de inputs y no hay reparto de jugadores.
- **R17 (CR-175):** el host RetroArch expone a los cores la interfaz de micrófono de libretro usando el wire existente de CR-035, sin mensajes ni capabilities nuevas. `open_mic` acepta la tasa pedida (0 = 32000 Hz) y abre una sesión de micrófono; `set_mic_state(true)` publica `mic_request on=true` y `set_mic_state(false)`/`close_mic` publican `off`. `read_mic` solo entrega muestras con la demanda vigente, desde una cola FIFO s16 drop-old de 1 s (32000 muestras a 32 kHz) que se alimenta con `mic_chunk` validado estrictamente y se resamplea linealmente a la tasa pedida; sin muestras devuelve silencio del tamaño solicitado, y con el micrófono desactivado devuelve -1. La conexión y el anuncio del host siguen el contrato común de RetroArch (inicio manual, reintento cada 2 s); al reconectar se reenvía el estado de demanda vigente y se limpia la cola. Ver TEST-0285.
- **R18 (CR-180):** el producto mantiene un **SDK de integración** en C ABI (`client-sdk/`, librería `twinpad-client`, cabecera `include/twinpad_client.h`, `TWINPAD_CLIENT_ABI = 1`) como **única** implementación del canal Servidor↔Plugin: anuncio, `game_frame`, `input_report`, `video_config` y el encuadre del cuadro con su relación de aspecto (SPEC-003 §4.1). Cada adaptador host enlaza esa librería y aporta solo sus enganches: de dónde sale el frame, a dónde va el táctil y qué hace con el input. Ningún adaptador mantiene copia propia del protocolo, del socket ni del encoder, y el puerto IPC es configurable por el host (`ipc_port`, 0 = 8421). El wire no cambia ni para Android ni para el Servidor.
- **R18.1 (CR-181):** el contrato C cubre todo lo que los adaptadores usaban de su copia, sin obligarles a repartir el wire:
  - **Snapshot de `input_report`** por jugador: `player`, `seq`, botones con nombre (`TWINPAD_BUTTON_*`), d-pad con neutro explícito (`TWINPAD_DPAD_NEUTRAL`), sticks, gatillos, táctil y, cuando el teléfono manda `motion`, `has_motion` con `motion_timestamp_us`, `accel[3]` y `gyro[3]` en las unidades del wire (SPEC-004 §4).
  - **Micrófono** (SPEC-005 R7): `set_mic_demand` publica `mic_request` con la demanda vigente al conectar y en cada cambio, y `read_mic` entrega PCM s16 LE resampleado a la tasa pedida desde la cola drop-old de 1 s; sin demanda no entrega muestras. `mic_pending` (CR-183) devuelve las muestras de 32 kHz pendientes (0 sin demanda): es el dato crudo que el host usa para su colchón de jitter y para decidir cuándo caer a su micrófono local, sin reimplementar el parseo de `mic_chunk`.
  - **Telemetría del pipeline** (`frames_sent`, cuadros publicados/codificados, bytes y duración del último encode) para el diagnóstico del adaptador.
  - La librería se compila posición-independiente: un host puede enlazarla en un ejecutable o en un plugin cargado con `dlopen()`.
  Ver TEST-0291.
- **R18.2 (CR-182):** el SDK cubre además la superficie que solo usaba Cemu, sin cambiar el wire ni el Servidor:
  - **Canal media binario 8426** (CR-054): handshake `game_media_start` y tramas con header de 32 bytes little-endian (magic `0x5457`, `gfn`, timestamp, `idr`, ancho, alto, longitud y formato 1 = H.264) seguidas de la access unit Annex B. Sin listener en 8426 el SDK emite `game_frame` NDJSON; si el canal se cae, vuelve solo a ese camino.
  - **Canal de audio 8422** (SPEC-005 R4/R8): `game_audio_start` con `rate` 48000, `channels` 2 y `sample_fmt` `s16le`; `game_audio_chunk` con `seq`, `ts` y `data` base64url troceado a 16 KiB; `game_audio_stop` al cerrar. Cola drop-old de 8 bloques y bloque mono intercalado a estéreo.
  - **Canal genérico de líneas:** `send_line` para las demandas que solo conoce el host (`camera_request`, `keyboard_request`, `mic_request`, `rumble`) y `take_line` para las que el SDK no consume (`camera_frame`, `video_stage_stats`, `mic_chunk`; `keyboard_input` y `amiibo_tag` pasan a los canales propios de R18.3), con cola acotada drop-old de 64 líneas.
  - **`input_reset`** (CR-106): reinicia la serie de `seq` por jugador para que la sesión de input nueva no se descarte.
  - **Encoder por hardware** (VAAPI/NVENC/QSV/AMF/VideoToolbox) vía FFmpeg como primera opción y OpenH264 como fallback, con el bitrate de `video_config`; `set_hardware_encoder`/`hardware_encoder_active` y `request_keyframe` (IDR en el siguiente frame, CR-051) en la frontera C. Opcional en compilación (`TWINPAD_CLIENT_HARDWARE_ENCODER`): sin FFmpeg el SDK compila y codifica con OpenH264. El número de jugadores del contrato sube a 10, como el wire (CR-174).
  Ver TEST-0291.
- **R18.3 (CR-184):** el SDK cubre los canales genéricos de dispositivo, que dejan de ser responsabilidad de cada adaptador:
  - **Teclado** (CR-044): `set_keyboard_demand` publica `keyboard_request` con el texto completo del form en base64url UTF-8 y `max_length` 1…4096, y lo reenvía al reconectar; `take_keyboard` entrega las transiciones `keyboard_input` validadas (acción `update`/`confirm`/`cancel`, texto solo con `update`, ≤ 2048 B y UTF-8 válido) en una FIFO de 8 con drop-old. `twinpad_client_build_keyboard_request_line` expone el mismo serializador.
  - **NFC** (CR-126): `take_nfc` entrega el dato crudo de la lectura del teléfono validada desde el mensaje `amiibo_tag` del wire (UID de 14 hex minúscula y volcado NTAG215 de 540 B, del que se conservan los primeros 532 B). El canal se llama **NFC** en el SDK porque el dato es genérico; el wire no cambia para Android ni para el Servidor.
  - **Rumble** (CR-033): `publish_rumble` serializa `rumble` con 0…120 B (0 = parar).
  - **`video_stage_stats`** (SPEC-002 R26): `build_stats_line` serializa la geometría y los fragmentos `stages`/`events` que el host calcula en sus propias etapas.
  `take_line` deja de devolver `keyboard_input` y `amiibo_tag`; ambos los consume el SDK.
  Ver TEST-0291.
- **R19 (CR-200):** el host RetroArch completa las funciones 3DS sin cambiar el wire:
  - **Pantalla y táctil:** con el layout de Twinpad y viewport 3DS apilado (relación 5:6), la pantalla superior es la mitad de arriba completa y la inferior el 50% inferior con `x=0.1, w=0.8` (320 de 400 de ancho, centrada); en 3DS lado a lado (3:1), la superior ocupa los primeros 5/9 del ancho y la inferior los 4/9 restantes. DS conserva las mitades completas, salvo el segundo layout lado a lado (CR-208): en DS lado a lado con layout Twinpad, la superior (mitad izquierda) va al teléfono y la inferior (mitad derecha) al PC, con el recorte de software y la vista de hardware desplazados al origen x/y correspondiente, y el táctil sigue usando el rectángulo de la pantalla táctil (mitad derecha). En el resto de layouts el táctil usa el mismo rectángulo que la pantalla inferior. **CR-201:** la opción `Settings → Video → Game Screens → Screen Layout` incluye `Twinpad` también con cores de 3DS (es global, no depende del core); con el plugin cargado, al conectarse el plugin al Servidor el host pone `video_screen_layout = 3` (Twinpad) antes de calcular el viewport y sincroniza el layout con el plugin, y al desconectarse lo devuelve a `video_screen_layout = 0` (Vertical, valor por defecto). El cambio solo se aplica al cambiar el estado de conexión y registra `[Twinpad] Screen Layout auto -> Twinpad` o `[Twinpad] Screen Layout auto -> Vertical (default)`. No bloquea cambios manuales entre transiciones ni cambia el wire. **CR-202:** el reparto se aplica también a cuadros de hardware (render por GPU, p. ej. Azahar): con layout Twinpad el host crea un mapa de vistas de una sola vista (pantalla superior, mitad de arriba en apilado o 5/9 izquierdos en 3DS lado a lado) para el PC, y el plugin recibe el FBO completo del core mediante el callback opcional `read_hw_frame_bgrx` del driver (`glcore` lo lee de `hw_render_fbo` en BGRX, con el orden de filas de GL) y recorta la pantalla inferior para el teléfono; sin ese callback se conserva el readback del viewport como respaldo. El wire no cambia.
  - **Giro:** con el plugin Twinpad cargado, `set_sensor_state(port, RETRO_SENSOR_ACCELEROMETER_ENABLE/GYROSCOPE_ENABLE, rate)` y sus `DISABLE` devuelven `true` aunque el driver nativo no tenga sensores; las muestras siguen viniendo de `get_sensor_input` (CR-197). El ajuste `Input → Sensors` debe estar activo.
  - **NFC:** el manifiesto declara la función `amiibo_tag` (`nfc: experimental`, `gyro: experimental`); Android habilita la lectura NFC solo si el juego seleccionado es «cemu» o «retroarch», con Twinpad vinculado y el ajuste «Activar envío NFC» activo. El plugin RetroArch consume `take_nfc` y mantiene el puente de 540 B descrito en §4; el montaje en el juego 3DS requiere el core Azahar con el parche `integrations/retroarch/twinpad/patches/azahar-nfc.patch` (aplica a Azahar `6d60f10`), que sondea el archivo en cada `retro_run` y llama a `LoadAmiibo`/`RemoveAmiibo` sobre `nfc:u`; un core sin el parche no tiene interfaz NFC y no monta el tag. Ver TEST-0305, TEST-0306, TEST-0307 y TEST-0308.

## 12. Contracts

| Contract | Canonical source | Notes |
|---|---|---|
| Campos del anuncio y selección (`game_select`/`game_selected`/`games_available`) | este documento §4/§12 | NDJSON estricto; selección obsoleta conserva fuente viva y retorna lista |
| Canal IPC SDK ↔ Servidor | este documento §4/§12; ADR-008; CR-015 para metadata H.264 | local al PC; medios Plugin→Servidor y snapshot input Servidor→Plugin |
| SDK de integración (CR-180/CR-181/CR-182/CR-183/CR-184) | `client-sdk/include/twinpad_client.h`; ADR-012 | C ABI 1; el host solo aporta enganches; media 8426, audio 8422, líneas del host, la cola del micrófono y los canales de teclado, NFC, rumble y `video_stage_stats` dentro; el SDK entrega el dato crudo y el plugin lo adapta a su formato; wire sin cambios |
| Reparto de jugadores (CR-174) | este documento §4/§11 R16 | `player` 1..10 solo Servidor→Plugin; `seq` por jugador; Android→Servidor sin el campo |
| Consulta de QR de integraciones host ↔ Servidor | Servidor PC / Decky (CR-007/CR-009/CR-119) | TCP 127.0.0.1:8423; petición `GET_QR\n`, respuesta NDJSON `{uri, modules, cemu_live}`; Cemu no la consume |
| Streams que el juego alimenta | SPEC-003 (video), SPEC-005 (audio) | referenciados |
| Diagnóstico de orientación Cemu (CR-016/CR-017) | SPEC-004 §4 | La ventana externa se alimenta del snapshot de `input_report`; no crea un mensaje nuevo ni se transmite fuera del PC. |
| Lectura Amiibo por NFC del teléfono (CR-126/CR-200) | este documento §4 y §11 R19; DES-004 §5/§6 | `amiibo_tag` por la sesión autenticada; volcado NTAG215 de 540 B; Cemu consume los primeros 532 B (`AmiiboRawNFCData`) y persiste la copia virtual por UID; RetroArch escribe un puente local de 540 B (532 + 8 ceros) que el core Azahar parcheado monta en `nfc:u`; el tag físico nunca se escribe. |
| Vibración del DualSense virtual (CR-131) | este documento §4; SPEC-004 §8.4 | `rumble_motors` por la sesión autenticada, solo al dueño de inputs; `strong`/`weak` 0–255; sin persistencia ni efecto sobre el `rumble` de Cemu. |

## 13. Examples (Given / When / Then)

```gherkin
Scenario: El host con Pairing por QR inicia el servidor y presenta el QR (REQ-006 AC-6)
  Given la integración host del Plugin SDK se inicia
  When el Servidor PC no existe
  Then el host inicia el Servidor y presenta el QR vigente
  When el Servidor PC ya está activo
  Then el host reutiliza la instancia y presenta el QR sin crear otro proceso

Scenario: Cemu se conecta automáticamente sin QR (CR-119)
  Given Cemu carga un título
  When el Servidor PC está disponible
  Then Cemu solicita la conexión sin menú de inicio ni QR

Scenario: Selección automática de fuente única
  Given una sesión vinculada y un único Plugin vivo
  When Android recibe games_available
  Then envía game_select para ese game_id y espera game_selected antes de mostrar medios

Scenario: Selección explícita entre varios Plugins
  Given una sesión vinculada y varios Plugins vivos
  When Android recibe games_available
  Then muestra una lista de elección
  When el usuario elige un Plugin vivo
  Then el Servidor confirma game_selected y retransmite solo sus medios

Scenario: Selección obsoleta conserva la fuente viva
  Given un Plugin A seleccionado y vivo
  When Android solicita un Plugin B que dejó de estar vivo
  Then el Servidor conserva A y envía la lista games_available vigente

Scenario: Inputs disponibles antes de seleccionar fuente
  Given una sesión activa sin Plugin seleccionado
  When Android envía input_report válido
  Then el Servidor conserva el snapshot por sesión
  When el usuario selecciona un Plugin
  Then el SDK puede obtener el snapshot mediante poll_input()

Scenario: Sin fuente no se inventan medios
  Given una sesión activa sin Plugin seleccionado
  When el Servidor produce la salida de streams
  Then no captura escritorio ni envía video demo o PCM sintético

Scenario: Plugin seleccionado desaparece
  Given un Plugin seleccionado con streams activos
  When se cierra su conexión primaria
  Then el Servidor detiene sus streams y publica la lista actualizada
  And Android procesa automáticamente una única fuente restante o muestra la lista si hay varias
```

## 14. Invariants

- La lista de juegos disponibles coincide exactamente con los anuncios vivos.
- Ningún stream de SPEC-003/005 emite contenido de un juego no disponible.

## 15. What "complies" means

Cumple este SPEC quien honre §3, produzca §5, reproduzca §9 con sus triggers, cumpla §10, mantenga §14 y pase §16. Lo no definido no es requerido.

## 16. Verification

| Aspect | Verified by |
|---|---|
| Detección automática (AC-1) y liveness | TEST-021 |
| Selección de fuente por sesión y relay A/V | TEST-051 |
| Retención, entrega y polling del snapshot input | TEST-052 |
| Selección automática de una fuente y lista Android para varias | TEST-053 |
| Fuente PCM separada del SDK y protocolo `game_audio_*` | TEST-036 |
| Conexión Cemu title-scoped, reintento, framing IPC y recepción de input | TEST-044 |
| Cemu con auto-conexión fija, menú de solo Configuraciones y H.264 activo por defecto | TEST-046 |
| QR vigente consultado por loopback para hosts que lo usan; Cemu no lo consume | TEST-047 |
| Relay Cemu del DRC sin tope de framerate (CR-029), sin selección de pantalla ni captura/demo Server | TEST-054 |
| Resolución de emisión del GamePad aplicada en Cemu: escala del DRC a w/h de `video_config` antes del encode, en ambas direcciones (upscale permitido, CR-074); `0/0` = nativo (TEST-0149/0150) | TEST-088 |
| Cemu TV→PC y DRC/GamePad→Android independientes, sin mezcla y con volúmenes/rutas separados (CR-012) | TEST-062 (gate de banco físico) |
| Anuncio Cemu confirmado antes de la conexión; sin inicio manual que cancelar | TEST-050 |
| IPC H.264 conserva timestamp monotónico del encoder e indicador IDR (CR-015) | TEST-073 |
| VPAD temporal de Jugador 1 solo cuando falta, sin sobreescribir ni persistir perfil local (CR-013) | TEST-064 |
| Monitor Cemu opt-in en ventana externa, con orientación recibida y mapeada a VPAD (CR-016/CR-017) | TEST-079 |
| Vibración del VPAD de Cemu: patrón de `VPADControlMotor` reenviado como `rumble` y reproducido en el teléfono a 60 Hz, parada con longitud 0 (CR-033) | TEST-092 |
| Lente seleccionada del teléfono (frontal por defecto, opt-in del drawer) enviada a Cemu como `camera_frame` H.264 320x240 a 30 fps, validada y enrutada solo al Plugin Cemu (CR-034) | TEST-093 (core), TEST-094 (servidor), TEST-095 (Android) |
| Demanda de cámara gobernar el envío: `camera_request` Cemu→Android con transiciones del uso HLE y gating combinado (juego «cemu» && demanda vigente) antes de encender la cámara frontal (CR-038) | TEST-097 (core), TEST-098 (servidor), TEST-099 (Android), TEST-0100 (Cemu) |
| Micrófono del teléfono bajo demanda: `mic_request` del Plugin (HLE `mic` de Cemu e interfaz de micrófono de RetroArch), captura Android con gating combinado (Plugin seleccionado && demanda vigente) y `mic_chunk` validado hacia la cola drop-old del Plugin (CR-035/CR-175) | TEST-0101 (core), TEST-0102 (servidor), TEST-0103 (Cemu), TEST-0104 (Android), TEST-0285 (RetroArch), TEST-0286 (Android) |
| Teclado del juego bajo demanda: con Twinpad conectado el overlay ImGui de `swkbd` NO se dibuja y `keyboard_request` (texto vigente + techo) va a Android con transiciones del HLE; el IME del teléfono responde `keyboard_input` (update completo del form / confirm que acepta / cancel que cierra sin decidir) que Cemu aplica al formString (CR-044) | TEST-0106 (core), TEST-0107/0108 (servidor), TEST-0109 (Android), TEST-0110 (Cemu) |
| Amiibo por NFC del teléfono: `amiibo_tag` (volcado NTAG215 de 540 B, `present`/`uid`/`data`) validado y releado al Plugin vivo seleccionado, montado como tag virtual con copia por UID y desmontado al retirar el tag sin perder los cambios (CR-126); en RetroArch puente local de 540 B y parche del core Azahar (CR-200) | TEST-0220 (core), TEST-0221 (servidor), TEST-0222 (Android), TEST-0223 (Cemu), TEST-0307 (puente RetroArch), TEST-0308 (Android) |
| Estado `virtual_pad_state` (CR-130): codec estricto server→Android, estado inicial al vincular/reanudar, transiciones efectivas y ruta LAN exclusiva con el HID local suspendido | TEST-0226 (core), TEST-0227 (Android) |
| Vibración del DualSense virtual (CR-131): `rumble_motors` estricto, lectura del output report USB `0x02` (`valid_flag0`/`valid_flag2`, parada con flags a cero) y reproducción Android | TEST-0228 (core), TEST-0229 (Android), TEST-0230 (servidor) |
| Reparto de jugadores y wire `player` (CR-174): campo opcional 1..10 en Servidor→Plugin, rechazo desde Android y filtro de `seq` por jugador | TEST-0282 (core/servidor) |
| Medios y demandas compartidos entre dos sesiones del mismo juego (CR-174): mismo audio, rumble/demandas y telemetría, sin reparto destructivo | TEST-0283 (servidor) |
| Adaptadores host (CR-174): aceptan `player` y enrutan al mando/puerto del jugador correspondiente | TEST-0284 (host) |
| SDK de integración (CR-180): anuncio con la identidad y capabilities del host, parseo estricto de `input_report`, encuadre de relación de aspecto dentro de la librería y frontera C (creación validada, start/stop, frame sin conexión, jugador fuera de rango) | TEST-0291 |
| Superficie del SDK que usan los adaptadores (CR-181): snapshot completo con `player`/`seq`/inercia, demanda y lectura de micrófono, telemetría, y enlace estático dentro de un plugin `dlopen` | TEST-0291 (host) |
| Canales de Cemu dentro del SDK (CR-182): header media de 32 bytes little-endian con `gfn`/timestamp/`idr`/geometría/formato, `game_media_start`, `game_audio_start`/`chunk`/`stop`, puertos 8426/8422, cola de líneas del host y `input_reset` reconocido sin confundirlo con `input_report` | TEST-0291 (host) |
| Adaptadores RetroArch, Dusklight y Eden Duo enlazan el SDK y conservan solo sus enganches: mapeo de pad, táctil, recorte de pantalla e inercia; el wire, el socket y el encoder salen de la librería (CR-181) | TEST-0291, TEST-0285 (RetroArch), TEST-0270 (Eden Duo) |
| Geometría 3DS en RetroArch (CR-200): apilado 5:6 con inferior centrada al 80% y lado a lado 3:1 con superior 5/9 e inferior 4/9; DS sin cambios; mismo rect para el táctil | TEST-0305 |
| Integración viva RetroArch + Azahar (CR-200): plugin cargado, publicación de pantalla 900x1080, interfaz de sensor aceptada y en uso, micrófono abierto y primera lectura | TEST-0306 (manual, 2026-12-15) |
| Puente NFC de RetroArch (CR-200): escritura atómica de 540 B (532 del SDK + 8 a cero), ruta configurable y borrado al retirar/desconectar | TEST-0307 |
| Lector NFC Android para RetroArch (CR-200): la puerta admite «cemu» y «retroarch» con sesión y ajuste, y rechaza el resto | TEST-0308 |
| Selección automática del layout Twinpad en RetroArch (CR-201): la opción global aparece también con 3DS; al conectar el plugin al Servidor se selecciona Twinpad y al desconectarse vuelve a Vertical (por defecto), con log del cambio | TEST-0309 (live, 2026-12-15) |
| Layout Twinpad en RetroArch con render GPU (CR-202): con Azahar y *Super Mario 3D Land* el PC usa una vista de 400×240 sobre el cuadro de 400×480 y el plugin lee el FBO completo 400×480 con la pantalla superior arriba y la inferior abajo para recortar la del teléfono; wire sin cambios | TEST-0310 (live, 2026-12-15) |
| Segundo layout de DS con layout Twinpad (CR-208): en 512×192 el PC recibe la mitad derecha (inferior), el teléfono la izquierda (superior) y el táctil apunta a la mitad derecha; 3DS lado a lado, DS apilado y sin layout no cambian | TEST-0311 (host build, 2026-12-15) |

## 17. Open questions

- ¿Lenguajes/runtimes soportados por el SDK en v1 (C/C++ nativo, otros)? — owner: Eng lead — 2026-10-07 — **resuelta por el owner (usuario): SDK v1 como crate Rust (`twinpad-sdk`) con API de anuncio; el wrapper C/C++ (motores/AAA) entra como capa FFI posterior.**
- ¿Mecanismo IPC concreto (named pipe, localhost socket)? — owner: Eng lead — 2026-10-07 — **resuelta por el owner (usuario): TCP localhost (127.0.0.1:8421 por defecto) con NDJSON, mismo estilo de framing que la sesión de SPEC-001; ver ADR-008. La conexión viva ES el anuncio vivo (liveness R2/§9); named pipes de Windows quedan como alternativa futura.**

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.55.0 | 2026-12-15 | Owner + Buffy (agente) (CR-208) | §7/§11 R19/§16: en DS lado a lado (segundo layout del core) con layout Twinpad el reparto se invierte: el PC recibe la mitad derecha (inferior) y el teléfono la izquierda (superior), con origen x/y en el recorte de software y en el mapa de vistas de hardware; el táctil sigue apuntando a la pantalla táctil; 3DS y DS apilado sin cambios; wire sin cambios; TEST-0311 |
| 1.54.0 | 2026-12-15 | Owner + Buffy (agente) (CR-202) | §7/§11 R19/§16: el layout Twinpad en RetroArch se aplica también a cuadros de hardware: el PC muestra solo la vista superior (mapa sintético) y el plugin recibe el FBO completo del core (`read_hw_frame_bgrx` en glcore) para recortar la inferior del teléfono; wire sin cambios; TEST-0310 |
| 1.53.0 | 2026-12-15 | Owner + Buffy (agente) (CR-201) | §7/§11 R19/§16: `Screen Layout = Twinpad` es global (también en 3DS) y el host de RetroArch lo selecciona automáticamente al conectar Twinpad y lo devuelve a Vertical (por defecto) al desconectar; wire sin cambios; TEST-0309 |
| 1.52.0 | 2026-12-15 | Owner + Buffy (agente) (CR-200) | §4/§7/§9/§11 R19/§16: RetroArch 3DS completa pantalla y táctil (geometría 3DS), giro (`set_sensor_state` aceptado con plugin), NFC (manifiesto `amiibo_tag`, puente local de 540 B y parche del core Azahar) y lector NFC Android para «retroarch»; wire sin cambios; TEST-0305/0306/0307/0308 |
| 1.51.0 | 2026-12-14 | Owner + Buffy (agente) (CR-199) | §4 `keyboard_input`: sin demanda `keyboard_request` vigente el Servidor escribe el texto en la PC con un teclado virtual `uinput` (`confirm` = Enter, `cancel` = Esc) en vez de reenviarlo al Plugin; wire sin cambios; TEST-0304 |
| 1.49.0 | 2026-12-11 | Owner + Buffy (agente) (CR-187) | §4/§7 R12: Cemu deja de anunciar `input_consumption` y el Servidor vuelve a espejar su input en el DualSense virtual; la inyección directa de Twinpad se limita al VPAD mapeado con Twinpad para no sobrescribir un DualSense/SDL configurado; TEST-0289/TEST-0293 |
| 1.48.0 | 2026-12-10 | Owner + Buffy (agente) (CR-184) | §11 R18.3/§12: el SDK valida y serializa el teclado (`keyboard_request`/`keyboard_input`), el NFC (`amiibo_tag` del wire, canal `nfc` en el SDK), el rumble y `video_stage_stats`; `take_line` deja de servirlos y Cemu borra su canal de teclado; TEST-0291/TEST-0110/TEST-0223 |
| 1.47.0 | 2026-12-10 | Owner + Buffy (agente) (CR-183) | §11 R18.1/§12: `twinpad_client_mic_pending` expone el dato crudo de la cola del micrófono y Cemu borra su canal duplicado conservando su colchón y su fallback; TEST-0291 |
| 1.46.0 | 2026-12-10 | Owner + Buffy (agente) (CR-182) | §11 R18.2/§12/§16: el SDK cubre el canal media binario 8426, el audio del juego 8422, el canal genérico de líneas, `input_reset` y el encoder por hardware con fallback OpenH264; jugadores del contrato a 10; TEST-0291 |
| 1.45.0 | 2026-12-10 | Owner + Buffy (agente) (CR-181) | §11 R18.1/§16: el SDK cubre el snapshot completo (`player`, `seq`, botones con nombre, d-pad con neutro, táctil e inercia), la demanda y lectura de micrófono y la telemetría; posición-independiente para plugins `dlopen`; RetroArch, Dusklight y Eden Duo migrados y sin copia propia; TEST-0291 |
| 1.44.0 | 2026-12-10 | Owner + Buffy (agente) (CR-180) | §11 R18/§12/§16: SDK de integración en C ABI (`client-sdk`, ADR-012) como única implementación del wire, del transporte y del encoder; cada adaptador solo aporta enganches; wire sin cambios; TEST-0291 |
| 1.43.0 | 2026-12-10 | Owner + Buffy (agente) (CR-178) | §7/R12: Cemu anuncia `capabilities` [second_screen, audio, input_consumption]; el Servidor deja de espejar sus inputs en el DualSense virtual (SPEC-004 §8.4, CR-177); TEST-0289 |
| 1.42.0 | 2026-12-09 | Owner + Buffy (agente) (CR-175) | §4/§7/R17: el micrófono del teléfono llega a RetroArch por `retro_microphone_interface_t` con el wire `mic_request`/`mic_chunk` de CR-035, cola drop-old y resampling a la tasa del core; Android captura con cualquier Plugin seleccionado; `retroarch` queda `microphone: experimental`; TEST-0285/0286 |
| 1.41.0 | 2026-12-09 | Owner + Buffy (agente) (CR-174) | §4/§7/R8/R12/R14/R15/R16: modo `multigamepad:false` con medios compartidos e inputs por jugador; `player` 1..10 en Servidor→Plugin, `seq` por jugador y reparto estable por sesión; TEST-0282/0283/0284 |
| 0.1.0 | 2026-10-07 | Eng lead + agent | Draft inicial: detección de juego con SDK |
| 1.0.0 | 2026-10-08 | Owner (usuario) | Approved: IPC por TCP localhost NDJSON (ADR-008); SDK v1 en Rust; publicación a la app incluida (AC-1 completo) |
| 1.1.0 | 2026-10-17 | Owner + Twinpad team (CR-003) | Segunda conexión IPC para PCM y source callback con cola bounded drop-old |
| 1.2.0 | 2026-10-17 | Product owner + Twinpad team (CR-004) | Añade excepción experimental Cemu con captura GamePad opt-in inicialmente limitada a 5 fps (límite histórico supersedido por CR-010) y PCM DRC desacoplado |
| 1.3.0 | 2026-10-18 | Product owner + Twinpad team (CR-005) | Cemu conecta/reintenta por título y consume input_report del GamePad emulado; conserva fallback de video actual |
| 1.4.0 | 2026-10-18 | Product owner + Twinpad team (CR-006) | Auto-connect Cemu persistente opt-in y menú Twinpad con inicio manual/configuraciones |
| 1.5.0 | 2026-10-18 | Product owner + Twinpad team (CR-007) | “Iniciar conexión” inicia/reutiliza el Servidor PC, consulta el QR vigente solo por loopback, lo muestra antes de iniciar el adaptador y pregunta al cerrar si detener el proceso propio |
| 1.6.0 | 2026-10-18 | Product owner + Twinpad team (CR-008) | Cemu publica la imagen DRC automáticamente sin abrir Separate GamePad View ni pedir seleccionar pantalla; el límite inicial de 5 fps fue supersedido por CR-010 |
| 1.7.0 | 2026-10-18 | Product owner + Twinpad team (CR-009) | Cemu se registra antes del QR para que el primer Pairing seleccione DRC; captura desktop se limita a pruebas explícitas |
| 1.8.0 | 2026-10-18 | Product owner + Twinpad team (CR-010) | El host inicia/reutiliza servidor y presenta QR; selección de Plugin Android, relay exclusivo, polling de input y DRC hasta 60 fps |
| 1.9.0 | 2026-10-19 | Product owner + Twinpad team (CR-012) | Audio TV permanece local; PCM DRC/GamePad Cemu es la única fuente de Android; no cambia el contrato wire |
| 1.10.0 | 2026-10-19 | Product owner + Twinpad team (CR-013) | Cemu crea temporalmente el VPAD de Jugador 1 si falta; conserva configuraciones existentes y no persiste el temporal |
| 1.11.0 | 2026-10-20 | Product owner (CR-015) | Define `ts_capture_us` e `idr` obligatorios en `game_frame(fmt=h264)` para preservar metadata del encoder en el relay |
| 1.12.0 | 2026-10-22 | Product owner + Twinpad team (CR-016) | Añade monitor Cemu opt-in de orientación recibida y mapeada a VPAD, sin cambio del protocolo |
| 1.13.0 | 2026-10-22 | Product owner + Twinpad team (CR-017) | Mueve el monitor Cemu a ventana wxWidgets independiente y ampliable; sin cambio wire |
| 1.14.0 | 2026-10-27 | Product owner + Twinpad team (CR-023) | SDK Twinpad como vía principal del giroscopio para terceros; Config externa y gamepad estándar sin giroscopio; sin cambio wire |
| 1.15.0 | 2026-10-28 | Product owner (CR-029) | Cemu publica la DRC sin tope de framerate ni pacing; el wire de SPEC-005 no cambia |
| 1.16.0 | 2026-10-28 | Product owner (CR-030) | El DRC se escala a la resolución de `video_config` antes del encode (nearest, sin upscale); sin cambio wire |
| 1.17.0 | 2026-11-04 | Product owner (CR-074) | Escalado bidireccional del DRC y `0/0` = nativo (drawer «Nativa»); sin cambio wire |
| 1.17.0 | 2026-10-28 | Product owner (CR-033) | Añade el mensaje Cemu→Android `rumble` con el patrón de `VPADControlMotor` (máx. 120 bytes, parada con longitud 0) y su reproducción con vibrador a 60 Hz |
| 1.18.0 | 2026-10-28 | Product owner (CR-034) | Añade el mensaje Android→Cemu `camera_frame` (H.264 320x240, 30 fps) con cámara frontal; sin cambio en el resto del wire |
| 1.19.0 | 2026-10-29 | Product owner (CR-038) | Añade el mensaje Cemu→Android `camera_request` (transiciones del uso HLE de cámara del juego); Android solo enciende la cámara frontal con juego seleccionado Y demanda vigente |
| 1.20.0 | 2026-10-29 | Product owner (CR-035) | Añade los mensajes `mic_chunk` (Android→Cemu, PCM s16le mono 32 kHz bajo demanda) y `mic_request` (Cemu→Android, transiciones MICOpen/MICClose del HLE `mic`); el teléfono solo graba con juego seleccionado Y demanda vigente |
| 1.21.0 | 2026-10-29 | Product owner (CR-036) | Regla de continuidad del video de Cemu: repetición del último frame DRC cada ≤100 ms con plugin conectado; readback del DRC acepta RGB8/RGBA8/BGRA8 (unorm/srgb) hasta 4K y los descartes se registran en el log (no silenciosos); sin cambio de wire |
| 1.22.0 | 2026-10-30 | Product owner (CR-034) | El envío de `camera_frame` es opt-in desde el drawer (toggle + selector frontal/trasera, frontal por defecto); wire sin cambios |
| 1.23.0 | 2026-10-30 | Product owner (CR-044) | Añade los mensajes `keyboard_request` (Cemu→Android: texto vigente del form + techo al aparecer/cambiar/desaparecer el teclado HLE `swkbd`; overlay de Cemu suprimido con Twinpad conectado) y `keyboard_input` (Android→Cemu: update/confirm/cancel del IME del teléfono, texto completo en base64url UTF-8); el teléfono solo edita con juego «cemu» seleccionado Y demanda vigente |
| 1.23.1 | 2026-10-30 | Product owner (CR-044) | `keyboard_input update` acepta texto base64url vacío (0 bytes): el borrado completo del form del IME Android llega como `update` con texto vacío (cataires de core, servidor, Cemu y Android alineados; `confirm`/`cancel` siguen exigencia exactamente vacía) |
| 1.23.2 | 2026-10-30 | Product owner (CR-044) | Semántica de `cancel` definida: cierra el form del HLE `swkbd` sin decidir (`swkbd_cancelInput`: `isActive=false`, `decideButtonWasPressed` intacto — el juego percibe el cierre con su polling de estado) y publica `on=false` al teléfono; «retrocede» sin validar el texto (la publicación del form corrige además la lectura del buffer `wchar_t` de 32-bit que desfasaba el eco tras la primera letra) |
| 1.25.0 | 2026-11-06 | Buffy (agente) (CR-085 + CR-086) | `host_metrics`: el par opcional `vram_used_mb`/`vram_total_mb` (MiB, DRM del host) sustituye a `fan_percent`, que se elimina del wire; se confirman `cpu_temp_c`/`gpu_temp_c` como campos opcionales del hwmon; TEST-0177/0180/0181 |
| 1.31.0 | 2026-11-26 | Owner + Buffy (agente) (CR-130) | §4/§12: estado `virtual_pad_state` server→Android en la sesión autenticada, sincronizado al conectar/reanudar y al conmutar el DualSense virtual; TEST-0226/0227 |
| 1.32.0 | 2026-11-26 | Owner + Buffy (agente) (CR-131) | §4/§12: mensaje `rumble_motors` server→Android con las intensidades del output report del DualSense virtual, solo al dueño de inputs; TEST-0228/0229/0230 |
| 1.40.0 | 2026-12-01 | Owner + Buffy (agente) (CR-173) | R15 y §7: con la Segunda pantalla presente el táctil del `input_report` alimenta también el panel de la consola (paridad con `tpData` de Cemu) y el adaptador acepta la serie nueva de `seq` de una app reabierta; wire sin cambios; TEST-0279 |
| 1.39.0 | 2026-12-01 | Owner + Buffy (agente) (CR-172) | R15 y §7: el keyframe de respaldo de Eden Duo se cumple por reloj (≤2 s) y no por número de frames, de modo que el teléfono que entra con el juego en marcha recibe imagen en ~1 s; wire sin cambios; TEST-0278 |
| 1.38.0 | 2026-11-30 | Owner + Buffy (agente) (CR-171) | R15 y §7: la inercia del `input_report` llega al gamepad virtual y la Segunda pantalla sigue emitiendo cuando el lienzo no cambia (repetición a 100 ms); wire sin cambios; TEST-0277 |
| 1.37.0 | 2026-11-30 | Owner + Buffy (agente) (CR-170) | R15 y §7: el host de Eden Duo consume el táctil del `input_report` sobre la capa táctil de la Segunda pantalla, con el lienzo como panel cuando el teléfono es la única salida; wire sin cambios; TEST-0276 |
| 1.36.0 | 2026-11-30 | Owner + Buffy (agente) (CR-169) | R15 y §7: el host de Eden Duo publica siempre la Segunda pantalla (cuña inline o lienzo del mod, nunca la TV); con el teléfono como única salida el runtime del mod cuenta con esa presencia y sigue publicando el lienzo; TEST-0275 |
| 1.35.0 | 2026-11-29 | Owner + Buffy (agente) (CR-167) | R15: Eden Duo como host en el PC (anuncio `eden-duo`, Segunda pantalla H.264, mando en el Npad de Player 1)
| 1.34.0 | 2026-11-29 | Owner + Buffy (agente) (CR-165) | §4: la acción Done del IME solo oculta el teclado del teléfono y no emite `keyboard_input`; con Twinpad conectado el teclado físico del PC no alimenta el form del swkbd |
| 1.33.0 | 2026-11-27 | Owner + Buffy (agente) (CR-137) | §4: la activación del lector `amiibo_tag` en Android añade el ajuste «Activar envío NFC» del drawer (apagado por defecto, opt-in); sin marcarlo no se activa el reader mode, y apagarlo desmonta el tag vigente; wire sin cambios |
| 1.26.0 | 2026-11-06 | Buffy (agente) (CR-090) | `mic_chunk` añade el gate del interruptor del drawer («Enviar micrófono al GamePad», activado por defecto) al juego seleccionado + `mic_request` de CR-035; wire sin cambios; TEST-069 |
| 1.27.0 | 2026-11-06 | Owner (CR-091) | Segundo host experimental Dusklight: inicio manual con reintento, Twinpad como dispositivo seleccionable/auto-seleccionado por puerto y Segunda pantalla H.264 conforme a SPEC-003 §4 (sin JPEG); sin cambio de wire |
| 1.28.0 | 2026-11-06 | Owner (CR-092) | R14: la auto-selección del puerto 1 exige que esté libre; el host consume el táctil del `input_report` sobre su capa táctil local y aplica `video_config` (resolución escalada y bitrate) con IDR al reconfigurar; sin cambio de wire |
| 1.29.0 | 2026-11-25 | Owner (CR-119) | Cemu: conexión automática fija, menú Twinpad de solo Configuraciones, sin QR ni inicio manual; el canal QR loopback queda para la web local y Decky; sin cambio de wire |
| 1.30.0 | 2026-11-26 | Owner + Buffy (agente) (CR-126) | Añade `amiibo_tag` (Android→Cemu): lectura NFC de solo lectura del teléfono (volcado NTAG215 de 540 B), relay solo al Plugin Cemu seleccionado y tag virtual con copia persistente por UID en userData de Cemu; TEST-0220..0223 |
