# SPEC-012 — Canal de sesión por Bluetooth (SPP/RFCOMM)

> **What this is:** the precise, testable behavior the system must exhibit for one capability. It is the contract that both tests and implementation must satisfy, and the reference an AI agent implements against.
> **What it is NOT:** a description of code structure (see `design/`) or of why the capability exists (see the REQ it implements).

| | |
|---|---|
| ID | SPEC-012 |
| Title | Canal de sesión por Bluetooth clásico (perfil SPP) con el mismo wire de SPEC-001 |
| Version | 1.3.0 |
| Status | `Approved` |
| Owner | Eng lead |
| Implements | REQ-002 (transporte alternativo del Pairing y de la sesión) |
| Realized by | `core::qr` (§4), `server` (publicación SPP y puente de sesión), app Android (`BluetoothSocket`) |
| Verified by | TEST-0240 … TEST-0246 (registrados en `testing/traceability.md`) |
| Last updated | 2026-11-28 |

## 1. Purpose

Fijar cómo el teléfono y el Servidor PC abren y usan un canal de sesión sobre
Bluetooth clásico cuando el usuario elige ese medio, sin cambiar el contrato de
mensajes ni la autenticación de SPEC-001. Implementa la fase RF-2 de ADR-011 /
CR-143 bajo el contrato de CR-144.

## 2. Scope

**Incluye:**

- Publicación del servicio SPP por el Servidor Linux (BlueZ) y su dirección en el QR.
- Apertura del canal por la app y transporte del flujo NDJSON de SPEC-001 §4.2.
- Ciclo de vida, errores y reanudación equivalentes a los de la conexión TCP.

**No incluye:**

- El vídeo y el audio de la Segunda pantalla: exigen sesión LAN (SPEC-003,
  SPEC-005); el canal no los transporta (CR-146).
- Publicación del servicio en Windows o Steam Deck.

## 3. Definitions

- **Canal BT**: conexión RFCOMM (perfil SPP) entre la app y el Servidor PC,
  con el UUID de servicio `7a3f9c1e-2b44-4d0e-9d55-1f0b6a2c0001`.
- **Dirección BT**: dirección MAC del adaptador del Servidor PC, publicada en el
  QR como clave `b` (SPEC-001 §4.1).
- **Frame de control**: una línea NDJSON terminada en `\n`, idéntica a la de
  SPEC-001 §4.2.
- **Frame binario**: unidad reservada a medios, `0x00` + tipo (u8) + longitud
  (u32 big-endian) + payload.

## 4. Inputs / outputs

| Elemento | Tipo | Restricción |
|---|---|---|
| `b` del QR | string | `AA:BB:CC:DD:EE:FF`, hexadecimal en mayúsculas, exactamente 17 caracteres |
| UUID del servicio | string | constante, minúsculas, formato UUID canónico |
| Canal BT | byte stream bidireccional | una conexión = una sesión |
| Frame de control | línea NDJSON UTF-8 | primer byte `{`, último `\n`, ≤ 65 536 bytes |
| Frame binario | bytes | primer byte `0x00`; tipo desconocido → se descarta |

## 5. Requirements

**R1 — Publicación del servicio.** En Linux, el Servidor registra en BlueZ un
perfil SPP con rol `server`, el UUID de §3 y nombre `Twinpad Session`, y acepta
conexiones entrantes de dispositivos emparejados. Si BlueZ no está disponible o
el registro falla, el Servidor arranca igual, registra el motivo y **no publica
`b` en el QR** (BT-1).

**R2 — Dirección en el QR.** El Servidor incluye `b` en el QR cuando R1 tuvo
éxito y el adaptador tiene dirección válida. Sin `b`, la app no ofrece el medio
Bluetooth.

**R3 — Apertura.** Con medio Bluetooth elegido y `b` presente, la app abre el
canal al dispositivo `b` con el UUID de §3 dentro de un timeout de conexión de
5 000 ms y ejecuta el Handshake de SPEC-001 §4.2/§7 sobre él, empezando por
`pair_request`, exactamente como sobre TCP.

**R4 — Wire.** Sobre el canal viajan los mismos mensajes de SPEC-001 §4.2 y el
mismo tráfico de sesión de SPEC-002, uno por línea, en el mismo orden y con las
mismas validaciones. Un frame de control nunca se parte entre dos líneas. Un
frame binario con tipo desconocido se descarta sin cerrar el canal.

**R5 — Ciclo de vida.** Una conexión del canal equivale a una conexión TCP de
sesión: mismos timeouts de handshake (E1 a los 5 000 ms), mismo heartbeat
(SPEC-001 §4.3), misma retención de 60 000 ms y misma reanudación con
`pair_resume` sobre una conexión nueva. La caída del enlace produce el mismo fin
observable que un corte TCP (HB5).

**R6 — Autenticación.** El enlace Bluetooth debe estar emparejado en el SO; el
Handshake de SPEC-001 se ejecuta íntegro sobre el canal y ninguna regla de
autenticación se relaja. El Servidor no entrega tráfico de sesión antes de
`pair_ack`.

**R7 — Alcance de medios.** El canal transporta control, inputs, rumble, estado
del mando virtual y métricas. El vídeo y el audio de la Segunda pantalla NO
viajan por el canal: exigen sesión LAN (SPEC-003, SPEC-005, CR-146). Un frame
binario con tipo `0x01` (el antiguo túnel de medios) se descarta como tipo
desconocido (§R4) y la Segunda pantalla queda no disponible sobre BT sin error
de Pairing.

**R8 — Una sola ruta.** Un `input_report` se envía por el medio elegido, nunca
por ambos. Si el canal BT está caído, la app no duplica el reporte por LAN sin
una nueva sesión.

**R9 — Modo `AUTO` (CR-144 §2.1).** Con el selector en `AUTO` y `b` presente en
el QR, la app intenta primero la LAN; si ese intento falla (E1: sin respuesta a
los 5 000 ms o conexión rechazada) reintenta una sola vez por BT y continúa el
Handshake por el canal. Sin `b`, o con el selector en `LAN`, `AUTO` se comporta
como antes: solo LAN y E1 visible. Con el selector en `BLUETOOTH` no se intenta
LAN nunca. Un fallo del canal BT tras el reintento se reporta como E1 (BT-2).

## 6. Errors

| Code | Situación | Comportamiento esperado |
|---|---|---|
| BT-1 | Sin adaptador, sin BlueZ o registro del perfil fallido | El Servidor arranca; el QR no lleva `b`; la app no ofrece Bluetooth |
| BT-2 | Dispositivo no emparejado, SPP rechazado o sin respuesta | La app termina el intento a los 5 000 ms y muestra E1 (SPEC-002 §9) |
| BT-3 | Enlace caído con sesión viva | Mismo fin observable que HB5: la app muestra el corte y ofrece reintentar |
| BT-4 | `b` malformado en el QR | E5 (SPEC-001 §4.1) |
| BT-5 | Frame binario de tipo desconocido | Se descarta; el canal sigue |

## 7. Acceptance criteria

- [ ] Con Wi-Fi apagado y el PC emparejado, el QR con `b` permite vincular y jugar.
- [ ] El `input_report` enviado por BT llega al Plugin Cemu por el IPC local, sin cambios en el Plugin.
- [ ] El audio de juego y el rumble funcionan por BT.
- [ ] Una caída del enlace BT se comporta como un corte de sesión y admite reintento/reanudación.
- [ ] Sin BlueZ, el Servidor arranca y el QR sigue siendo válido sin `b`.

## 8. Open questions

- Ninguna para RF-2. La calidad de vídeo por BT se fija en el contrato de RF-3.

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
| 0.1.0 | 2026-11-27 | Buffy (agente) | Initial draft (CR-144): canal SPP con el wire de SPEC-001; medios en RF-3 |
| 1.0.0 | 2026-11-27 | Owner + Buffy (agente) | `Approved`; contrato de RF-1 cerrado |
| 1.1.0 | 2026-11-27 | Buffy (agente) | R9: degradación de `AUTO` a BT cuando la LAN no responde (feedback del owner en prueba física); verificada en dispositivo (TEST-0246) |
| 1.3.0 | 2026-11-28 | Owner + Buffy (agente) (CR-146) | §2/R7: el canal vuelve a ser solo control e inputs; el frame `0x01` se descarta y el vídeo/audio exigen LAN |
| 1.2.0 | 2026-11-27 | Buffy (agente) (CR-145) | §2/R7: el vídeo deja de estar fuera de alcance y viaja por el túnel de medios de SPEC-013 |
