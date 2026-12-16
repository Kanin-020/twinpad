# SPEC-004 — Signature HID y flujo de inputs del Gamepad

| | |
|---|---|
| ID | SPEC-004 |
| Title | Signature HID y flujo de inputs del Gamepad (REQ-003) |
| Version | 1.29.0 |
| Status | `Approved` |
| Owner | Eng lead |
| Implements | REQ-003 (AC-1, AC-2); base para AC-3 (rumble) |
| Realized by | DES-002, DES-004 (CR-005/CR-016/CR-017/CR-018/CR-019/CR-021, Draft) |
| Verified by | TEST-018, TEST-019, TEST-043, TEST-052, TEST-059, TEST-060, TEST-078, TEST-079, TEST-083, TEST-084, TEST-087, TEST-0126, TEST-0127, TEST-0203, TEST-0204, TEST-0205, TEST-0213, TEST-0215, TEST-0218, TEST-0225, TEST-0227, TEST-0228, TEST-0229, TEST-0230, TEST-0287, TEST-0288, TEST-0319, TEST-0320, TEST-0321, TEST-0322 |
| Last updated | 2026-12-16 |

## 1. Purpose

Fija el contrato de la Signature HID (CTA-C5: la composición exacta del gamepad) y el flujo observable de inputs desde la app hasta el juego en la PC: qué elementos existen, cómo viajan y qué garantías de orden/latencia tiene el sistema (NFR-002).

## 2. Definitions

- **Signature HID**: composición fija del Gamepad de v1: 2 joysticks analógicos (X/Y con rango −127…127, centro 0), D-pad de 8 direcciones, 12 botones digitales (A/B/X/Y, L1/R1, L3/R3, Start/Select, 2 extra), triggers analógicos L2/R2 (0…255) y giroscopio de 3 ejes (opcional por dispositivo).
- **Elemento HID**: cada uno de los ítems anteriores, identificado por nombre canónico (`stick_l`, `button_a`, `trigger_r2`, `gyro_pitch`, …).
- **Input report**: la instantánea completa del estado de todos los elementos, enviada por la app cuando algo cambia.
- **Report Map HID Bluetooth (CR-059)**: descriptor HID clásico del gamepad (standes L/R, D-pad hat, 12 botones, triggers L2/R2 analógicos) que la app registra vía HID Device role (ADR-009); SIN touch DRC, giroscopio o rumble (exclusivos de la ruta LAN).
- Ver CTX §8 para Gamepad HID, Input táctil, Input físico.

## 3. Preconditions

- Ruta LAN: sesión establecida (SPEC-001). Ruta Bluetooth: canal HID operativo por Bluetooth (ADR-009).
- El SO de la PC lista el gamepad (REQ-003 AC-1) — condición de borde gestionada por el adaptador HID (LAN: adaptador Cemu; BT: stack HID del SO), no por este contrato.

## 4. Inputs

| Field | Type | Constraints | Required |
|---|---|---|---|
| `type` | string | exactamente `"input_report"` | yes |
| `seq` | integer (uint32) | secuencial creciente por sesión; nunca se repite | yes |
| `stick_lx`, `stick_ly`, `stick_rx`, `stick_ry` | integer (int8) | −127…127; 0 = centro | yes |
| `dpad` | integer (uint8) | 0–7 (dirección) o 8 (neutro) | yes |
| `buttons` | integer (uint16) | máscara de bits de los 12 botones canónicos (bit 0 = `button_a`, … bit 11 = `extra_2`) | yes |
| `trigger_l2`, `trigger_r2` | integer (uint8) | 0–255 | yes |
| `motion` | object | opcional; snapshot inercial descrito abajo; si aparece, ambos vectores y el timestamp son obligatorios; campos adicionales no permitidos | no |
| `motion.timestamp_us` | integer (uint64) | máximo de los timestamps monotónicos de acelerómetro y giroscopio en microsegundos; estrictamente creciente entre snapshots de movimiento que Cemu integra | yes si `motion` está presente |
| `motion.accel` | array de 3 × float32 finitos | aceleración Android en m/s², orden X/Y/Z del sensor; longitud exactamente 3 | yes si `motion` está presente |
| `motion.gyro` | array de 3 × float32 finitos | velocidad angular Android en rad/s, orden X/Y/Z del sensor; longitud exactamente 3 | yes si `motion` está presente |
| `touch_x`, `touch_y` | integer (uint16) | posición normalizada sobre la imagen DRC, 0…65535; al soltar se conserva la última coordenada. La imagen DRC es el frame de emisión, que puede llevar barras (CR-179): el SDK las descuenta y entrega al adaptador la posición sobre la imagen del juego, pegada al borde cuando el dedo cae en una barra (CR-193) | yes |
| `touch_pressed` | boolean | true mientras hay contacto con la imagen DRC | yes |

Canal: sesión LAN autenticada de SPEC-001, NDJSON (ADR-007) y/o el canal Bluetooth HID nativo (CR-059, ADR-009). El Servidor conserva el último `input_report` aceptado por sesión y lo reenvía como snapshot al Plugin seleccionado conforme a SPEC-006; no requiere que exista selección previa para retener el estado. El SDK del Plugin expone polling del snapshot más reciente. El adaptador Cemu aplica el estado recibido directamente al GamePad Wii U emulado. Los inputs del gamepad salen por una sola ruta por reporte (CR-120, §8.3): el canal Bluetooth HID si está operativo; si no, la sesión LAN. El Servidor PC no crea gamepad virtual del sistema operativo salvo el mando opcional de §8.4.

Transporte Bluetooth HID nativo (CR-059, ADR-009): el teléfono expone el gamepad al SO del PC vía HID Device role (BluetoothHidDevice, descriptor del Report Map §2), que Windows lista como gamepad estándar SIN software adicional; los elementos del mando (standes, D-pad, 12 botones, triggers L2/R2) llegan al juego por el HID del sistema.

- **Modo alternativo completo:** sin Wi-Fi el canal BT HID permite jugar (el Servidor PC no participa); touch DRC e inercia NO viajan por BT y la Segunda pantalla/audio no están disponibles (ADR-002: el enlace BT clásico no soporta SPEC-003/SPEC-005).
- **Sin failover LAN (CR-096):** el gamepad no depende de la sesión LAN; con HB5/expiry (CR-055) los reportes siguen por BT HID mientras el canal esté operativo, sin re-pairing.
- Touch DRC, muestras inerciales y rumble siguen siendo únicamente de la ruta LAN/SDK; extender el descriptor HID con ellos exige otro CR. El adaptador Cemu mapea A/B/X/Y, L1/R1, L3/R3 y Start/Select a sus controles homónimos; ignora los dos botones extra; L2/R2 activan ZL/ZR cuando su valor es >0; sticks, D-pad y touch se mapean directamente. Android captura TYPE_ACCELEROMETER y TYPE_GYROSCOPE a SENSOR_DELAY_GAME; cada actualización de sensor produce un reporte con las muestras más recientes de ambos sensores y `timestamp_us` igual al máximo timestamp monotónico de esos eventos, convertido de nanosegundos a microsegundos. `motion` se omite hasta disponer de una muestra válida de ambos sensores; si falta cualquiera de ellos, el estado anterior se invalida y se envía sin `motion`. Cada snapshot enviado contiene muestras finitas y completas. Cemu integra únicamente timestamps estrictamente crecientes; si el intervalo supera 200 ms, no integra esa muestra. Al aplicar el snapshot al VPAD Player 1 de Twinpad, Android envía accel `(y, -z, x)` y gyro `(-y, -z, x)` ya en el marco AndroidDSU de referencia landscape, exclusivo de la orientación landscape fija de la app (CR-022, CR-037); Cemu convierte unidades (gyro ×0.9, accel ×9.8066/100) y alimenta `WiiUMotionHandler` con accel Y/Z negadas y gyro sin cambios, igual que su ruta DSU; su salida fusionada actualiza los datos de movimiento del VPAD. La ruta local de movimiento Cemu permanece activa cuando Twinpad no es el input seleccionado. El monitor Android puede mostrar orientación local del sensor; el monitor Cemu muestra la muestra recibida y el resultado VPAD fusionado. CR-021 supersede la interpretación de orientación absoluta y la ganancia VPAD 0.5× de CR-019.

## 5. Outputs

| Result | Value / shape | Condition |
|---|---|---|
| Input en el juego | el elemento cambiado se refleja en el juego como input del gamepad estándar | cada `input_report` válido |
| Rumble | la app hace vibrar el teléfono con intensidad/duración del evento | el juego dispara rumble (REQ-003 AC-3) |
| Gamepad visible | el SO de la PC lista el gamepad mientras el canal HID BT esté conectado (CR-096) | REQ-003 AC-1, ADR-009 |

## 6. States

Estados del gamepad (lado app):

- `H0 Offline`: sin canal HID operativo; los controles no envían.
- `H1 Ready`: canal operativo; los cambios de la superficie táctil/sensores generan reportes.

| From | Event | To | Side effects |
|---|---|---|---|
| `H0` | canal HID operativo (sesión/emparejamiento listo) | `H1` | se envía un reporte inicial con todos los elementos en reposo |
| `H1` | cambio de cualquier elemento | `H1` | se envía `input_report` con `seq` incrementado |
| `H1` | rumble recibido | `H1` | vibración con intensidad/duración del evento |
| `H1` | canal caído | `H0` | el SO ve el gamepad desconectado; los controles dejan de enviar |

Invariant: dentro de `H1`, dos cambios del mismo elemento siempre producen reportes con `seq` creciente; el último reporte con `seq` mayor define el estado observable del gamepad.

## 7. Main flow

1. El usuario toca un control, acciona un elemento del mando físico conectado al teléfono (CR-028, §8.1) o mueve el dispositivo: la app actualiza el estado del elemento (fusión por elemento cuando intervienen ambos orígenes); si hay acelerómetro y giroscopio, captura el snapshot inercial más reciente con timestamp monotónico.
2. La app compone el `input_report` con la instantánea completa y `seq` = último+1.
3. El reporte viaja por la sesión autenticada LAN al Servidor PC; el Servidor retiene el snapshot más reciente y lo envía por IPC localhost solo al Plugin confirmado para esa sesión, conforme a SPEC-006.
4. Para una sesión con Plugin seleccionado, el Plugin consume el snapshot más reciente mediante el polling de SPEC-006. En paralelo (CR-059, ADR-009), si la ruta LAN no está disponible pero el canal HID existe, el mismo reporte con `seq` en curso sale hacia el SO por Bluetooth (failover o modo sin Wi-Fi); touch e inercia no salen por esa ruta.
5. Si el juego emite rumble, la app vibra (AC-3) — reativo al evento, sin bloquear el envío de inputs (ARCH §8: inputs no bloquean por video/audio).

## 8. Alternative flows

### 8.1 Mando físico conectado al teléfono (CR-028)

- **Trigger:** en `H1` se recibe una tecla o movimiento de un gamepad físico conectado al teléfono (fuentes `SOURCE_GAMEPAD`/`SOURCE_JOYSTICK` de Android).
- **Flow:** `PairingActivity` traduce el evento a la Signature (keycodes canónicos de `android.view.KeyEvent`: A/B/X/Y, L1/R1, L2/R2 como trigger analógico, L3/R3, Start/Select, teclas D-pad y hat AXIS_HAT_X/HAT_Y; sticks X/Y y Z/RZ con zona muerta 0.1; triggers BRAKE/LTRIGGER y GAS/RTRIGGER) y un mapper puro produce los valores de la Signature. El mapper se fusiona con el estado de la superficie táctil por elemento: el elemento accionado físicamente manda (stick ≠ 0 tras la zona muerta, D-pad ≠ neutro, trigger > 0); en reposo manda la superficie táctil; `buttons` es el OR de ambas; touch e inercia viajan siempre desde la superficie. El reporte combinado entra al flujo único de §7 (mismo `seq`).
- **Result:** el elemento del mando físico se refleja en el juego como input del gamepad estándar; keycodes fuera de la Signature no se consumen; sin sesión operativa los eventos se ignoran.

### 8.2 Rumble desde el juego (REQ-003 AC-3)

- **Trigger:** el juego dispara un evento de vibración.
- **Flow:** el evento viaja en sentido PC → app por el canal HID (output report estándar del gamepad).
- **Result:** el teléfono vibra con la intensidad/duración pedida; los inputs siguen fluyendo durante la vibración.

### 8.3 Canal Bluetooth HID como único transporte del gamepad (CR-096; CR-059, ADR-009)

- **Modo mando virtual del Servidor (CR-130):** cuando el Server envía `virtual_pad_state` con `on=true` (SPEC-006 §4), Android detiene el perfil Bluetooth HID local y elige LAN como ruta única mientras la sesión esté Linked. Con `on=false` o al finalizar la sesión, rearma el perfil BT según el ciclo existente; la sesión vuelve a la política normal de esta sección.

- **Trigger:** la app arranca el canal BT HID al abrir si el canal no está
  operativo (CR-122; también rearma al entrar en sesión LAN `Linked`, ante un
  handshake fallido sin Wi-Fi (`Failure`) o al concederse `BLUETOOTH_CONNECT`).
  El rearme nunca recrea el canal: si ya existe se reintenta el registro o el
  enlace pendiente (conectado o registrado, no se toca), porque desregistrar y
  volver a crear el perfil cerraba el enlace HID recién abierto y el registro
  anterior seguía ocupando el rol en el SO.
- **Descubrimiento del host (CR-122):** si el SO rechaza el registro del perfil
  (`registerApp` devuelve false o el registro se pierde) se reintenta con backoff
  de 5 s a 20 s, sin límite de intentos. Si el rechazo llega sin callback y el
  rol lo ocupa un registro huérfano de la propia app (mismo UID, por ejemplo tras
  cerrar el proceso con force-stop, que no lo libera), la app lo libera con
  `unregisterApp` y vuelve a registrar pasados 250 ms; si el rol lo detenta otra
  app, `unregisterApp` falla y se mantiene el backoff. Con el perfil registrado,
  la app intenta conectar con todos los emparejados clásicos en cada ronda,
  empezando por el último host que conectó (recordado entre ejecuciones) y
  omitiendo los equipos `AUDIO_VIDEO` (radio de coche, auriculares) mientras
  quede algún candidato plausible, porque no aceptan HID y cada uno gasta un
  page timeout; si ningún enlace cuaja, la ronda se reintenta con backoff de
  1,5 s a 8 s sin reprogramar el reintento ya pendiente. La app **no cambia el
  nombre Bluetooth del teléfono** (CR-141): conserva el que tenga configurado.
  Solo se deshace, una única vez, el renombrado que pudo dejar una versión
  anterior que se cerró sin restaurarlo.
- **Watchdog de conexión (CR-125):** cada ronda de conexión HID —también la que
  inicia el host— arma una ventana de 10 s. Si vence sin llegar a `CONNECTED`,
  la app aborta los enlaces pendientes con `disconnect()` y reprograma la ronda
  con el backoff de 1,5 s a 8 s, porque `connect()` puede devolver `true` sin
  ningún callback de estado y el canal quedaría sin reintentar hasta reiniciar
  la app. Al conectar, al caer el enlace o al detenerse el canal la ventana se
  cierra y no vence.
- **Preferencia de transporte (CR-142):** el selector del modal de
  configuraciones avanzadas de SPEC-002 R25 ordena los dos canales operativos
  sin cambiar esta política de fondo. `Auto` (default) es exactamente la ruta
  descrita en **Flow**; `Bluetooth` usa el canal BT operativo y cae a LAN con
  sesión Linked cuando no lo está; `LAN` usa la sesión Linked y cae a BT cuando
  no hay sesión. El mando virtual del Servidor (CR-130) mantiene la prioridad y
  solo usa LAN. La preferencia nunca activa una ruta inexistente (H0) ni cambia
  el wire ni la ruta de la vibración.
- **Flow:** cada reporte sale por **una sola** ruta (CR-120). El modo mando virtual de CR-130 tiene prioridad: si está activo y la sesión está Linked, el reporte va por LAN aunque BT hubiera estado listo. Fuera de ese modo, con un receptor que
  **no consume el HID del sistema** —el Plugin Cemu (`game_id` `cemu`) lee el
  `input_report` que viaja por la sesión— y la sesión Linked, la ruta es la
  **sesión**, sea LAN o el canal SPP de Bluetooth (SPEC-012), aunque el canal BT
  HID esté operativo (CR-128/CR-150); sin sesión, el BT HID sigue siendo la ruta. Para el resto de
  receptores, con el canal BT HID operativo el reporte se envía por BT y la sesión
  LAN no recibe `input_report`; si el canal BT no está operativo y la sesión está
  Linked, el reporte completo (botones, sticks, gatillos, D-pad, touch e inercia)
  sale por LAN. Nunca se envían las dos rutas para el mismo reporte: el juego vería
  dos mandos. La vibración va por BT. Sin ninguna ruta operativa, el gamepad está
  en H0 y no envía.
- **Result:** con Cemu los inputs llegan al Plugin por la sesión —LAN o
  Bluetooth, según el medio con el que se vinculó— y el BT HID queda como
  respaldo sin sesión; para el resto, los inputs salen por Bluetooth
  HID y, si no está operativo, por LAN; mientras el canal BT está operativo, touch
  DRC e inercia no llegan al Plugin (no viajan por BT; extender el descriptor exige
  otro CR). La Segunda pantalla, el audio y el micrófono siguen por la LAN cuando
  hay sesión, y quedan indisponibles sin ella (ADR-002), no como error.

### 8.4 Mando virtual del Servidor (opcional, solo Linux; CR-113, CR-114)

- **Trigger:** el Servidor PC arranca con la preferencia guardada del mando
  virtual (SPEC-010 W10); sin preferencia, el mando nace ACTIVADO por defecto
  (CR-146) y solo `TWINPAD_VIRTUAL_PAD=0|off|none` lo desactiva. El kernel debe
  exponer `/dev/uhid` escribible; si no, el Servidor sigue sin mando y el estado
  no cambia. La página local lo enciende y apaga en caliente (SPEC-010 W10).
- **Flow:** por cada `input_report` aceptado del dueño de inputs de la sesión el Servidor
  actualiza un DualSense virtual (report id `0x01`, 64 bytes, repetido a 100 Hz)
  con sticks, D-pad, los 12 botones —`Home` → `PS`, `extra_2` → click del
  touchpad—, triggers y muestras inerciales, **incluido el touchpad** (punto de
  contacto y click de `extra_2`). **Con una integración seleccionada cuyo
  Plugin anuncia `input_consumption` el mando no refleja el `input_report`**:
  ese Plugin ya lo aplica al juego (incluido el toque para la pantalla táctil)
  y espejarlo además en el DualSense duplicaba cada botón en el SO (RetroArch,
  que mapea el mando por posición, veía `button_a` como B). En ese caso el mando
  queda en neutro. Con una integración que no anuncia la capability (Cemu, por
  ejemplo) o sin integración seleccionada, el espejo se mantiene completo,
  incluido el touchpad: el toque del teléfono se detecta como el pad del DS5
  (CR-210, que sustituye el alcance de CR-176). **Con una integración cuyo
  Plugin anuncia `touch_consumption`** (CR-218) el espejo es completo excepto
  el punto de contacto táctil mientras el Plugin captura el táctil
  (`input_capture on=true`): botones —incluidos `Home` → `PS` y `extra_2` →
  click del touchpad—, sticks, gatillos, D-pad e inercia siguen yendo al
  DualSense virtual, que es la vía del juego, del menú de la integración y
  de Steam. El táctil lo consume el Plugin como táctil de la integración y
  no mueve el cursor. Con `input_capture on=false` (ventana de la
  integración sin foco) el Servidor espeja también el punto de contacto y el
  táctil vuelve a actuar como touchpad/cursor del DS5. La captura nace
  desactivada y se borra al desconectar el Plugin. El menú de RetroArch
  abierto con la ventana enfocada sigue contando como primer plano; si el
  overlay de Steam deja la ventana sin foco, la captura se desactiva.
  Responde los feature reports
  `0x05` (calibración), `0x09` (emparejamiento) y `0x20` (firmware) que pide el
  host. Al terminar la sesión deja el mando en neutro.
- **Result:** el SO de la PC lista «Twinpad DualSense» (VID `054C`, PID `0CE6`,
  bus USB) con touchpad, giroscopio, acelerómetro y botón PS; Steam lo reconoce
  como DualSense. Sin la variable, sin `/dev/uhid` o sin permiso sobre él, el
  Servidor opera igual y no hay mando virtual: su ausencia no es un error de
  sesión ni cambia el resto del contrato.
- **Nota (CR-130):** consume los `input_report` de la sesión LAN. Al activarse,
  el Servidor anuncia `virtual_pad_state.on=true`; Android libera su HID Bluetooth
  y enruta los inputs por LAN. Así el SO lista el DualSense virtual del Servidor,
  no el gamepad Bluetooth del teléfono. Al desactivarse o finalizar la sesión,
  Android rearma su HID y aplica la política normal de §8.3.
- **Vibración (CR-131):** el Servidor atiende los output reports USB (report id
  `0x02`, 48 bytes) que el host envía al DualSense virtual. Con
  `valid_flag0 & 0x01` o `valid_flag2 & 0x04` activos reenvía `motor_left` como
  `strong` y `motor_right` como `weak` al dueño de inputs mediante
  `rumble_motors` (SPEC-006 §4); con los tres flags a cero envía `0/0` para
  parar. La vibración no altera los inputs, el reporte de 100 Hz ni la ruta LAN.

## 9. Errors

| Condition | Observable behavior | Error code / message |
|---|---|---|
| Reporte con `seq` menor o igual al último procesado | el reporte se descarta (el estado más reciente manda) | sin mensaje al usuario |
| Reporte con campo fuera de rango (p. ej. stick > 127) | el elemento fuera de rango se clampea al límite; el resto del reporte se aplica | sin mensaje |
| Canal HID cae a mitad de sesión | el gamepad aparece desconectado en la PC; la app muestra el estado de sesión de SPEC-002; los inputs no se envían hasta reconexión | estado de sesión, no error de input |
| Rumble cuando el dispositivo no soporta vibración | se ignora silenciosamente | sin mensaje |

## 10. Edge cases

| Case | Expected behavior |
|---|---|
| Dos cambios del mismo botón en < 1 ms | ambos se capturan; al menos el último genera reporte (coalescing permitido siempre que el estado final viaje con `seq` mayor) |
| Stick en el centro exacto tras movimiento | reporte con valor 0 (no queda "pegado") |
| App en segundo plano | los inputs cesan (SPEC-002 §8.3 cancela el intento; el gamepad se desconecta del SO o deja de enviar) |
| Otro gamepad físico conectado a la PC | conviven: cada gamepad es un dispositivo HID independiente; el juego elige cuál usar |
| Gamepad físico conectado al teléfono (CR-028) | sus elementos se fusionan con la superficie táctil por elemento (§8.1); reposo físico no pisa el valor táctil; `buttons` acumula ambos orígenes |
| Dispositivo sin HID device role (CTX-A2) | la app lo detecta y lo informa; no aparece como gamepad |
| Acelerómetro o giroscopio ausente | el reporte se envía sin `motion`; el VPAD no integra muestras inerciales incompletas |
| Diagnóstico de movimiento Android/Cemu (CR-021) | Android muestra orientación local estimada; Cemu distingue aceleración/velocidad angular recibidas y orientación calculada por fusión VPAD; los diagramas conservan yaw verde, pitch rojo y roll azul |
| CR-016/CR-017/CR-021: diagnóstico visual del movimiento | Android muestra su orientación local estimada; Cemu muestra las muestras inerciales recibidas y el estado fusionado del VPAD. Ambos monitores son opt-in, locales y no alteran el reporte |

## 11. Business rules

- **R1:** la Signature HID es fija en v1; extenderla exige CR (los juegos sin SDK dependen de ella).
- **R2:** el estado observable del gamepad lo define siempre el reporte con `seq` mayor; ningún reporte antiguo puede revertir un cambio.
- **R3:** los inputs tienen prioridad sobre video/audio (ARCH §8): ningún buffer de stream puede retrasar un `input_report` por encima del presupuesto de NFR-002 (p95 ≤ 15 ms).
- **R4:** todo elemento de la superficie táctil de REQ-008 debe mapear a exactamente un Elemento HID de la Signature; un control sin asignar no envía (ver SPEC-008 AC-3).
- **R5:** el rumble nunca bloquea ni retrasa la ruta de inputs.
- **R6 (CR-028):** el mando físico conectado al teléfono es una fuente adicional de los mismos elementos de la Signature, no un segundo gamepad: su estado se fusiona con la superficie táctil por elemento (§8.1) y viaja en el mismo reporte con `seq` único; keycodes fuera de la Signature no se consumen.

## 12. Contracts

| Contract | Canonical source | Notes |
|---|---|---|
| Signature HID (elementos y rangos) | este documento §2/§4 | v1; extensible por CR |
| Transporte de la primera implementación | ADR-007 / SPEC-001 §4.2 | Sesión LAN autenticada; servidor entrega snapshots al Plugin seleccionado mediante SPEC-006 |
| Descriptor HID del objetivo final | DES-005 (por asignar) | Bluetooth HID de ADR-009 (CR-059): Report Map §2; touch/giroscopio/rumble excluidos |
| Retención y entrega al Plugin | SPEC-006 §4/§7 | snapshot más reciente por sesión, polling SDK; estados intermedios coalescibles |

## 13. Examples (Given / When / Then)

```gherkin
Scenario: Botón táctil llega al juego (REQ-003 AC-2)
  Given el gamepad en H1 con todos los elementos en reposo
  When el usuario presiona el botón asignado a button_a
  Then la app envía input_report con bit 0 de buttons = 1 y seq mayor
  And el juego recibe la pulsación de button_a como input del gamepad

Scenario: Rumble del juego (REQ-003 AC-3)
  Given el gamepad en H1 y el juego con rumble activado
  When el juego dispara un evento de vibración fuerte por 300 ms
  Then el teléfono vibra con esa intensidad y duración
  And los inputs siguen enviándose durante la vibración

Scenario: Reporte antiguo no revierte el estado (R2)
  Given procesado un reporte con seq=10 (button_a presionado)
  When llega un reporte con seq=9 (button_a en reposo)
  Then el reporte se descarta y button_a sigue presionado para el juego
```

## 14. Invariants

- `seq` es estrictamente creciente en los reportes aceptados.
- Cada elemento de la Signature existe exactamente una vez en cada reporte.
- El estado del gamepad en la PC siempre coincide con el último reporte aceptado.

## 15. What "complies" means

Una implementación cumple este SPEC si y solo si: respeta la Signature de §2, produce los outputs de §5 en cada condición, reproduce cada error de §9, se comporta como definen los edge cases de §10, mantiene los invariants de §14 y pasa las verificaciones de §16. Lo no definido aquí NO es requerido.

## 16. Verification

| Aspect | Verified by |
|---|---|
| Flujo táctil → juego (AC-2) y orden por `seq` | TEST-018 |
| Campos touch normalizados, roundtrip del snapshot inercial Android→Server | TEST-043, TEST-083 |
| Remapeo de orientación local al marco de pantalla para monitor Android | TEST-059, TEST-060 |
| Integración de muestras inerciales con la fusión VPAD de Cemu y aislamiento de la ruta local | TEST-084 |
| Captura Android, wire de muestras inerciales y monitor local/fusionado (CR-021) | TEST-060, TEST-078, TEST-079, TEST-083, TEST-084 |
| Rumble (AC-3) y edge cases de §10 | TEST-019 |
| Latencia NFR-002 (p95 ≤ 15 ms) | pruebas de performance en banco físico con inyección HID sintética |
| Codec Report Map → bytes HID y clamps de la Signature (CR-059, ADR-009) | TEST-0126 |
| Handover failover/alternativa completa: conmutación de ruta e histórisis de 5 s (CR-059) | TEST-0127 |
| Ruta LAN exclusiva y suspensión/restauración del HID local con el mando virtual del Servidor activo (CR-130) | TEST-0227 |
| Preferencia de transporte Auto/Bluetooth/LAN del modal de ajustes (CR-142) | TEST-0237 |
| Vibración del DualSense virtual: output report `0x02` del host reenviado como `rumble_motors` (CR-131) | TEST-0228, TEST-0229, TEST-0230 |
| Home físico = Guide/PS (`BUTTON_MODE`), L3/R3 con sus keycodes y ruta única por reporte (CR-120) | TEST-0213 |
| Orden de hosts del canal BT HID: el último host conectado se intenta primero (CR-122) | TEST-0215 |
| Snapshot input conservado y sondeable por Plugin | TEST-052 |
| Snapshot de input retenido antes de selección y polling del Plugin | TEST-052 |

## 17. Open questions

- ¿Cobertura real de HID device role por dispositivo Android 12+? (encuesta de dispositivos; CR-059 Paso 2 de banco físico la precisa) — owner: Eng lead — 2026-10-07 — abierta
- ¿Extender el descriptor BT HID con rumble (output report) y giroscopio? — owner: Eng lead — 2026-11-01 — abierta (CR-059 v1 los excluye; exige banco físico).
- ¿El rumble viaja solo por output reports de BT HID o también por la sesión LAN como respaldo? — owner: Eng lead — 2026-10-07 — abierta (se decide en DES-004)
- ¿El transporte de `input_report` en la primera implementación es el canal HID Bluetooth de ADR-003 o la sesión LAN de SPEC-001? — owner: Eng lead — 2026-10-07 — **resuelta por el owner (usuario): la primera implementación usa la sesión LAN persistente de SPEC-001 (mismo canal NDJSON que SPEC-003); la vía Bluetooth HID nativa (ADR-003) es la meta final y entra por iteración/ADR posterior.**

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-10-07 | Eng lead + agent | Draft inicial: Signature HID y flujo de inputs |
| 1.0.0 | 2026-10-07 | Eng lead (owner) | Approved: transporte inicial por sesión LAN de SPEC-001 (ver §17); BT HID nativo queda como meta (ADR-003) |
| 1.2.0 | 2026-10-18 | Product owner + Twinpad team (CR-010) | Retención por sesión del último input y polling SDK para entregarlo al Plugin seleccionado |
| 1.3.0 | 2026-10-18 | Product owner + Twinpad team (CR-011) | Precisa yaw/pitch/roll en el marco de la pantalla; esquema wire sin cambios |
| 1.7.0 | 2026-10-26 | Product owner + Twinpad team (CR-022) | El mapeo de ejes AndroidDSU vive solo en Android; Cemu solo convierte unidades y aplica a accel Y/Z el mismo signo que su ruta DSU |
| 1.4.0 | 2026-10-22 | Product owner + Twinpad team (CR-016) | Añade monitores opt-in de orientación en Android/Cemu y define mapper de orientación al VPAD; sin cambio wire |
| 1.5.0 | 2026-10-22 | Product owner + Twinpad team (CR-017) | Mueve el monitor Cemu a una ventana externa redimensionable; sin cambio wire |
| 1.5.1 | 2026-10-22 | Product owner + Twinpad team (CR-018) | Aclara que Android envía la orientación absoluta mostrada y alinea los colores semánticos de ambos monitores; sin cambio wire |
| 1.5.2 | 2026-10-22 | Product owner + Twinpad team (CR-019) | Reduce a 0.5× el gyro que Cemu aplica al VPAD, sin cambio del valor absoluto wire ni de los monitores |
| 1.6.0 | 2026-10-24 | Product owner + Twinpad team (CR-021) | Sustituye orientación absoluta wire por muestras gyro/acelerómetro con timestamp y fusión nativa WiiUMotionHandler→VPAD; CR-019 queda supersedido |
| 1.8.0 | 2026-10-27 | Product owner + Twinpad team (CR-023) | Bluetooth HID nativo queda diferido; el giroscopio para terceros va por SDK Twinpad (SPEC-006); sin cambio wire |
| 1.9.0 | 2026-10-27 | Product owner + Twinpad team (CR-028) | Mando físico conectado al teléfono: mapper puro (keycodes/sticks/triggers/hat) y fusión por elemento con la superficie táctil; sin cambio wire (§8.1, R6, TEST-087) |
| 1.10.0 | 2026-10-29 | Product owner + Twinpad team (CR-037) | El marco AndroidDSU de referencia pasa a landscape, exclusivo de la orientación landscape fija de la app: accel `(y, -z, x)`, gyro `(-y, -z, x)`; wire y unidades sin cambios |
| 1.23.0 | 2026-11-27 | Buffy (agente) (CR-142) | §8.3: la preferencia de transporte del modal de SPEC-002 R25 ordena los dos canales operativos (Auto = política vigente); mando virtual del Servidor sigue con prioridad; wire sin cambios; TEST-0237 |
| 1.11.0 | 2026-11-01 | Owner + Buffy (agente) (CR-059, ADR-009) | Doble transporte de la Signature: ruta LAN + ruta Bluetooth HID nativa (alternativa completa sin Wi-Fi y failover automático con histórisis de 5 s); touch/giroscopio/rumble exclusivos de LAN; Test Map TEST-0126/0127 |
| 1.12.0 | 2026-11-24 | Owner + Buffy (agente) (CR-111) | §8.3: BT HID primero para inputs, LAN como respaldo; gyro y touch siempre por LAN; vibración por BT |
| 1.13.0 | 2026-11-25 | Owner + Buffy (agente) (CR-113) | §8.4: mando virtual DualSense opcional del Servidor (Linux `/dev/uhid`, opt-in por `TWINPAD_VIRTUAL_PAD`); consume solo los `input_report` de LAN |
| 1.14.0 | 2026-11-25 | Owner + Buffy (agente) (CR-114) | §8.4: el mando se gobierna en caliente desde la página local (SPEC-010 W10) y la preferencia guardada manda sobre `TWINPAD_VIRTUAL_PAD`; sin cambio de reporte |
| 1.16.0 | 2026-11-26 | Buffy (agente) (CR-122) | §8.3: arranque del canal BT HID al abrir y descubrimiento del host — reintento del registro cuando el SO lo rechaza sin callback, último host primero y reintento de enlace sin reprogramarse en cada caída; TEST-0215 |
| 1.17.0 | 2026-11-26 | Buffy (agente) (CR-122) | §8.3: rearme idempotente del canal (no se recrea al concederse el permiso), liberación del registro huérfano de la propia app y omisión de emparejados `AUDIO_VIDEO`; banco físico: app abierta → gamepad en el SO del PC en 0,96 s |
| 1.15.0 | 2026-11-26 | Owner + Buffy (agente) (CR-120) | §4/§8.3: una sola ruta por reporte (BT si está operativo; si no, LAN) para que el juego no vea dos mandos; mientras hay BT, touch e inercia no llegan al Plugin |
| 1.18.0 | 2026-11-26 | Owner + Buffy (agente) (CR-125) | §8.3: watchdog de la ronda de conexión HID — 10 s sin `CONNECTED` aborta los enlaces pendientes y reintenta con el backoff existente; TEST-0218 |
| 1.19.0 | 2026-11-26 | Owner + Buffy (agente) (CR-128) | §8.3/§8.4: con el Plugin Cemu (`game_id` `cemu`) y sesión Linked la ruta del gamepad es LAN (el Plugin no consume el HID del sistema); BT como respaldo sin sesión; TEST-0225 |
| 1.24.0 | 2026-11-28 | Owner + Buffy (agente) (CR-146) | §8.4: el mando virtual nace activado por defecto; `TWINPAD_VIRTUAL_PAD=0\|off\|none` lo desactiva y la preferencia guardada sigue mandando |
| 1.29.0 | 2026-12-16 | Owner + Buffy (agente) (CR-218) | §8.4: con `touch_consumption` el DualSense virtual espeja todo el reporte salvo el punto táctil mientras el Plugin captura en primer plano; sin foco vuelve el touchpad/cursor; TEST-0319/0320/0321/0322 |
| 1.28.0 | 2026-12-15 | Owner + Buffy (agente) (CR-210) | §8.4: el touchpad del DualSense virtual sigue el criterio `input_consumption`: con una integración que consume inputs el mando queda en neutro (toque directo al Plugin); sin ella (Cemu) o sin integración seleccionada el espejo completo incluye punto de contacto y click; TEST-0287 actualizado |
| 1.27.0 | 2026-12-12 | Owner + Buffy (agente) (CR-193) | §4: el táctil sigue normalizado sobre la imagen DRC (frame de emisión de SPEC-003, con barras de CR-179), pero el SDK lo devuelve a la imagen del juego antes de entregarlo al adaptador; wire sin cambios; TEST-0297 |
| 1.26.0 | 2026-12-10 | Owner + Buffy (agente) (CR-177) | §8.4: con una integración seleccionada que declara `input_consumption` el DualSense virtual no espeja el `input_report` (botones/sticks/triggers/inercia quedan en neutro) porque el Plugin ya lo aplica al juego; `generic` y sin selección conservan el espejo; TEST-0288 |
| 1.25.0 | 2026-12-09 | Owner + Buffy (agente) (CR-176) | §8.4: con cualquier integración seleccionada el touchpad del DualSense virtual no recibe punto ni click; el toque solo va a la pantalla táctil del juego; TEST-0287 |
| 1.24.1 | 2026-11-28 | Buffy (agente) (CR-150) | §8.3: la ruta de Cemu es la sesión —LAN o canal SPP de Bluetooth—, no «LAN» como medio; el aviso del drawer queda en SPEC-002 R25; TEST-0238 |
| 1.20.0 | 2026-11-26 | Owner + Buffy (agente) (CR-130) | §8.3/§8.4: el estado del mando virtual suspende el HID BT del teléfono, fuerza inputs por LAN al DualSense y restaura BT al apagarse o terminar la sesión; TEST-0227 |
| 1.21.0 | 2026-11-26 | Owner + Buffy (agente) (CR-131) | §8.4/§16: el Servidor lee el output report `0x02` del DualSense virtual y reenvía `motor_left`/`motor_right` al dueño de inputs como `rumble_motors`; TEST-0228/0229/0230 |
| 1.22.0 | 2026-11-27 | Owner + Buffy (agente) (CR-141) | §8.3: el canal HID deja de renombrar el adaptador Bluetooth a «Twinpad»; el nombre del teléfono permanece el del usuario y solo se deshace una vez el renombrado heredado |
