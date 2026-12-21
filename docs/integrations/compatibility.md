# Twinpad — Compatibilidad por integración

> **Qué es:** el estado actual de las funciones de Twinpad en cada host de PC.
> **Qué no es:** un contrato nuevo. El comportamiento normativo vive en
> [`SPEC-002`](../specs/SPEC-002-android-pairing-ui.md),
> [`SPEC-003`](../specs/SPEC-003-video-stream.md) y
> [`SPEC-006`](../specs/SPEC-006-plugin-sdk-detection.md); esta tabla solo resume
> qué hay implementado en cada adaptador.

| | |
|---|---|
| Documento | Compatibilidad por integración |
| Versión | 0.2.16 |
| Estado | Referencia (no normativa) |
| Última actualización | 2026-12-21 |
| Fuente | Código de los adaptadores y documentación vigente del repo |

## Matriz

| Función | Cemu (Wii U) | RetroArch (Wii U) | Dusklight (Wii/GC) | Eden Duo (Switch) | RetroArch (DS) | RetroArch (3DS) |
|---|:---:|:---:|:---:|:---:|:---:|:---:|
| **Táctil** | 🟢 | 🟡 | 🟢 | 🟡 | 🟢 | 🟡 |
| Transmisión de vídeo | 🟢 | 🟢 | 🟢 | 🟢 | 🟢 | 🟢 |
| Sonido de gamepad | 🟢 | ❌ | ❌ | ❌ | ❌ | ❌ |
| NFC | 🟡 | 🔴 | ❌ | 🔴 | ❌ | 🟡 |
| Micrófono | 🟡 | 🔴 | ❌ | ❌ | 🟢 | 🟡 |
| Cámara | 🟡 | 🔴 | ❌ | ❌ | ❌ | 🔴 |
| Gyro | 🟢 | 🟡 | 🔴 | 🟡 | ❌ | 🟡 |
| Teclado | 🟢 | ❌ | ❌ | ❌ | ❌ | ❌ |
| **Multigamepad** | 🟡 | 🟡 | 🟡 | 🟡 | 🟡 | 🟡 |

Cada columna es un host y la plataforma que emula: **Cemu** es el Cemu de
escritorio, el host de **Wii U** con GamePad y Segunda pantalla; **RetroArch
(Wii U)** es la misma plataforma dentro de RetroArch, con el core **Cemu**
(`cemu_libretro`, un port aparte del mismo emulador); **Dusklight** es el host de
Wii y GameCube; **Eden Duo** el de Switch y **RetroArch** el de DS y 3DS.
Las dos primeras columnas son la misma plataforma con dos hosts distintos: lo
que cambia es el adaptador, no el juego.

## Multigamepad

`multigamepad` es una propiedad booleana de cada entrada del manifiesto:

- **`true`:** cada Twinpad en Android muestra una pantalla diferente del
  juego; cada teléfono es una salida visual independiente.
- **`false`:** todos los Twinpads conectados ven el mismo vídeo, el mismo audio
  y el mismo estado táctil; cada uno aporta sus propios inputs (jugador 1,
  jugador 2, …) y el volumen del gamepad depende de la configuración local de
  cada teléfono. Ejemplo: dos personas jugando a Wii U se detectan como
  jugador 1 y 2, pero ambas ven la misma pantalla en sus teléfonos.

Estado actual: `false` en todas las integraciones y el modo `false` está
implementado (CR-174): el Servidor asigna un jugador estable por sesión (1..10)
y etiqueta los `input_report` reenviados; cada adaptador enruta ese jugador a su
pad — Cemu VPAD 0/1, Eden Duo Npad 0..9, Dusklight puerto configurado + jugador−1
y RetroArch puertos 0..7. El vídeo, el audio y el táctil (Jugador 1) son
compartidos; el volumen lo fija cada teléfono. El modo `true` (una pantalla
independiente por teléfono) sigue sin implementación en ningún host. Los
adaptadores Cemu, Dusklight y RetroArch compilan; Eden Duo verificó su núcleo y
hooks, con el build completo del emulador pendiente. Falta la validación en
banco físico con varios teléfonos.

## Manifiesto del Servidor

El Servidor aplica esta matriz desde [`server/integrations.json`](../../server/integrations.json),
embebido en el binario. El manifiesto no cambia el wire de SPEC-006: decide
qué mensajes tienen ruta para cada `game_id` y declara `multigamepad`.

- Cada entrada usa el `game_id` que anuncia el Plugin (`cemu`, `dusklight`,
  `eden-duo`, `retroarch`) y declara `multigamepad`, sus `features` y
  `messages`.
- Los hosts sin entrada usan el perfil `generic`, que conserva las rutas
  históricas; para audio sigue siendo obligatoria la capability `audio`
  anunciada por el Plugin.
- `retroarch` es una sola entrada para DS y 3DS; las diferencias de táctil y
  NFC de la tabla son de plataforma/core y no cambian el relay.
- Para añadir una integración, se agrega una entrada al JSON y se actualiza esta
  tabla; no se editan condicionales por `game_id` en el Servidor.

## Leyenda

| Símbolo | Significado |
|---|---|
| 🟢 | Implementado |
| 🟡 | Implementado pero experimental o pendiente de validación |
| 🔴 | No implementado en esa integración, aunque la función tenga sentido en esa plataforma |
| ❌ | No compatible / sin camino de datos para esa función |

## Definiciones usadas

- **Táctil:** `touch_x`/`touch_y`/`touch_pressed` del `input_report` aplicados a
  la pantalla táctil o al puntero del host.
- **Transmisión de vídeo:** envío de la pantalla del juego desde el host al
  teléfono. La app envía siempre `video_config` con `w`/`h` = `0/0` (resolución
  nativa, CR-205) y no tiene selector de resolución. El adaptador publica el
  contenido en su tamaño nativo y lo encuadra con su relación de aspecto,
  centrado con barras negras, sin deformarlo (CR-179).
- **Sonido de gamepad:** audio del GamePad/Segunda pantalla por `game_audio_*`,
  no el volumen local del teléfono.
- **NFC:** lectura Amiibo del teléfono (`amiibo_tag`) y tag virtual en el host.
- **Micrófono:** envío bajo demanda del teléfono al juego (`mic_request`/`mic_chunk`); en RetroArch entra por `retro_microphone_interface_t`. **El core debe implementar esa interfaz**: `melonDS DS` la usa; DeSmuME/DeSmuME 2015 solo generan ruido interno/aleatorio y no leen un micrófono físico, así que no piden la interfaz y el teléfono no puede alimentarlos. En melonDS DS hay que poner `Core Options → Audio → Microphone Input Mode = Microphone` y `Microphone Button Mode = Always` (o mantener pulsado el botón «Microphone»), porque con el valor por defecto `Hold` el core no pide captura hasta que se pulsa ese botón.
- **Cámara:** envío bajo demanda del teléfono al juego (`camera_request`/`camera_frame`). Hoy solo Cemu la pide, desde su HLE `camera`. En RetroArch **ningún core de DS o 3DS la pide**, así que el teléfono no tiene a quién entregarla. La cámara de DS solo existe en la **DSi** (dos lentes: exterior e interior); la DS y la DS Lite no llevan ninguna.
- **Gyro:** `motion` del `input_report` aplicado al mando virtual (Cemu, Eden Duo) o entregado al core por la interfaz de sensores de libretro (`RETRO_ENVIRONMENT_GET_SENSOR_INTERFACE`, CR-197). El core pide la interfaz, habilita acelerómetro y giroscopio con `set_sensor_state` y después lee con `get_sensor_input`. CR-200: con el plugin Twinpad cargado, el host acepta `set_sensor_state` (ENABLE/DISABLE) aunque el driver nativo no tenga sensores, para que el core pida los ejes que entrega el plugin.
- **Teclado:** IME del teléfono sobre el teclado del juego (`keyboard_request` /
  `keyboard_input`).

## Notas de estado

- **Compilación en Windows (CR-223):** el SDK de integración y los adaptadores de Cemu, Dusklight, Eden Duo y RetroArch son multiplataforma en código y configuración: en Windows descubren OpenH264/FFmpeg por vcpkg o `OPENH264_ROOT`/`FFMPEG_ROOT` (o el target FFmpeg del host, como Eden Duo), el plugin de RetroArch produce `twinpad.dll` con el pegamento activado en `Makefile.win`/`Makefile.msvc` y el puente NFC usa `MoveFileExA`. Los workflows de Windows de Cemu y Dusklight clonan el `client-sdk` e instalan OpenH264/FFmpeg con vcpkg. En el banco del agente no hay MSVC/vcpkg/ninja: la compilación C++/CMake de los adaptadores queda pendiente de CI; el workspace Rust sí pasa `cargo check`/`cargo test` en Windows.

- **Prueba Wii U (2026-12-14):** Cemu con *Nintendo Land* (EUR, `00050000-10102100`, `.wux`) y el teléfono conectado: el juego arranca, el GamePad se publica a ~40 fps (`frame_queued` ≈ 200 por ventana de 5 s), el teléfono muestra la pantalla del juego con los controles y la inercia llega a Cemu. Sin audio: este PC no tiene dispositivo de sonido, así que el sonido de gamepad no se pudo probar.
- **Táctil:** Cemu, Dusklight y RetroArch DS están en verde; Eden Duo,
  RetroArch Wii U y RetroArch 3DS en amarillo. En 3DS el recorte y el puntero
  ya están implementados, pero el core `citra_libretro` trae
  `citra_touch_touchscreen = "disabled"` por defecto: hay que copiar
  `integrations/retroarch/twinpad/core-options/Citra/Citra.opt` a
  `config/Citra/Citra.opt` (`citra_touch_touchscreen = "enabled"` y
  `citra_mouse_touchscreen = "disabled"`, CR-231). Falta validar el toque en
  pantalla con el teléfono real.
- **Cemu NFC** sigue en amarillo: el canal y el tag virtual están implementados,
  pero TEST-0223 y la prueba real de montaje/desmontaje en `nn::nfp` siguen
  pendientes. Ver [`traceability.md`](../testing/traceability.md).
- **RetroArch 3DS NFC** queda en amarillo (CR-200): el manifiesto admite
  `amiibo_tag`, Android abre el lector NFC también para `retroarch` y el plugin
  escribe el puente local de 540 B (`TWINPAD_NFC_FILE` o
  `$XDG_RUNTIME_DIR/twinpad-nfc.bin`). El core Azahar de fábrica no tiene
  interfaz NFC: el montaje en el juego necesita el core parcheado con
  `integrations/retroarch/twinpad/patches/azahar-nfc.patch` (TEST-0307); la
  prueba con un Amiibo físico y un juego que busque NFC sigue pendiente.
- **RetroArch DS/DSi cámara** sigue en rojo por el core, no por Twinpad: `melonDS DS` sí tiene modo DSi (y desde v1.4.0 «Console Mode = Auto» usa DSi para los juegos que lo piden), pero todavía no integra la cámara DSi. Su README lo deja escrito: «DSi Camera Support: Standalone melonDS supports emulating the DSi's cameras. Support in melonDS DS is planned, but has not yet been integrated», y la tabla de funciones del core marca `Camera ✕`. El melonDS de escritorio sí la emula con la cámara del PC o con una imagen fija. Cuando el core pida `RETRO_ENVIRONMENT_GET_CAMERA_INTERFACE`, el plugin de RetroArch puede pedir la cámara del teléfono igual que hoy pide el micrófono.
- **RetroArch DS gyro** queda en amarillo: el host ya lo entrega al core por la
  interfaz de sensores (`get_sensor_input`, acelerómetro en g y giroscopio en
  rad/s; CR-197) y `melonDS DS` declara soporte de sensores, pero no se probó con
  un juego que use el giro. Necesita el ajuste `Input → Sensors` activo en
  RetroArch. **RetroArch 3DS gyro** también queda en amarillo (CR-200): en vivo
  con Azahar y *Super Mario 3D Land* el core pidió la interfaz y el plugin dejó
  `[Twinpad] sensor interface in use (port 0).`; falta probar el movimiento real
  desde el teléfono con un juego que use el giro.
- **RetroArch Wii U:** el host es el core **Cemu** para libretro (`cemu_libretro`,
  port aparte del Cemu de escritorio). Probado el 2026-12-21 con el core
  `2.6-411-gb487cb70` y *Nintendo Land* USA (`.wux`): el juego carga
  (`Game loaded successfully - Nintendo Land`), el plugin carga con layout
  Twinpad y publica `phone frame on (1920x1080)`. El core no pide cámara,
  micrófono ni el teclado del juego. Con `cemu_gamepad_motion = "enabled"` pide
  `GET_SENSOR_INTERFACE` y avisa `GamePad Motion: unavailable (sensor interface
  yes, accelerometer no, gyroscope no)`: CR-218 retiró el override de sensores
  del host y el DualSense virtual no se lee como sensor libretro en este PC, así
  que el giro sigue sin verificar (amarillo). Tampoco se probó con teléfono
  conectado, ni el toque, ni el reparto de dos pantallas: el core entrega un
  solo cuadro 16:9 y el plugin lo publica completo (no hay recorte de GamePad
  en ese caso).
- **Prueba RetroArch 3DS (2026-12-15):** *Super Mario 3D Land* (EUR,
  `0004000000053F00`) con RetroArch del repo, plugin Twinpad y core Azahar: el
  log confirma `plugin loaded; Screen Layout=3; Twinpad=1`, `phone frame on
  (900x1080)`, `sensor interface in use (port 0)`, `microphone interface
  exposed to core`, `microphone open rate=48000`, `state=1` y `first read=128
  samples`. No se observó la pantalla del teléfono ni se movió el teléfono: la
  recepción real de vídeo, el toque y el giro desde el teléfono no están
  verificados en banco físico.
- **Prueba RetroArch 3DS con core Citra (2026-12-21, CR-231):** el core
  `azahar_libretro` nightly cae tras `GET_SENSOR_INTERFACE`; con
  `citra_libretro.dll` y *Super Mario 3D Land* el juego carga, el plugin deja
  `layout on`, `PC view 400x240 of 400x480` y `phone frame on (400x480)`. El
  táctil del core Citra estaba desactivado por defecto (`citra_touch_touchscreen
  = "disabled"`); con `config/Citra/Citra.opt` (`enabled` para el táctil,
  `disabled` para el ratón) el core ya lee `RETRO_DEVICE_POINTER`, pero no había
  teléfono físico conectado para confirmar el toque en pantalla.
- **Prueba RetroArch Wii U con core Cemu (2026-12-21, CR-231):** core
  `2.6-411-gb487cb70` y *Nintendo Land* USA (`.wux`): `Game loaded successfully
  - Nintendo Land`, `phone frame on (1920x1080)`; con
  `cemu_gamepad_motion = "enabled"`, el core registra `GET_SENSOR_INTERFACE` y
  `GamePad Motion: unavailable (sensor interface yes, accelerometer no,
  gyroscope no)`. No se conectó teléfono en esta prueba; el audio del core no
  se evaluó.
- **Dusklight gyro** está en rojo porque acepta y valida `motion` en el
  `input_report`, pero no lo aplica a ningún mando.
- **Táctil y mando virtual:** con una integración seleccionada que declara `input_consumption` (Eden Duo, Dusklight), su Plugin aplica el toque a la pantalla táctil y el DualSense virtual queda en neutro. Sin integración seleccionada o con una que no declara la capability (Cemu), el touchpad del DualSense virtual refleja el toque y el click de `extra_2` (CR-210). RetroArch declara `touch_consumption` (CR-218): solo captura el táctil mientras su ventana está en primer plano (el menú abierto con foco sigue capturando; si el overlay de Steam quita el foco, el táctil vuelve a ser cursor); botones, sticks, gatillos, `Home`, `extra_2` e inercia van por el DualSense virtual, que debe estar activo para que el juego reciba esos controles. Sin foco, el touchpad del DualSense virtual refleja también el toque.
- **RetroArch DS y 3DS** comparten host y plugin; el micrófono está implementado por la interfaz de libretro (cola drop-old y resampling a la tasa del core). Probado en vivo el 2026-12-10 con melonDS DS + Servidor + teléfono: `microphone open rate=47605` → `state=1` → `first read=1536 samples`. RetroArch DS queda en verde; RetroArch 3DS sigue en amarillo (experimental). Las diferencias de estado
  vienen de la plataforma/core, no de dos adaptadores distintos.
- En RetroArch DS, el táctil depende de la opción del core
  (`desmume_pointer_type=touch`, `melonds_touch_mode=Touch`); por eso queda en
  amarillo.
- CR-200 añade `TEST-0305` (geometría 3DS), `TEST-0306` (prueba viva de
  RetroArch + Azahar), `TEST-0307` (puente NFC) y `TEST-0308` (lector NFC
  Android); `TEST-0280` valida el manifiesto embebido con `amiibo_tag` y
  `TEST-0281` valida que el registro aplique sus rutas.
- **Layout automático en RetroArch (CR-201):** `Settings > Video > Game Screens >
  Screen Layout` con la opción `Twinpad` es global y aparece también con cores
  de 3DS como Azahar. Con el plugin cargado, el host selecciona `Twinpad` al
  conectar Twinpad y vuelve a `Vertical` (valor por defecto) al desconectarse;
  en vivo con Azahar se observó `Screen Layout auto -> Vertical (default)` /
  `auto -> Twinpad` y `phone frame on (900x1080)` (TEST-0309).
- **Layout Twinpad con render GPU en RetroArch 3DS (CR-202):** con Azahar y
  *Super Mario 3D Land* el PC usa una vista de 400×240 sobre el cuadro de
  400×480 (solo la pantalla superior) y el host lee el FBO completo del core
  (400×480, con la pantalla superior arriba y la inferior abajo) para que el
  plugin recorte la pantalla inferior del teléfono. La lectura se confirmó en
  vivo (TEST-0310); no se capturó la ventana del PC ni la pantalla del
  teléfono en banco físico.
- **Métricas avanzadas en RetroArch (CR-217):** el plugin emite
  `video_stage_stats` con la etapa `pixel_convert` de su conversión/recorte
  RGBA y la geometría E/S del frame publicado cada ≤1 s, con ventana de 5 s
  (SPEC-002 R26/R26a); `events` viaja vacío. El HUD avanzado del teléfono
  muestra así las etapas y `HW`/`E`/`S` con RetroArch; `Audio: —` sigue siendo
  lo esperado porque el manifiesto de RetroArch no declara `gamepad_audio`.
  Verificado con TEST-0318 y en vivo el 2026-12-15 con RetroArch y el
  teléfono: el HUD mostró `pix 181 µs (394 µs)` y
  `HW: sí · E: 320×240 · S: 320×240`.
- **Segundo layout de DS en RetroArch (CR-208):** con `Screen Layout = Twinpad`,
  el segundo layout de melonDS DS (`Left/Right`, cuadro 512×192) invierte el
  reparto: el PC muestra la mitad derecha (pantalla inferior) y el teléfono la
  mitad izquierda (pantalla superior); el toque del teléfono sigue apuntando a
  la pantalla táctil. Verificado con TEST-0311 (host build, 2026-12-15); no se
  probó en vivo con melonDS DS ni en el teléfono.

## Referencias

- [`SPEC-002`](../specs/SPEC-002-android-pairing-ui.md): resolución, escalado
  local y ajustes del drawer.
- [`SPEC-003`](../specs/SPEC-003-video-stream.md): `video_config` y stream.
- [`SPEC-006`](../specs/SPEC-006-plugin-sdk-detection.md): hosts, capabilities e
  inputs.
- [melonDS DS — README](https://github.com/JesseTG/melonds-ds): funciones
  ausentes del core, entre ellas la cámara DSi.
- [melonDS DS — docs de Libretro](https://docs.libretro.com/library/melonds_ds):
  tabla de funciones del core (`Camera ✕`) y modo DSi.
- [`DES-004`](../design/DES-004-cemu-adapter.md): adaptador Cemu.
- [`README de Dusklight`](../../integrations/dusklight/src/dusk/twinpad/README.md):
  límites y estado del adaptador.
- [`README de Eden Duo`](../../integrations/eden-duo/src/twinpad/README.md):
  enganches y estado del adaptador.
- [`README de RetroArch`](../../integrations/retroarch/twinpad/README.md):
  layout, táctil y límites de la primera versión.
