# Change Request (CR) — CR-197 — Twinpad

| | |
|---|---|
| ID | CR-197 |
| Title | Giroscopio del teléfono en el host de RetroArch por la interfaz de sensores de libretro |
| Type | Behavior change |
| Status | Approved |
| Author | Buffy (agent), a solicitud del Product owner |
| Created | 2026-12-14 |
| Decided | 2026-12-14 |
| Decided by | Product owner (por chat, 2026-12-14: igualar en RetroArch las funciones que ya tiene Cemu — cámara, teclado, NFC y giro) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (host de RetroArch) |
| Current version → new version | SPEC-006 1.49.0 → 1.50.0 |

## 2. Requested change

**Current:**

```text
El host de RetroArch (CR-175) usa el mismo canal primario y el mismo
contrato, sin tocar el wire: se anuncia como `game_id="retroarch"`,
publica la Segunda pantalla como `game_frame` H.264 y aplica cada
`input_report` al puerto `player`−1. Expone a los cores
`retro_microphone_interface_t` a través de
`RETRO_ENVIRONMENT_GET_MICROPHONE_INTERFACE` […]. Sin demanda vigente no
se publica `on` ni se consume la cola; al cerrar o desconectar se publica
`off` y se descarta el PCM pendiente.
```

La inercia del `input_report` se acepta y se valida, pero no se entrega a
ningún mando ni sensor del core.

**Proposed:**

```text
El mismo host (CR-197) expone a los cores `retro_sensor_interface_t` a
través de `RETRO_ENVIRONMENT_GET_SENSOR_INTERFACE`: `get_sensor_input`
responde con la inercia del teléfono del puerto (jugador `port`+1),
convertida a la convención de `RETRO_SENSOR_*` —acelerómetro en g y
giroscopio en rad/s, ejes sin cambio— sin tocar el wire ni añadir
capabilities, y conserva la última muestra cuando un reporte llega sin
`motion`; sin muestra del teléfono el core lee el driver de sensores de
RetroArch, y sin el ajuste `Input → Sensors` activo el core no recibe la
interfaz.
```

## 3. Motivation

El Product owner pidió que RetroArch tenga las funciones que ya tiene Cemu
(cámara, teclado, NFC y giro). De las cuatro, el giro es la única que un
core de libretro puede consumir hoy: melonDS DS declara soporte de
sensores. La cámara, el teclado y el NFC de Cemu no tienen equivalente en
libretro (ver §5).

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | sigue cubriendo inputs del Plugin | none |
| SPEC-004 | no | `motion` ya viaja en el `input_report`, sin cambios | none |
| SPEC-006 | yes | §7 describe la interfaz de sensores del host de RetroArch | bump 1.50.0 |
| Wire | no | mismos mensajes y campos | none |
| `client-sdk` | no | `twinpad_input` ya trae `has_motion`/`accel`/`gyro` | none |
| Plugin `integrations/retroarch/twinpad` | yes | `twinpad_sensor` en `api.h` (ABI 3 → 4), caché por jugador y `sensorValue` | this PR |
| Pegamento de RetroArch | yes | `twinpad_host_sensor` y su llamada en `input_core_get_sensor_state_inst` | this PR |
| TEST-0302 | yes | nueva comprobación de `sensorValue` en `twinpad_core_test` | add row |
| Android | no | ya envía `motion` a cualquier Plugin seleccionado | none |

## 5. Options considered

1. **Interfaz de sensores de libretro (propuesta)** — la vía del contrato existente, sin wire nuevo, y la única de las cuatro funciones que un core puede consumir hoy.
2. Cámara y NFC como en Cemu — bloqueado: ningún core de DS/3DS pide la cámara (`melonDS DS` la tiene «planned») y libretro no tiene interfaz de NFC.
3. Teclado del juego como en Cemu — bloqueado: libretro entrega eventos de teclado, no el texto del form del juego, así que el teléfono no puede sustituir su teclado en pantalla.
4. Do nothing — el giro seguiría en rojo en RetroArch aunque el core lo soporte.

## 6. Decision

- **Outcome:** Approved
- **Rationale:** el owner eligió igualar las funciones de Cemu; el giro es la parte viable ahora y no toca el wire ni el SDK. Cámara, teclado y NFC quedan pendientes por límites de los cores, no de Twinpad.
- **Rollout:** same release

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.50.0)
- [x] Dependent documents updated (índice de CRs, traceability, compatibility)
- [x] Tests added/updated (TEST-0302)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (this PR)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-14 | Buffy (agent) | Opened and approved the same day by chat |
| 0.2.0 | 2026-12-14 | Buffy (agent) | Applied: SPEC-006 1.50.0, `twinpad_sensor` (ABI 4), hook en `input_core_get_sensor_state_inst`, TEST-0302; el plugin y su test compilan; sin prueba en RetroArch ni en hardware |
