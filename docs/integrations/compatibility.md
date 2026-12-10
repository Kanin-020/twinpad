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
| Versión | 0.2.1 |
| Estado | Referencia (no normativa) |
| Última actualización | 2026-12-09 |
| Fuente | Código de los adaptadores y documentación vigente del repo |

## Matriz

| Función | Cemu | Dusklight | Eden Duo | RetroArch (DS) | RetroArch (3DS) |
|---|:---:|:---:|:---:|:---:|:---:|
| **Táctil** | 🟢 | 🟢 | 🟡 | 🟡 | 🔴 |
| Cambio de resolución | 🟢 | 🟢 | 🟢 | 🟢 | 🟢 |
| Escalado en pantalla | 🟢 | 🟢 | 🟢 | 🟢 | 🟢 |
| Sonido de gamepad | 🟢 | ❌ | ❌ | ❌ | ❌ |
| NFC | 🟡 | ❌ | 🔴 | ❌ | 🔴 |
| Micrófono | 🟢 | ❌ | ❌ | 🟡 | 🟡 |
| Cámara | 🟢 | ❌ | ❌ | 🔴 | 🔴 |
| Gyro | 🟢 | 🔴 | 🟢 | ❌ | 🔴 |
| Teclado | 🟢 | ❌ | ❌ | ❌ | ❌ |
| **Multigamepad** | 🟡 | 🟡 | 🟡 | 🟡 | 🟡 |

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
- **Cambio de resolución:** opción del drawer que viaja como `video_config`
  (`w`/`h`, con `0/0` = nativa). `w`×`h` es el marco de emisión (presupuesto de
  calidad): el adaptador encuadra el contenido con su relación de aspecto,
  centrado con barras negras, y nunca lo deforma (CR-179).
- **Escalado en pantalla:** modo local `contain`/`expand` del cliente Android;
  es común a todas las integraciones.
- **Sonido de gamepad:** audio del GamePad/Segunda pantalla por `game_audio_*`,
  no el volumen local del teléfono.
- **NFC:** lectura Amiibo del teléfono (`amiibo_tag`) y tag virtual en el host.
- **Micrófono / Cámara:** envío bajo demanda del teléfono al juego; el micrófono reutiliza `mic_request`/`mic_chunk` y en RetroArch entra por `retro_microphone_interface_t`. **El core debe implementar esa interfaz**: `melonDS DS` la usa; DeSmuME/DeSmuME 2015 solo generan ruido interno/aleatorio y no leen un micrófono físico, así que no piden la interfaz y el teléfono no puede alimentarlos. En melonDS DS hay que poner `Core Options → Audio → Microphone Input Mode = Microphone` y `Microphone Button Mode = Always` (o mantener pulsado el botón «Microphone»), porque con el valor por defecto `Hold` el core no pide captura hasta que se pulsa ese botón.
- **Gyro:** `motion` del `input_report` aplicado al mando virtual.
- **Teclado:** IME del teléfono sobre el teclado del juego (`keyboard_request` /
  `keyboard_input`).

## Notas de estado

- **Táctil:** Cemu y Dusklight están en verde; Eden Duo y RetroArch DS en
  amarillo; RetroArch 3DS en rojo.
- **Cemu NFC** sigue en amarillo: el canal y el tag virtual están implementados,
  pero TEST-0223 y la prueba real de montaje/desmontaje en `nn::nfp` siguen
  pendientes. Ver [`traceability.md`](../testing/traceability.md).
- **Dusklight y RetroArch (DS/3DS) gyro** están en rojo porque aceptan y validan
  `motion` en el `input_report`, pero no lo aplican a ningún mando.
- **Táctil y mando virtual:** con cualquier integración seleccionada el toque solo va a la pantalla táctil del juego; el Servidor no publica el touchpad (punto ni click de `extra_2`) en el DualSense virtual para que el SO no lo use como cursor. Sin Plugin seleccionado el touchpad sigue reflejando el toque.
- **RetroArch DS y 3DS** comparten host y plugin; el micrófono está implementado por la interfaz de libretro (cola drop-old y resampling a la tasa del core). Probado en vivo el 2026-12-10 con melonDS DS + Servidor + teléfono: `microphone open rate=47605` → `state=1` → `first read=1536 samples`. Sigue en amarillo (experimental). Las diferencias de estado
  vienen de la plataforma/core, no de dos adaptadores distintos.
- En RetroArch DS, el táctil depende de la opción del core
  (`desmume_pointer_type=touch`, `melonds_touch_mode=Touch`); por eso queda en
  amarillo.
- La tabla no tiene pruebas nuevas de hardware; `TEST-0280` valida el
  manifiesto embebido y `TEST-0281` valida que el registro aplique sus rutas.

## Referencias

- [`SPEC-002`](../specs/SPEC-002-android-pairing-ui.md): resolución, escalado
  local y ajustes del drawer.
- [`SPEC-003`](../specs/SPEC-003-video-stream.md): `video_config` y stream.
- [`SPEC-006`](../specs/SPEC-006-plugin-sdk-detection.md): hosts, capabilities e
  inputs.
- [`DES-004`](../design/DES-004-cemu-adapter.md): adaptador Cemu.
- [`README de Dusklight`](../../integrations/dusklight/src/dusk/twinpad/README.md):
  límites y estado del adaptador.
- [`README de Eden Duo`](../../integrations/eden-duo/src/twinpad/README.md):
  enganches y estado del adaptador.
- [`README de RetroArch`](../../integrations/retroarch/twinpad/README.md):
  layout, táctil y límites de la primera versión.
