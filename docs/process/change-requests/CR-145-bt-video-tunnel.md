# Change Request (CR) — CR-145 — Twinpad

| | |
|---|---|
| ID | CR-145 |
| Title | Fase RF-3: vídeo de la Segunda pantalla por el canal Bluetooth (túnel de medios, techo 360p/800 kbps) |
| Type | `New behavior` / `Scope change` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-27 |
| Decided | 2026-11-27 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-013` (nuevo), `SPEC-012`, `SPEC-003`, `testing/traceability.md` |
| Sections | SPEC-012 §2/R7; SPEC-003 §4.1 (rango de `bitrate_kbps`); SPEC-013 completo |
| Current version → new version | SPEC-012 `1.1.0 → 1.2.0` · SPEC-003 `1.18.0 → 1.19.0` (rango de bitrate) · SPEC-013 nuevo `1.0.0` |

## 2. Requested change

**Current:**

```text
SPEC-012 §2: «No incluye (RF-3): Vídeo de la Segunda pantalla por el canal
(sigue por LAN, SPEC-003). Escalones de calidad por caudal del enlace.»
SPEC-012 §5 R7: el vídeo «siguen por LAN en esta versión».
SPEC-003 §4.1: `bitrate_kbps` con rango 1 000–30 000 kbps.
ADR-011 §4: el framing propio con tipo y longitud delimita control, medios y
keepalive; el contrato se fija antes de codificar.
```

**Proposed:**

```text
SPEC-013 (nuevo): el canal BT transporta los bytes del canal media TCP de
SPEC-003 §4.2 dentro del frame binario ya reservado en SPEC-012 §3
(`0x00 | tipo 0x01 | long | payload`), en la misma conexión RFCOMM y sin
reencuadrar el interior. La app no usa UDP en la ruta BT. El perfil de vídeo
en esa ruta es 640×360 y 800 kbps.
SPEC-003 §4.1: el rango de `bitrate_kbps` pasa a 500–30 000 kbps para admitir
el techo de la ruta BT sin abrir un perfil alternativo.
SPEC-012 §2/R7: el vídeo deja de estar fuera de alcance; se remite a SPEC-013.
```

## 3. Motivation

ADR-011 y el owner (2026-11-27) piden sesión completa sin Wi‑Fi, vídeo incluido.
RF-1/RF-2 ya entregaron el canal y el control (CR-144). RF-3 exige el contrato
del transporte de medios antes de codificar. El owner fijó el techo de calidad
en la misma conversación: **360p y 800 kbps** (2026-11-27).

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002/005 | no | la promesa no cambia; se cumple el AC de Segunda pantalla sin LAN | none |
| SPEC-012 | yes | §2 y R7 remiten a SPEC-013; R4 admite frames `0x01` | update (1.2.0) |
| SPEC-013 | new | contrato del túnel de medios y techo de calidad | add (1.0.0) |
| SPEC-003 | yes | rango de `bitrate_kbps` 500–30 000 (solo amplía) | update (1.7.0) |
| ARCH | note | el canal BT transporta también el túnel media | note in CR |
| ADR-011 | no | este CR ejecuta RF-3 | none |
| ADR-002/009 | no | ya enmendados por ADR-011 | none |
| TEST | yes | TEST-0247 … TEST-0250 | add |
| Code | yes | `server::bt_channel` (demux + proxy media), `BtSessionBridge` (demux/frames), `PairingMediaSession` (ruta BT), `AndroidSettings`/`PairingViewModel` (techo), validación de `bitrate_kbps` en `core` | este CR |
| Integrations | no | el Plugin Cemu sigue hablando SPEC-003; solo cambia el transporte | none |

## 5. Options considered

1. **Túnel del canal media TCP con el tipo `0x01` ya reservado** (elegido):
   reutiliza Handshake media, HKDF/AES‑GCM, orden de AUs, IDR y reconexión de
   SPEC-003 sin duplicar criptografía; el multiplexado es el que ADR-011 exige.
2. Segunda conexión SPP dedicada a medios: más simple de implementar, pero
   multiplica los sockets y contradice el multiplexado que fija ADR-011.
3. Reimplementar el envío de AUs con framing propio y cifrado propio: duplica
   superficie criptográfica y de validación; riesgo alto para el mismo resultado.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el túnel deja el wire de medios intacto (el Plugin y el
  decodificador no cambian), cumple el multiplexado de ADR-011 y permite fijar
  un techo de calidad conservador para el caudal real de BR/EDR.
- **Rollout:** aditivo. Sin túnel disponible, la sesión BT sigue y el vídeo se
  muestra no disponible (BT-6); la ruta LAN no cambia.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any) — RF-3 implementado en servidor y app; el túnel se retiró después con CR-146 y la capacidad BT queda en CR-151 (`Draft`), así que no hay banco físico aplicable a este CR

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-27 | Buffy (agente) | Opened |
| 1.0.0 | 2026-11-27 | Owner + Buffy (agente) | Approved: techo 360p/800 kbps y túnel del canal media TCP por frames `0x01` |
