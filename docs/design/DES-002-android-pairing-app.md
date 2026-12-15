# DES-002 — Realización de la app Android de Pairing (SPEC-002)

> **What this is:** how a SPEC (or a coherent group) is realized within the architecture: components touched, interfaces, data model, algorithms, error handling.
> **What it is NOT:** why an architectural alternative was chosen (see `decisions/`), or the behavior contract itself (the SPEC stays the contract).

| | |
|---|---|
| ID | DES-002 |
| Title | Realización de la app Android de Pairing (SPEC-002) |
| Version | 0.31.0 |
| Status | `Approved` |
| Owner | Eng |
| Realizes | SPEC-002 (full: lógica de vinculación + pantallas; el render de cámara en instrumentación requiere dispositivo — ver §14) |
| Depends on | DES-001, ADR-001 (stack), ADR-002 (transporte), ADR-004 (QR + challenge) |
| Last updated | 2026-12-15 |

## 1. Overview

La lógica de vinculación vive en una máquina de estados pura en Kotlin (`PairingStateMachine`) dentro del módulo `:app`, testeada 100 % en JVM: recibe eventos (escaneo, mensajes wire, permisos, acciones del usuario) y emite comandos declarativos (abrir cámara, conectar TCP, enviar mensaje, mostrar texto). Los efectos (cámara, socket, UI) son adaptadores que obedecen comandos — el núcleo no importa clases de Android ni de red (ENG §5 P11). El Handshake del lado app se re-implementa en Kotlin puro (`KotlinHandshakeClient`) con `javax.crypto.Mac` (HmacSHA256) y HKDF sobre `Mac`, sin JNI: la frontera FFI está reservada a `hid/` y `sdk/` (ENG §2). La UI usa Views XML con dos pantallas (Pairing y cámara) sobre un único `PairingViewModel`; las cadenas de UI son recursos de strings (SPEC-002 R4). La Activity declara landscape habitual fijo y usa immersive mode para ocultar las barras del sistema. El acelerómetro y el giroscopio capturados a `SENSOR_DELAY_GAME` forman el snapshot wire `motion` con timestamp monotónico, remapeado al marco AndroidDSU de referencia landscape, exclusivo de la orientación landscape fija de la app (CR-022, CR-037); el sensor de orientación remapeado a pantalla alimenta solo el monitor local (CR-021). La entrada manual del código de vinculación (SPEC-002 §8.4, CR-060) reutiliza el evento `QrScanned` desde U1 con el mismo parser estricto: un diálogo de la Activity recibe el payload textual que la PC ya imprime junto al QR; la máquina recorta blancos de borde y nunca emite efectos de cámara en esa vía. Las conexiones guardadas (CR-094/CR-097) se listan en tarjetas: la activa ofrece «Desconectar» y las inactivas «Conectar» (reanudar con `pair_resume`, sin QR) y «Olvidar» (CR-134). La tarjeta de la conexión activa lleva un punto verde (`saved_device_status`) mientras la sesión está vigente —U4 o U6—, con independencia de que la transmisión esté en marcha (CR-138). Un enlace pedido con una sesión viva —QR, código o «Conectar» de otra tarjeta— no se ejecuta en ese momento: `core/PendingLink` lo retiene (también en U6), la navegación vuelve a «Sesión actual» con el aviso `pairing_pending_link`, y el enlace se ejecuta al terminar la sesión, por desconexión o por caída (U5 → U1). La reconexión con la PC (U6) es contenido de la vista de sesión: `session_reconnect_container` pinta el loader, «Reconectando con la PC» y «Cancelar» sobre el contenedor del video (que se conserva para no destruir la Surface, CR-127); el panel «Nueva conexión» ya no muestra ese loader ni sus acciones (CR-135). Con una sesión viva, el panel «Nueva conexión» no muestra ningún rótulo de estado de sesión (el antiguo «Vinculado» desapareció en CR-140): solo informa del escaneo en curso o del enlace pendiente. El drawer agrupa los envíos del dispositivo en un solo apartado, «Envío de datos del dispositivo», con micrófono, cámara (+ lente) y NFC (CR-139). La vista de agregar no depende del estado de sesión (CR-136): «Escanear QR» y «Vincular sin cámara» están siempre disponibles y, en U4/U6, el enlace se registra como pendiente; «Cancelar» va anclado al borde inferior del panel para seguir visible con la cámara abierta en landscape.

## 2. Fit with the architecture

- Components touched: `App Twinpad (Android)` (módulo `:app`); la frontera con `Twinpad Core (PC)` sigue siendo el protocolo de sesión (ARCH §3).
- Boundary rules respected: sin JNI fuera de `hid/`/`sdk/` (ENG §2); sin acceso directo del app a la captura del PC; los eventos wire viajan por el transporte del adaptador.
- New components introduced: ninguno a nivel ARCH; módulos internos nuevos dentro de `:app` (`core/`, `wire/`, `ui/`).

## 3. Domain model

```mermaid
erDiagram
  PAIRING_STATE ||--o{ EFFECT : "emite comandos"
  PAIRING_STATE {
    enum uiState "U1..U5 de SPEC-002 §6"
  }
  KotlinHandshakeClient ||--|| PAIRING_STATE : "propulsa U2->U4"
  KotlinHandshakeClient {
    string tokenStr "del QR válido"
    bytes sessionKey "32 B, solo memoria"
    string sessionId "base64url, 16 B"
  }
  HandshakeMessage ||--o{ KotlinHandshakeClient : "codifica/decodifica"
```

- `PairingUiState` (sealed): `Idle(U1)`, `Scanning(U2)`, `Handshaking(U3)`, `Linked(U4)`, `Error(U5, mensaje)`.
- `QrPayload` (Kotlin, espejo de `core::qr`): `serverAddr`, `serverPort`, `token`; parseo estricto de `twinpad://v1#s=&p=&t=` (E5).
- `HandshakeMessage` (sealed, espejo de SPEC-001 §4.2): `PairRequest`, `PairChallenge`, `PairProof`, `PairAck`, `PairError(code, message)`.
- `SessionState`: `sessionId` + `sessionKey` en memoria del proceso (SPEC-002 R6); sin persistencia.
- `GyroMonitorView`: diagnóstico visual de sensor con marco rectangular y tres ejes; consume yaw/pitch/roll de pantalla después del remapeo CR-011.
- `AndroidSettings.showGyroMonitor`: booleano persistido en `SharedPreferences`; false si no existe y modificable desde el drawer.
- `AndroidSettings.nfcSend`: booleano persistido en `SharedPreferences`; false si no existe (CR-137, opt-in) y modificable desde el drawer («Activar envío NFC», bajo la cámara del teléfono). Apagado desactiva el lector NFC y, con un tag montado, envía `amiibo_tag present:false` (CR-126).

## 4. Interfaces

| Interface | Contract | Notes |
|---|---|---|
| `QrParser.parse(raw: String): QrPayload` | gramática de SPEC-001 §4.1; lanza `PairingError.QrInvalid` (E5) | puro, determinista |
| `HandshakeCodec.encode(msg): String` / `.decode(line: String): HandshakeMessage` | NDJSON estricto de SPEC-001 §4.2; desconocido/extra → E4; `pair_ack` lleva `device_name` opcional (1–64 caracteres sin controles) que la máquina expone como `lastDeviceNameOrNull()` (CR-168) | puro |
| `KotlinHandshakeClient` | `start(tokenStr)` → `PairRequest`; `onPairChallenge(nonceS, nonceC)` → `PairProof`; `onPairAck(sid)` → `SessionState` | HKDF+HMAC con primitivas idénticas a `core::crypto` (DES-001 §4) |
| `PairingStateMachine.onEvent(e): List<Effect>` | eventos: `ScanRequested`, `CameraGranted/Denied`, `QrScanned(raw)`, `WireMessage(String?)`, `Cancelled`, `AppBackgrounded`, `Retry` | núcleo de SPEC-002 §6 |
| `Effect` (sealed) | `RequestCamera`, `StartCamera`, `StopCamera`, `Connect(addr, port)`, `Disconnect`, `SendLine(String)`, `ShowMessage(resId)`, `ShowError(resId)` | la UI/capa Android los ejecuta |
| `PairingViewModel` | une máquina + adaptador de red + cámara; expone `StateFlow<PairingUiState>` | único dueño del estado |
| Sensores de movimiento → `input_report` | `TYPE_ACCELEROMETER` + `TYPE_GYROSCOPE` a `SENSOR_DELAY_GAME` → `motion.timestamp_us`, `motion.accel` m/s² y `motion.gyro` rad/s; cada evento publica las muestras más recientes de ambos sensores. Si falta una muestra, omite `motion` hasta que ambas estén disponibles. | Snapshot independiente del monitor local; el timestamp es el máximo timestamp monotónico de sensores, convertido de ns a μs (CR-021); el remapeo al marco AndroidDSU landscape con accel `(y, -z, x)` y gyro `(-y, -z, x)` es fijo y exclusivo de la orientación landscape de la app (CR-022, CR-037). |
| Sensor de orientación → `GyroMonitorView` | `SensorManager.TYPE_ROTATION_VECTOR` → remapeo CR-011 → yaw/pitch/roll de pantalla | Solo diagnóstico local; la vista opt-in dibuja colores yaw verde, pitch rojo, roll azul y no alimenta el wire. |
| `HostMetricsCodec.decode(line): HostMetrics?` | `host_metrics` de SPEC-006 §4: CPU requerida; GPU, fps, temps y par `vramUsedMb`/`vramTotalMb` opcionales (ausentes → `null` = «sin dato»); el par VRAM parcial o incoherente invalida la línea | puro, sin Android; el `HostMetrics` decodificado es el único insumo del panel |
| `WaitingGaugePanel.renderHost(metrics)` | escribe etiquetas GPU · CPU · RAM · VRAM y pinta cada anillo: RAM y VRAM al centro la usada (GB) con arco `usado/total`; CPU/GPU `%`; «—» sin dato | un único dueño del pintado por origen (PC/teléfono) |
| `GaugeView.animateProgressTo(progress)` / `progress` | transición del arco 0..1 en 700 ms con `AccelerateDecelerateInterpolator`; una llamada nueva cancela la anterior; `progress` fija el valor sin animar | `hasValue=false` dibuja el anillo atenuado sin arco; el ajuste del texto al anillo es local |
| `NamedProfileCodec.encode/decode(Document)` | documento `twinpad-profiles-v2` con perfiles nombrados: nombre 1–64 único, alcance global sin juego / de juego con juego, y el perfil validado con SPEC-008 §4; inválido → `ProfileException` | puro; E/S separada en el store |
| `ProfileLibrary.resolve(game)` | precedencia juego → global activo → preset de `profile_map.xml`; `:preset` fuerza la plantilla para ese juego | puro (SPEC-008 R2) |
| `TouchControl.movedTo` / `.resizedTo` / `ProfileDraft.applyDrag` | mover conserva el tamaño y redimensionar el origen; ambos acotan a 0…1 con tamaño mínimo 0.05 | puro (SPEC-008 §4); el editor solo toca la copia |
| `ControlProfileStore` | `library()`, `save(ProfileLibrary)`, `deleteProfile(name)`, `discardLegacyProfilesOnce()` sobre `SharedPreferences` | E/S en `Dispatchers.IO`; un documento corrupto cae al preset |
| `ProfileSurface.beginEditing/applyLibrary/exitEditing` | `S0` no emite y cancela los gestos activos; `onEditingChanged` gobierna la barra; al salir aplica el último perfil persistido | el controlador táctil no se invoca en edición (SPEC-008 R4) |
| `TouchProfileController` | diálogo con la plantilla, perfiles globales y del juego actual, creación con nombre/alcance, eliminación confirmada de perfiles y barra Guardar/Salir del editor | UI Views XML; textos en `strings.xml` (R4); la barra va declarada al final de `fragment_session.xml` para quedar encima de `surface_container` y recibir sus clics |
| `KeyboardOverlayController` (CR-165) | abre el overlay con la demanda o a mano; cada edición envía `keyboard_input update`; «Aceptar» envía `confirm`, «Cancelar» envía `cancel` y la acción Done del IME solo oculta el teclado (`InputMethodManager.hideSoftInputFromWindow`) sin emitir línea; tocar el campo vuelve a mostrar el IME | el texto del panel y la apertura sobreviven al Done; el cierre con `on=false` del Plugin sigue gobernando el overlay |
| `SavedDevicesRenderer` (CR-166, CR-168) | pinta cada conexión guardada como tarjeta con nombre visible (`SavedLink.name`, relleno por la app con el `device_name` del `pair_ack`, o la etiqueta local «Servidor Twinpad» si no hay nombre) y la dirección en la línea inferior | `SavedLink.name` se guarda al vincular y se refresca al reanudar desde `PairingStateMachine.lastDeviceNameOrNull()`; la etiqueta local es solo respaldo y la IP permanece siempre visible (R32) |
| `DeviceSendGate` (CR-165) | decide si un interruptor de envío puede quedar encendido (`decide(requested, available)`) y `AndroidDeviceHardware` consulta `PackageManager` (`FEATURE_NFC`, `FEATURE_MICROPHONE`, `FEATURE_CAMERA_ANY`) | puro + adaptador de sistema; el drawer muestra el toast del dispositivo ausente y devuelve el interruptor a apagado sin persistir el encendido (R31) |
| `MetricsSliderController.setStreaming(streaming, sliderEnabled)` / `sheetTarget(current, streaming, sliderEnabled, linked): SheetMode?` | modos `WAITING` (monitor a pantalla completa), `SHEET` (hoja sobre el vídeo) y `HIDDEN`; con la sesión viva y sin cuadros se conserva el modo vigente y la pérdida de sesión desde `SHEET` devuelve `null` = esperar el margen de 2 500 ms | `sheetTarget` es puro (SPEC-002 R28, TEST-0265); el controlador recibe `sessionAlive: () -> Boolean` en el constructor y el retardo se programa con `View.postDelayed`, cancelándose si la sesión vuelve |
| `GaugeView` brillo de carga (CR-086 v2) | `ValueAnimator` infinito (0..1, lineal, vuelta de 1800 ms) mueve la fase; `chargingHighlightSpan(fase, arcoLleno)` (función pura) recorta la ventana de 36° al arco lleno y `onDraw` dibuja el tramo con un trazo blanco al 35 % | arranca solo con `hasValue` y `isShown`; se detiene en `onDetachedFromWindow` y al ocultarse; sin dato no hay brillo |

## 5. Data model and persistence

| Store | Schema | Migrations | Retention |
|---|---|---|---|
| SessionState | toda la sesión vive en memoria del proceso (SPEC-002 R6) | — | proceso vivo |
| Preferencias locales | `showGyroMonitor: Boolean`, default false | ninguna | hasta que el usuario lo cambie; guardado en `SharedPreferences` |
| Perfiles táctiles (CR-157) | `twinpad_touch_profiles` (`SharedPreferences`, clave `profiles_v2`): documento `twinpad-profiles-v2` con `profiles[{name, scope, game, controls[]}]`, `activeGlobal` y `selectedByGame[game] = nombre | :preset` | documento ausente o inválido → biblioteca vacía y se aplica el preset; `filesDir/profiles/*.json` legacy se elimina una sola vez (`legacy_profiles_cleared`) y no se migra | hasta que el usuario guarde, elija otro perfil o lo elimine |

## 6. Internal flows

```mermaid
sequenceDiagram
  participant U as Usuario
  participant VM as PairingViewModel
  participant SM as PairingStateMachine
  participant N as TcpPairingClient
  participant S as Servidor PC
  U->>VM: escanear QR
  VM->>SM: ScanRequested
  SM-->>VM: [RequestCamera]
  U->>VM: permiso concedido + QR decodificado
  VM->>SM: QrScanned(raw)
  SM-->>VM: [Connect, SendLine(pair_request)]
  N->>S: pair_request
  S-->>N: pair_challenge
  N->>VM: WireMessage(line)
  VM->>SM: WireMessage
  SM->>SM: KotlinHandshakeClient.onPairChallenge
  SM-->>VM: [SendLine(pair_proof)]
  N->>S: pair_proof
  S-->>N: pair_ack
  N->>VM: WireMessage(line)
  VM->>SM: WireMessage
  SM-->>VM: [ShowMessage(VINCULADO)] → U4
```

- Transaction boundaries: el estado de UI cambia solo en el hilo principal al aplicar `Effect`s.
- Consistency: un intento activo a la vez (SPEC-002 R5); cancelar/fondo emiten `Disconnect`+`StopCamera`.
- CR-038: la cámara frontal (CR-034) solo se enciende con el estado combinado de la sesión — juego «cemu» seleccionado **Y** demanda vigente del mensaje `camera_request` de Cemu. La demanda vive en el `PairingViewModel` (`cameraRequested`) y la Activity la aplica con `combine(selectedGameId, cameraRequested)`, de modo que ambos órdenes de llegada activan/paran el stream; cambiar de juego o cerrar la sesión apaga la cámara y cancela la demanda.

## 7. Concurrency

| Concern | Approach |
|---|---|
| Lectura de socket bloqueante | coroutine en `Dispatchers.IO`; el hilo de UI nunca bloquea (ENG §9) |
| Mensaje llegando tras cancelación | el canal de la máquina valida el `attemptId`; mensajes de intentos viejos se descartan |
| Rotación | el `ViewModel` sobrevive; el intento continúa (SPEC-002 §10) |
| App a segundo plano | `onPause` → evento `AppBackgrounded` → aborto limpio (SPEC-002 §8.3) |

## 8. Error handling

| SPEC error | Mechanism (retry / fallback / map to X) |
|---|---|
| E1 | timeout de conexión/respuesta de 5 s en `TcpPairingClient` (coroutine con `withTimeout`); socket cerrado a mitad → E1 |
| E2/E3 | `PairError(code)` del wire → `PairingError.Expired/Rejected` → strings exactas de SPEC-002 §9 |
| E4 | fallo de `HandshakeCodec.decode` o código desconocido (≠E1–E5) → "Respuesta no válida" |
| E5 | fallo de `QrParser.parse` → "QR no válido"; sin conexión |
| PERMISO | `CameraDenied` → "Se necesita la cámara para escanear el QR" |
| SESIÓN | caída del socket en U4 → "Sesión terminada" (máquina en estado Linked) |

Sin errores observables nuevos: la tabla de strings es exactamente la de SPEC-002 §9 en `res/values/strings.xml`.

## 9. Caching

No aplica (sin datos cacheados; la sesión no persiste).

## 10. Algorithms

| Problem | Algorithm | Complexity | Justification |
|---|---|---|---|
| HKDF-SHA256 | extract+expand manual sobre `javax.crypto.Mac` (RFC 5869, 1 bloque) | O(n) | sin dependencias nuevas; vector de prueba compartido con `core` |
| Base64url | `java.util.Base64.getUrlEncoder/Decoder` sin padding | O(n) | estándar JVM |
| Parseo del QR | split determinista sobre la gramática §4.1 | O(n) | payload diminuto |

## 11. Patterns applied

- **MVI ligero (evento → comandos)**: la máquina pura permite TEST-010..014 en JVM sin Robolectric, y separa lógica de Compose.
- **Adaptador de efectos**: `Effect` como única forma de tocar cámara/socket/UI — el núcleo queda testeable y sin I/O (ENG §5 P11).
- **Same-spec parity tests**: los vectores de QR/mensajes/proof se comparten con los tests de `core` para garantizar interoperabilidad (test-strategy §10: sin mockear el protocolo).

## 12. Traceability

| SPEC aspect | Where realized | Test |
|---|---|---|
| §7 flujo completo (U2→U4) | `PairingStateMachine` + `TcpPairingClient` | TEST-010 (JVM: máquina + socket loopback real) |
| §9 E1 (timeout/conexión) | `TcpPairingClient` | TEST-011 (JVM: server que no responde en loopback) |
| §9 E5 + §8.1 PERMISO | `QrParser` + máquina | TEST-012 |
| §9 E2/E3 desde `pair_error` | máquina + codec | TEST-013 |
| §10 edge cases (cancelar, fondo, código desconocido, rotación de mensajes) | máquina | TEST-014 |
| §8.4 entrada manual del código sin cámara (U1 → U3 y E5; trim de borde) (CR-060) | `PairingStateMachine` + diálogo en `PairingActivity` | TEST-0124 |
| §11 R4 strings en recursos | `res/values/strings.xml` | revisión + TEST-013 (afirma resId/texto) |
| SPEC-008 §4/§5/§6/§11 R2–R4/R7 (CR-157): perfiles nombrados globales y por juego, editor de mover/redimensionar sin emitir inputs, precedencia juego → global → preset y limpieza única de perfiles legacy | `surface/NamedControlProfile`, `surface/ProfileEditor`, `surface/ControlProfileStore`, `ui/ProfileSurface`, `ui/TouchProfileController` | TEST-0264 |
| SPEC-008 §11 R8 (CR-159): eliminación confirmada y recálculo de selección tras limpiar referencias | `surface/ProfileEditor` (`withoutProfile`), `surface/ControlProfileStore.deleteProfile`, `ui/TouchProfileController` | TEST-0266 |
| CR-133: vistas de menú independientes (sesión con su estado vacío, panel solo en «Nueva conexión») | `ui/ConnectionTabsController` (`resolveConnectionView`), `activity_pairing.xml`, `strings.xml` | TEST-0232 |
| CR-136: vista de agregar independiente del estado (QR/código en U4/U6 como pendiente) y «Cancelar» visible sobre la cámara | `pairing/PairingViewModel`, `ui/PairingActivity`, `fragment_pairing.xml` | TEST-0235 |
| CR-140: el panel de conexión no rotula el estado «Vinculado» | `ui/PairingActivity` (`renderLinked`), `strings.xml` | sin test (texto de UI) |
| CR-139: apartado único «Envío de datos del dispositivo» (micrófono, cámara y NFC) | `drawer_settings.xml`, `strings.xml` | sin test (mismos ajustes TEST-069) |
| CR-138: punto verde de la conexión activa en la lista de guardados (U4/U6, sin depender del stream) | `ui/ConnectionTabsController` (`activeSavedSessionId`), `ui/SavedDevicesRenderer`, `item_saved_device.xml` | TEST-0236 |
| CR-137: ajuste «Activar envío NFC» bajo la cámara y versión visible 0.12.0 | `AndroidSettingsStore`, `SettingsDrawerController`, `AmiiboNfcController`, `ui/PairingActivity`, `drawer_settings.xml`, `build.gradle.kts` | TEST-069 (extendido) |
| CR-142: sección «Transporte» (Auto/Bluetooth/LAN) en el drawer de ajustes, preferencia `transport_mode` aplicada a la ruta del gamepad y aviso en vivo cuando la opción elegida no tiene canal operativo (`ui/TransportNotice`, estado `transportAvailability` del ViewModel) | `drawer_settings.xml`, `ui/SettingsDrawerController`, `ui/TransportNotice`, `AndroidSettingsStore`, `hid/HandoverPolicy` (`TransportMode`), `pairing/GamepadBtSwitcher`, `pairing/PairingViewModel`, `ui/PairingActivity` | TEST-0237, TEST-0238 |
| CR-160/CR-161: Ajustes de transmisión (Resolución, Transporte, Escalado); Gamepad (Volumen, NFC, Micrófono, Cámara); Controles (Mostrar botones, Distribución, Controles táctiles → Remapear botones táctiles, Controles físicos → Remapear botones físicos); HUD (Mostrar FPS, Mostrar slider de métricas); Debug intacto. Se preservan IDs, preferencias y lógica | `res/layout/drawer_settings.xml`, `res/values/strings.xml`, `ui/PhysicalGamepadController` | TEST-061 |
| CR-205: sin selectores de resolución ni escalado; resolución nativa fija (`w/h=0/0` en `video_config`), encuadre automático con relación de aspecto y mapeo táctil sobre la imagen; se retiran `VideoScaleMode` y las preferencias `stream_width`/`stream_height`/`video_scale_mode` (se ignoran y limpian al guardar) | `ui/AndroidSettingsStore`, `ui/SettingsDrawerController`, `ui/PairingActivity`, `ui/VideoContentRect`, `ui/ProfileSurface`, `ui/ProfileTouchController`, `pairing/PairingViewModel`, `res/layout/drawer_settings.xml`, `res/values*/strings.xml` | TEST-061, TEST-069, TEST-086, TEST-0151, TEST-0152, TEST-0183 |
| CR-212: «Ajustes de transmisión» (Transporte) debajo de HUD y antes de Debug; se preservan IDs, aviso en vivo y persistencia | `res/layout/drawer_settings.xml` | TEST-061 |
| CR-213: slider «Métricas en pantalla» de 4 niveles (`MetricsLevel`: OFF/FPS/TEXT/ADVANCED) con persistencia `metrics_level` y migración desde los interruptores antiguos; métricas en texto en una sola línea delgada superior (`MetricsText.line`, `bg_metrics_line`) | `ui/AndroidSettingsStore`, `ui/SettingsDrawerController`, `ui/PairingActivity`, `ui/SessionHudRenderer`, `ui/MetricsText`, `res/layout/drawer_settings.xml`, `res/layout/fragment_session.xml`, `res/drawable/bg_metrics_line.xml`, `res/values*/strings.xml` | TEST-0303, TEST-0314, TEST-061, TEST-069 |
| CR-214: niveles excluyentes (cada nivel muestra solo su capa), nivel 4 «Métricas avanzadas» siempre visible con «—» si no hay estadísticas de etapa, `formatDetails` acepta `null` y pinta los flujos conocidos, y línea de métricas en texto alineada a la derecha (`gravity=end`) | `ui/AndroidSettingsStore` (`MetricsLevel`), `ui/SessionHudRenderer`, `wire/VideoStageStatsCodec`, `res/layout/fragment_session.xml` | TEST-0315 |
| CR-215: contenedor único `hud_metrics_container` para todas las variantes de métricas del HUD, anclado arriba a ancho completo; solo cambia el hijo visible y todos comparten altura y alineación derecha | `res/layout/fragment_session.xml` | sin test nuevo (layout; comportamiento en TEST-0315) |
| CR-162: el interruptor del HUD se rotula «Mostrar FPS» y las filas de interruptor del drawer usan el ancho del contenido (`match_parent`) para alinear sus controles con el borde derecho; IDs y preferencias intactos | `res/layout/drawer_settings.xml`, `res/values/strings.xml` | TEST-061 |
| CR-163: `PhysicalGamepadController` deja el botón de remapeo físico siempre habilitado y avisa con un toast «No se detectó ningún mando físico» cuando no hay mando conectado | `ui/PhysicalGamepadController`, `res/values/strings.xml` | TEST-061 |
| CR-164: overlay del teclado de la sesión como tarjeta Charcoal con borde Slate Edge y radio 16 dp (`bg_keyboard_panel`), campo Ink Surface con radio 12 dp (`bg_keyboard_field`) y acciones con jerarquía (Cancelar contorno, Aceptar lleno); solo presentación | `res/layout/fragment_session.xml`, `res/drawable/bg_keyboard_panel.xml`, `res/drawable/bg_keyboard_field.xml` | sin test (estilo; comportamiento en TEST-0263) |
| CR-150: el receptor de sesión (Cemu) usa la sesión como ruta —LAN o SPP— y el drawer avisa cuando esa sesión va por LAN con Bluetooth elegido (`ui/TransportNotice` con `btSession`/`sessionReceiver`, `BtSessionBridge.active`) | `ui/TransportNotice`, `pairing/network/BtSessionBridge`, `pairing/PairingViewModel`, `ui/SettingsDrawerController`, `hid/HandoverPolicy` (`sessionReceiver`), `strings.xml` | TEST-0238 (extendido) |
| CR-135: reconexión (U6) en la vista de sesión con `resolveSessionPane`; el panel de vinculación queda sin loader ni acciones de reconexión | `ui/ConnectionTabsController`, `ui/PairingActivity`, `activity_pairing.xml`, `fragment_pairing.xml` | TEST-0234 |
| CR-134: «Conectar»/«Olvidar» en las tarjetas guardadas y enlace pendiente (QR o guardado) con sesión viva; vuelta a «Sesión actual» y ejecución al terminar la sesión | `ui/SavedDevicesRenderer`, `item_saved_device.xml`, `core/PendingLink`, `pairing/PairingViewModel`, `ui/PairingActivity` | TEST-0207, TEST-0233 |
| CR-011: landscape inmersivo y marco gyro | Manifest + `PairingActivity` | TEST-059 (instrumentado en dispositivo Android) |
| CR-016/CR-021: monitor Android opt-in local y captura/serialización de muestras inerciales | `PairingActivity`, `GyroMonitorView`, `ProfileGyroController`, `InputCodec` | TEST-060, TEST-078, TEST-083 |
| §11 R22 (CR-085/CR-086): retícula de cuatro anillos con VRAM, FPS y temps, sin FAN; transición circular | `HostMetricsCodec`, `WaitingGaugePanel`, `GaugeView`, layout `activity_pairing.xml` | TEST-0177 (códec), TEST-0180 (wire core), TEST-0181 (sampler DRM del server), TEST-0182 (brillo de carga) |
| §11 R28 (CR-158): el monitor de espera solo se abre sin conexión, con margen anti-parpadeo | `MetricsSliderController`, `PairingActivity` | TEST-0265 |

## 13. Related decisions

- ADR-001 — Kotlin como lenguaje de la app; JVM 17 toolchain.
- ADR-002 — TCP sobre WiFi LAN en el adaptador de red; sin transporte nuevo.
- ADR-004 — el escaneo consume el QR; sin PIN ni cuentas.

## 14. Open questions

- Ninguna abierta. Diferido explícito: escaneo de cámara con instrumentación en dispositivo (la lógica de decodificación entra como adaptador ML Kit en la iteración de hardware; TEST-010..014 cubren la lógica JVM completa), Motor HID (REQ-003), Segunda pantalla (REQ-004).

## Definition of Done

- [x] Realizes a SPEC explicitly and completely (or states which parts are deferred).
- [x] Respects architecture boundaries; any deviation went through ADR + CR first.
- [x] Every SPEC error has a handling mechanism.
- [x] Concurrency and caching addressed or explicitly marked not applicable.
- [x] Traceability section maps every SPEC aspect to a component and a TEST.
- [x] No copy of the SPEC's behavior; this doc explains structure, not contract.
- [x] No placeholders; Status updated.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.31.0 | 2026-12-15 | Owner + Buffy (agente) (CR-215) | Contenedor único de métricas del HUD en la misma posición. Sin cambio de lógica |
| 0.30.0 | 2026-12-15 | Owner + Buffy (agente) (CR-214) | Niveles excluyentes, nivel 4 avanzado visible con «—» sin datos y métricas en texto alineadas a la derecha. TEST-0315 |
| 0.29.0 | 2026-12-15 | Owner + Buffy (agente) (CR-213) | Slider de 4 niveles para las métricas del HUD, retiro de los tres interruptores, persistencia `metrics_level` con migración y línea única delgada para métricas en texto. TEST-0303/0314/061/069 |
| 0.28.0 | 2026-12-15 | Owner + Buffy (agente) (CR-212) | «Ajustes de transmisión» debajo de HUD en el drawer. TEST-061 |
| 0.27.0 | 2026-12-15 | Owner + Buffy (agente) (CR-205) | Sin opciones de resolución ni escalado: `video_config` siempre nativo (`0/0`), encuadre fijo con relación de aspecto, `VideoContentRect`, y limpieza de preferencias retiradas. TEST-061/069/086/0151/0152/0183 |
| 0.25.0 | 2026-11-29 | Buffy (agente) (CR-166) | Tarjetas de conexiones guardadas con nombre + IP; `savedDeviceLabel` con fallback a la etiqueta del servidor |
| 0.26.0 | 2026-11-29 | Buffy (agente) (CR-168) | `pair_ack.device_name` en el codec y en `PairingStateMachine`; `SavedLinksController.remember` guarda el nombre del PC y la tarjeta lo muestra; TEST-0271/0272 |
| 0.24.0 | 2026-11-29 | Buffy (agente) (CR-165) | La acción Done del IME solo oculta el teclado (sin `confirm`); interruptor de envío sin hardware → toast y apagado (`DeviceSendGate`); TEST-0267/0268 |
| 0.23.0 | 2026-11-29 | Buffy (agente) (CR-164) | Overlay del teclado como tarjeta Charcoal con campo Ink Surface y acciones contorno/relleno; versiones Android y Servidor 0.13.0. Sin cambio de comportamiento |
| 0.22.0 | 2026-11-29 | Buffy (agente) (CR-163) | El botón de remapeo físico sigue disponible sin mando y avisa «No se detectó ningún mando físico» al pulsarlo. TEST-061 |
| 0.21.0 | 2026-11-29 | Buffy (agente) (CR-162) | «Mostrar FPS» como rótulo del interruptor del HUD e interruptores del drawer a todo el ancho para alinear sus controles. TEST-061 |
| 0.20.0 | 2026-11-29 | Buffy (agente) (CR-161) | Orden exacto del drawer: Gamepad antes de Controles, rótulos de remapeo y ajustes según solicitud; conserva IDs y preferencias. TEST-061 |
| 0.19.0 | 2026-11-29 | Buffy (agente) (CR-160) | Drawer ordena Transporte antes de Escalado y separa Controles, Gamepad (volumen incluido), HUD y Debug; conserva IDs y preferencias. TEST-061 |
| 0.1.0 | 2026-10-07 | Twinpad team | Diseño inicial: máquina de estados pura + adaptadores; handshake en Kotlin puro sin JNI |
| 0.2.0 | 2026-10-18 | Product owner + Twinpad team (CR-011) | Documenta orientación landscape fija, modo inmersivo y remapeo gyro de pantalla |
| 0.3.0 | 2026-10-22 | Product owner + Twinpad team (CR-016) | Añade monitor Android opt-in con preferencia persistente y render de orientación/ejes en vivo |
| 0.3.1 | 2026-10-22 | Product owner + Twinpad team (CR-018) | Envía la orientación absoluta mostrada y define colores semánticos compartidos para yaw/pitch/roll |
| 0.3.2 | 2026-10-24 | Product owner + Twinpad team (CR-021) | Separa orientación local del wire y captura ambos sensores como snapshot inercial timestamped |
| 0.3.3 | 2026-10-26 | Product owner + Twinpad team (CR-022) | El snapshot inercial se envía ya en el marco AndroidDSU: accel `(-x, -z, y)`, gyro `(x, -z, y)` |
| 0.3.4 | 2026-10-29 | Product owner + Twinpad team (CR-037) | El marco AndroidDSU pasa a landscape exclusivo de la app: accel `(y, -z, x)`, gyro `(-y, -z, x)` |
| 0.3.5 | 2026-10-29 | Product owner + Twinpad team (CR-038) | La cámara frontal se rige por demanda: `camera_request` de Cemu + juego «cemu» seleccionado canalizados como estado combinado del ViewModel; sin cambio wire de App→Servidor |
| 0.4.0 | 2026-11-01 | Product owner + Twinpad team (CR-060) | Entrada manual del código de vinculación sin cámara: diálogo en `PairingActivity` + `QrScanned` en U1 con trim de borde; misma validación y handshake que el QR, sin efectos de cámara |
| 0.5.0 | 2026-11-01 | Buffy (agente) | CR-056: estado `Reconnecting` (U6) en `PairingStateMachine` — corte de control en Linked entra a U6 y el `PairingViewModel` reintenta `pair_resume` cada 2 s mientras la ventana de retención viva (helper `HandshakeCrypto`/`HandshakeCodec` con `pair_resume`); CR-057: `ServerDiscovery` (NsdManager, `_twinpad._tcp`, timeout 5 s) resuelve `s` antes de cada `Effect.Connect` (U2→U3, reanudación U6 y reconexión media); TEST-0130/0134 |
| 0.6.0 | 2026-11-06 | Buffy (agente) | CR-085/CR-086: `HostMetricsCodec` decodifica el par VRAM opcional; `WaitingGaugePanel` pinta cuatro anillos (GPU · CPU · RAM · VRAM) sin FAN y `GaugeView` transiciona el arco en 700 ms y le añade el brillo de carga continuo (v2); TEST-0177/0180/0181/0182 |
| 0.7.0 | 2026-11-27 | Buffy (agente) | CR-133: la vista de sesión deja de caer en el panel de vinculación sin sesión viva — `resolveConnectionView` decide la vista del menú y «Sesión actual» muestra su estado vacío propio; al perder la sesión se vuelve al panel con error/Reintentar; TEST-0232 |
| 0.8.0 | 2026-11-27 | Buffy (agente) | CR-134: las conexiones guardadas inactivas ofrecen «Conectar» además de «Olvidar»; con sesión viva el enlace pedido (desde la lista o por QR/código) queda pendiente sin interrumpirla, la navegación vuelve a «Sesión actual» y el pendiente se ejecuta al terminar la sesión, también tras una caída; TEST-0207/0233 |
| 0.9.0 | 2026-11-27 | Buffy (agente) | CR-135: el loader de reconexión con la PC deja el panel «Nueva conexión» y se pinta en la vista de sesión (`session_reconnect_container` con Cancelar), que conserva la Surface del video; la navegación trata U6 como sesión viva; TEST-0234 |
| 0.10.0 | 2026-11-27 | Buffy (agente) | CR-136: la vista de agregar mantiene QR y código en cualquier estado (el QR en U4/U6 se guarda como pendiente y la reconexión sigue) y «Cancelar» se ancla abajo, visible sobre la cámara en landscape; TEST-0235 |
| 0.16.0 | 2026-11-29 | Buffy (agente) (CR-157) | Perfiles táctiles nombrados con alcance global o de juego en un documento `twinpad-profiles-v2`; `ProfileSurface` resuelve juego → global → preset del layout y el editor mueve/redimensiona una copia sin emitir inputs (barra Guardar/Salir); los perfiles JSON legacy se eliminan una sola vez sin migrarse; TEST-0264 |
| 0.17.0 | 2026-11-29 | Buffy (agente) (CR-158) | El monitor de espera del slider solo se abre sin conexión: con la sesión viva un `INTERRUPTED` conserva la hoja sobre el vídeo y la pérdida de sesión espera 2 500 ms (`sheetTarget` puro, retardo cancelable); la barra Guardar/Salir del editor queda por encima de la superficie táctil; TEST-0265 |
| 0.18.0 | 2026-11-29 | Buffy (agente) (CR-159) | `TouchProfileController` añade borrado confirmado para perfiles nombrados y vuelve a aplicar el perfil resuelto; `ControlProfileStore.deleteProfile` persiste y limpia selecciones. TEST-0266 |
| 0.18.0 | 2026-11-29 | Buffy (agente) (CR-159) | `TouchProfileController` añade borrado confirmado para perfiles nombrados y vuelve a aplicar el perfil resuelto; `ControlProfileStore.deleteProfile` persiste y limpia selecciones. TEST-0266 |
| 0.15.0 | 2026-11-27 | Buffy (agente) (CR-142) | El drawer gana la sección «Transporte» (Auto/Bluetooth/LAN) con aviso de canal no operativo; el controlador sigue con una sola raíz y el selector alimenta `HandoverPolicy`; TEST-0237/0238 |
| 0.14.0 | 2026-11-27 | Buffy (agente) | CR-140: el panel de conexión deja de mostrar el texto «Vinculado»; se retira `pairing_linked` y quedan solo el aviso de escaneo y el de enlace pendiente |
| 0.13.0 | 2026-11-27 | Buffy (agente) | CR-139: el drawer agrupa micrófono, cámara y NFC bajo «Envío de datos del dispositivo»; se retiran los títulos por dispositivo |
| 0.12.0 | 2026-11-27 | Buffy (agente) | CR-138: la tarjeta de la conexión guardada activa muestra siempre el punto verde (U4 y U6), no solo mientras transmite; `activeSavedSessionId` puro y TEST-0236 |
| 0.11.0 | 2026-11-27 | Buffy (agente) | CR-137: ajuste «Activar envío NFC» en el drawer bajo la cámara (`AndroidSettings.nfcSend`, apagado por defecto, opt-in) que gatea el lector `amiibo_tag` y desmonta el tag al apagarlo; versión visible 0.12.0; TEST-069 extendido |
