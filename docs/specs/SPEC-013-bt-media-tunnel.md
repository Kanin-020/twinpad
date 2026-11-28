# SPEC-013 — Vídeo de la Segunda pantalla por el canal Bluetooth (RF-3)

> 🔜 DRAFT (capacidad conservada, CR-151) — el vídeo de la Segunda pantalla por Bluetooth **no se descarta**, pero no se implementa hasta medir perfil y cadencia en banco. Mientras este documento no vuelva a `Approved`, el contrato vigente es el de CR-146: el vídeo y el audio exigen sesión LAN y el canal BT lleva solo control e inputs (SPEC-012 R7).

> **What this is:** the precise, testable behavior the system must exhibit for one capability. It is the contract that both tests and implementation must satisfy, and the reference an AI agent implements against.
> **What it is NOT:** a description of code structure (see `design/`) or of why the capability exists (see the REQ it implements).

| | | |
|---|---|---|
| ID | SPEC-013 |
| Title | Vídeo de la Segunda pantalla sobre el canal BT: túnel del canal media TCP y techo de calidad |
| Version | 1.2.0 |
| Status | `Draft` |
| Owner | Eng lead |
| Implements | REQ-005 (Segunda pantalla sin Wi‑Fi) · REQ-002 (transporte alternativo) |
| Realized by | — (capacidad sin implementación vigente: el túnel se retiró en CR-146 y `server::bt_channel` solo publica la dirección de la sesión) |
| Verified by | — (sin tests vigentes; TEST-0247 … TEST-0252 quedaron superseded por CR-146) |
| Last updated | 2026-11-28 |

## 1. Purpose

Fijar cómo el vídeo H.264 de la Segunda pantalla viaja por el canal de sesión
Bluetooth de SPEC-012 cuando no hay LAN, con qué framing y con qué techo de
calidad, sin cambiar el wire de medios de SPEC-003 ni el contrato del Plugin
Cemu. Implementa la fase RF-3 de ADR-011 bajo el contrato de CR-145.

## 2. Scope

**Incluye:**

- Transporte de los bytes del canal media TCP de SPEC-003 §4.2–§4.3 dentro del
  canal BT, con el frame binario reservado en SPEC-012 §3.
- Techo de calidad de vídeo en la ruta BT: 640×360 y 800 kbps.
- Comportamiento cuando el túnel no está disponible.

**No incluye:**

- El canal UDP de SPEC-003 §4.4: no existe ruta UDP sobre BT; la app no emite
  `JOIN` cuando la ruta media es BT.
- Escalones adaptativos por caudal medido (la escalera de SPEC-003 §R10 sigue
  aplicando dentro del túnel con el mismo wire; el techo de §5 es fijo).
- Medios por BT en Windows o Steam Deck.

## 3. Definitions

- **Frame de medios**: frame binario de SPEC-012 §3 (`0x00` + tipo `u8` +
  longitud `u32` big-endian + payload) con tipo `0x01` = **túnel de medios**.
- **Túnel de medios**: pareja de flujos de bytes que transporta, sin
  interpretarlo, el canal media TCP de SPEC-003 §4.2 entre la app y el Servidor.
- **Ruta media BT**: el `Pairing` está `Linked` sobre el canal BT y el túnel de
  medios del puente está operativo.
- **Techo de calidad BT**: `w=640`, `h=360`, `bitrate_kbps=800` (SPEC-003 §4.1).

## 4. Inputs / outputs

| Elemento | Tipo | Restricción |
|---|---|---|
| Frame de medios | bytes | primer byte `0x00`, tipo `0x01`, longitud 1…1 048 576 |
| Payload del túnel | bytes opacos | los del canal media TCP de SPEC-003 §4.2, sin reencuadrar |
| `video_config` en ruta BT | línea NDJSON | `w=640`, `h=360`, `bitrate_kbps=800` |
| Puerto del túnel (app) | TCP de loopback | uno por conexión BT; solo `127.0.0.1` |
| Puerto del túnel (Servidor) | TCP de loopback | `127.0.0.1:8425` (listener media de SPEC-003) |

## 5. Requirements

**R1 — Multiplexado.** El canal BT transporta, en la misma conexión RFCOMM, los
frames de control de SPEC-012 §4 (líneas NDJSON) y los frames de medios de §3.
Un frame de medios nunca se inserta dentro de una línea de control: cada unidad
(línea completa o frame completo) se escribe de forma atómica respecto a la otra.

**R2 — Túnel de medios.** La app abre el canal media TCP de SPEC-003 contra el
puerto de loopback que publica su puente BT; el puente reenvía esos bytes al
Servidor como frames `0x01`, y el Servidor los reenvía a su listener media
`127.0.0.1:8425`. En sentido inverso, cada bloque leído del listener media viaja
como frame `0x01` y el puente lo entrega al cliente media de la app. El
Handshake media (§4.2 de SPEC-003), la derivación de claves y los registros
AES‑256‑GCM viajan intactos: el túnel no descifra, no reencuadra ni reordena.
Cuando el Servidor pierde su extremo del canal media, avisa con un frame `0x01`
de longitud 0; el puente cierra el cliente media local y acepta el siguiente
(BT-9, reconexión de SPEC-003 §6).

**R3 — Una sola ruta media.** Con ruta media BT la app no emite `JOIN` UDP ni
abre el canal UDP de SPEC-003 §4.4: usa solo el cliente TCP de §4.2 a través del
túnel. Con sesión LAN la ruta media es la de SPEC-003 sin cambios (UDP
preferente y TCP de respaldo).

**R4 — Techo de calidad.** En ruta media BT el perfil de vídeo es el techo de §3
(640×360, 800 kbps) y la app envía ese `video_config` en lugar del ajuste del
drawer, tanto al vincular como al renegociar. El ajuste de resolución del drawer
no eleva el perfil en ruta BT; al volver a LAN se usa el ajuste guardado. El
Servidor reenvía el `video_config` sin recortarlo (SPEC-003 §4.1 admite desde
500 kbps); el encoder de los plugins aplica además su propio suelo de
1.000 kbps (SPEC-006), así que el target efectivo del encoder no baja de ahí.

**R5 — Túnel no disponible.** Si el Servidor no puede abrir el listener media
local o la app no tiene puerto de túnel, la sesión de Pairing sigue viva y la
Segunda pantalla muestra el estado de vídeo no disponible sin error de Pairing
(equivalente a SPEC-012 R7).

**R6 — Fin del túnel.** La caída del canal BT, el `stream_stop`, la revocación o
el cierre de la sesión cierran el túnel y el cliente media. Ningún byte de un
túnel cerrado se entrega al decodificador.

**R7 — Frame inválido.** Un frame con tipo desconocido se descarta y el canal
sigue (SPEC-012 BT‑5); una longitud mayor que 1 048 576 bytes o un frame
truncado cierran el canal BT como enlace caído (BT‑3), sin afectar al Pairing
más allá del corte observable.

## 6. Errors

| Code | Situación | Comportamiento esperado |
|---|---|---|
| BT-6 | Sin puerto de túnel o listener media local | vídeo no disponible; Pairing intacto (R5) |
| BT-7 | Frame `0x01` con longitud fuera de rango o truncado | canal BT cerrado (BT-3) |
| BT-8 | Frame de tipo desconocido | se descarta; el canal sigue |
| BT-9 | Túnel cerrado con `stream_start` vigente | el cliente media cierra y aplica la reconexión de SPEC-003 §6 |

## 7. Acceptance criteria

- [ ] Con Wi‑Fi apagado y sesión por BT, la Segunda pantalla presenta vídeo a 640×360 con `bitrate_kbps=800`.
- [ ] El `video_config` enviado en ruta BT es el techo de §3 aunque el drawer tenga 1080p.
- [ ] Con sesión LAN, el vídeo sigue por UDP/TCP de SPEC-003 sin cambios.
- [ ] Sin listener media local, la sesión BT vincula y solo falta el vídeo.
- [ ] La caída del canal BT durante el vídeo se comporta como HB5/BT‑3.

## 8. Open questions

- **Perfil y cadencia de la ruta BT (CR-151):** por fijar con medición. El
  banco de CR-146 midió ~1,4 Mbps multiplexados en el enlace EDR y 640×360 a
  ~31 fps ocupaba ~1,3 Mbps, con el audio compitiendo; el caso que reabre la
  capacidad es contenido poco exigente (menús, 1–10 fps), que es la referencia
  a medir, no una cadencia fijada. RF-4 de ADR-011 decide con esos datos.
- Ninguna otra para RF-3 con el techo de §5; la escalera adaptativa por caudal
  medido (más de un escalón) queda para una revisión posterior de este SPEC.

## 9. Self-check

- [x] Deterministic: two readers cannot reasonably interpret any statement differently.
- [x] All flows, errors and edge cases enumerated — no "etc.", "and so on", "as appropriate".
- [x] Every error and edge case has exact expected behavior.
- [x] Inputs/outputs fully enumerated with types and constraints.
- [x] No implementation detail beyond the boundary contract.
- [x] Every aspect has a TEST row; rows mirrored in traceability.md.
- [x] No contradictions with the implementing REQ.
- [x] No placeholders; Status updated.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-27 | Buffy (agente) | Initial draft (CR-145): túnel del canal media TCP por frames `0x01` y techo 640×360/800 kbps |
| 1.0.0 | 2026-11-27 | Owner + Buffy (agente) | `Approved`: el owner fijó 360p y 800 kbps como techo del vídeo por BT |
| 1.0.1 | 2026-11-27 | Buffy (agente) | R2: frame `0x01` de longitud 0 como aviso de cierre del canal media y reenganche de la reconexión de SPEC-003 §6 (BT-9); verificado en dispositivo (TEST-0252) |
| 1.0.2 | 2026-11-27 | Buffy (agente) | R4: se documenta que el reenvío no recorta el perfil BT y que el suelo de 1.000 kbps lo aplica el encoder de los plugins (SPEC-006) |
| 1.1.0 | 2026-11-28 | Owner + Buffy (agente) | `Deprecated` (CR-146): se retira el túnel de medios; BT solo transporta control e inputs |
| 1.2.0 | 2026-11-28 | Owner + Buffy (agente) | `Draft` (CR-151): el vídeo por BT se conserva como capacidad; perfil y cadencia por medir (§8); el contrato de CR-146 sigue vigente hasta que este SPEC vuelva a `Approved` |
