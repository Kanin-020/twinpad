# ADR-011 — Canal de datos RFCOMM por Bluetooth: control y medios como ruta alternativa

> **What this is:** the immutable record of one significant architectural decision: the context, the options, the choice and its consequences.
> **What it is NOT:** detailed design (see `design/`). An Accepted ADR is not edited to change the decision — a new ADR supersedes it.

| | |
|---|---|
| ID | ADR-011 |
| Title | Canal de datos RFCOMM por Bluetooth: control y medios como ruta alternativa |
| Version | 1.0.0 |
| Status | `Accepted` |
| Date | 2026-11-27 |
| Deciders | Owner del proyecto (usuario, chat de sesión) |
| Motivated by | CR-143 |
| Affects | ADR-002 §4, ADR-009 §4, ARCH §1/§6, `hid` y app Android, Servidor Linux (BlueZ), SPEC-001/SPEC-003 (contrato de canal y QR a especificar) |

## 1. Context

ADR-002 fija «WiFi LAN para los streams de video/audio y Bluetooth para el canal
HID» y ADR-009 §4 cierra con «Video y audio: nunca viajan por BT». El owner pidió
(2026-11-27, chat de sesión) que la app pueda jugar **una sesión completa sin
Wi-Fi**: video, audio, control y Pairing sobre el vínculo Bluetooth que el
teléfono ya usa para el HID, sin depender de la LAN ni del router. Decisiones que
fijó en la misma conversación:

- El primer vínculo se hace **emparejando en el SO + QR** de Twinpad.
- Se **conserva el HID directo** para los juegos que leen el gamepad del sistema.
- Los medios pueden viajar por BT y la calidad de video se **adapta sola** cuando
  falta caudal.

El HID clásico no puede transportar video/audio: es un canal de reportes con
descriptor fijo. Hace falta un canal de datos propio sobre el mismo vínculo
Bluetooth, y con él revisar la restricción de ADR-002/ADR-009.

## 2. Problem

¿Por qué canal viajan el control que necesita el Servidor y los medios de la
Segunda pantalla cuando no hay Wi-Fi, y bajo qué condiciones, sin romper el
contrato de Pairing ni duplicar el gamepad en los juegos?

## 3. Options considered

### Option A — RFCOMM (perfil SPP) sobre BR/EDR con framing propio

- **Pros:** disponible en Android (`BluetoothSocket`/`BluetoothServerSocket`) y
  en Linux vía BlueZ sin driver; el emparejamiento del SO autentica el enlace; un
  solo vínculo BT sirve HID + datos; multiplexable con un framing propio
  (control/media/keepalive).
- **Cons:** caudal real de BR/EDR ~1–2 Mbps: no alcanza 1080p; suma competencia
  al mismo enlace que el HID; hay que implementar framing, backpressure y
  reconexión en ambos extremos.

### Option B — L2CAP CoC (connection-oriented channel)

- **Pros:** más caudal y control de MTU que RFCOMM; sin semántica de puerto serie.
- **Cons:** la API pública de Android para CoC es limitada y el soporte por
  fabricante es irregular (misma clase de riesgo que CTX-A2); BlueZ exige perfil
  propio y el emparejamiento no basta para abrir el canal. Complejidad alta para
  el primer paso.

### Option C — BLE GATT (notificaciones/writes)

- **Pros:** bajo consumo, API estable en ambos extremos.
- **Cons:** throughput y latencia insuficientes para video; MTU pequeño exige
  troceo agresivo; no es un transporte de medios viable.

### Option D — Mantener LAN-only (status quo, ADR-002/ADR-009)

- **Pros:** cero superficie nueva; los medios ya funcionan a 1080p en LAN.
- **Cons:** incumple la petición del owner: sin Wi-Fi no hay sesión completa
  (solo gamepad HID), y el modo «Bluetooth» del selector de transporte no tiene
  medios que ofrecer.

## 4. Decision

Se añade un **canal de datos RFCOMM (perfil SPP) sobre el mismo vínculo Bluetooth
clásico**, publicado por el Servidor Linux con BlueZ y abierto por la app Android
tras el emparejamiento del sistema, para transportar **control y medios** cuando
la sesión no va por LAN. **LAN sigue siendo la ruta preferida de medios cuando
existe**; el canal RFCOMM es la ruta alternativa (y la única en modo sin Wi-Fi).

- **Qué viaja por el canal:** Handshake/Pairing de SPEC-001, `input_report` que
  el Servidor debe consumir (Plugin Cemu, mando virtual, SDK), estado y rumble
  del Servidor, y los medios de la Segunda pantalla (video y audio). El **HID
  directo se conserva** como ruta independiente para los juegos que leen el
  gamepad del SO: el canal no lo sustituye.
- **Multiplexado:** un framing propio con tipo de mensaje y longitud delimita
  control, medios y keepalive sobre el mismo socket; el formato exacto (cabecera,
  orden, ventanas de crédito para backpressure) se fija en el contrato de
  implementación **antes** de codificar (CR de la fase, SPEC correspondiente).
- **Primer vínculo:** emparejamiento Bluetooth del sistema + QR de Twinpad. El QR
  deberá llevar los datos del enlace BT (identificador del host y canal de
  servicio); ese cambio de contrato del QR va en su propio CR sobre SPEC-001 y no
  se improvisa aquí.
- **Seguridad:** el emparejamiento autentica el enlace, pero el Handshake, el
  `session_id` y el proof de SPEC-001 se mantienen íntegros sobre el canal; no se
  relaja ninguna regla de autenticación.
- **Calidad adaptativa:** el emisor baja resolución/bitrate por escalones según el
  caudal medido del enlace y nunca supera el bitrate elegido por el usuario. Con
  el caudal de BR/EDR se esperan perfiles bajos (orden de 360p–480p y ~0,5–1 Mbps
  de video, audio comprimido); **no se promete 1080p por BT**.
- **Rutas:** con sesión LAN viva los medios y el control que el Servidor consume
  van por LAN (más caudal); sin LAN, todo va por RFCOMM. El selector
  «Transporte» de SPEC-002 R25 aplica a la ruta del gamepad; la preferencia de
  medios sigue el criterio anterior.
- **Plataforma:** el Servidor Linux es el primero (BlueZ); Windows/Steam Deck
  quedan para su propio paso cuando exista el mismo perfil en su stack.

## 5. Justification

- Es la única opción con API pública estable en Android y Linux a la vez; el
  emparejamiento del SO ya existe y no requiere driver ni instalación extra
  (NFR-004).
- Mantiene el HID directo intacto: los juegos que ya lo consumen no cambian.
- El caudal alcanza para una Segunda pantalla de baja latencia a resolución
  reducida, que es el objetivo del modo sin Wi-Fi; para calidad alta sigue
  estando la LAN.

## 6. Consequences

**Positive:**

- Sesión completa sin Wi-Fi: video, audio, control y Pairing por un solo vínculo
  Bluetooth ya emparejado.
- El modo «Bluetooth» del selector de transporte deja de ser solo gamepad.
- Sin infraestructura nueva: ni router, ni relay, ni driver.

**Negative / trade-offs accepted:**

- Calidad de video limitada por el caudal de BR/EDR; no hay 1080p por BT.
- El canal compite con el HID en el mismo enlace: más latencia y más consumo.
- Superficie nueva en los dos extremos: perfil SPP, framing, backpressure,
  reconexión, medición de caudal y escalones de calidad; pruebas en banco físico.
- El cambio de contrato del QR y del canal exige CRs propios antes de implementar.

**Neutral:**

- La LAN sigue siendo la ruta preferida de medios; el modo BT es alternativa.
- ADR-002 y ADR-009 no se reescriben: quedan anotadas y enmendadas por este ADR.

## 7. Compliance and validation

- Enforcement: revisión de arquitectura; el contrato del canal (framing,
  créditos, escalones de calidad) debe existir en un SPEC antes de implementar.
- Validation: pruebas de banco físico de caudal y latencia (video por RFCOMM con
  HID activo), reconexión tras caída del enlace y verificación de una sola ruta
  por reporte. Sin banco no se declara cumplido.
- Revisit trigger: si el caudal medido no sostiene video utilizable, se replantea
  L2CAP CoC o se limita el canal a control y se retira la promesa de medios por
  BT.

## 8. Related

| Relation | ID |
|---|---|
| Supersedes | ADR-002 §4/§5 en cuanto a «los streams viajan por LAN» como exclusivo; ADR-009 §4 «Video y audio: nunca viajan por BT» |
| Superseded by | - |
| Relates to | ADR-003, ADR-007, SPEC-001, SPEC-003, SPEC-004 §8.3, SPEC-002 R25 |
| Contextualized in | ARCH §1, §6 |
| Changed by CR | CR-143 (planificación); implementación en CRs de fase |

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.0.0 | 2026-11-27 | Owner + Buffy (agente) | Accepted: canal RFCOMM SPP para control y medios sin Wi-Fi, HID directo conservado, LAN preferida, calidad adaptativa; enmienda ADR-002/ADR-009 |
