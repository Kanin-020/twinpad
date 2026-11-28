# Change Request (CR) — CR-146 — Twinpad

| | |
|---|---|
| ID | CR-146 |
| Title | El canal BT queda en control e inputs: se retira el túnel de medios; vídeo y audio solo por LAN; HUD con transporte por flujo; mando virtual activo por defecto |
| Type | `Behavior change` / `Scope change` |
| Status | `Approved` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-013` (Deprecated), `SPEC-012`, `SPEC-003`, `SPEC-005`, `SPEC-002`, `SPEC-004`, `SPEC-010`, `specs/_index.md`, `change-requests/_index.md`, `testing/traceability.md` |
| Sections | SPEC-013 completo · SPEC-012 §2/R7 · SPEC-003 §4.1 · SPEC-005 §7 · SPEC-002 R25 + R26 · SPEC-004 §8.4 · SPEC-010 W10 |
| Current version → new version | SPEC-013 `1.0.2 → 1.1.0` (Deprecated) · SPEC-012 `1.2.0 → 1.3.0` · SPEC-003 `1.19.0 → 1.20.0` · SPEC-005 `1.4.0 → 1.5.0` · SPEC-002 `1.16.0 → 1.17.0` · SPEC-004 `1.23.0 → 1.24.0` · SPEC-010 `0.6.0 → 0.7.0` |

## 2. Requested change

**Current:**

```text
SPEC-013: el canal BT transporta el canal media TCP de SPEC-003 dentro de
frames binarios 0x01 (túnel de medios); perfil BT 640×360 / 800 kbps.
SPEC-012 R7: «El vídeo de la Segunda pantalla viaja por el túnel de medios de
SPEC-013 (frames 0x01) cuando la ruta media es BT».
SPEC-005 §7: el Servidor emite audio_start/chunk al socket de sesión en cuanto
hay fuente PCM y juego seleccionado, sea cual sea el transporte.
SPEC-002 R25: «Transporte» = Auto/Bluetooth/LAN; el modo elegido decide la ruta
de inputs y (con SPEC-013) también la de vídeo.
SPEC-004 §8.4 / SPEC-010 W10: el mando virtual arranca apagado salvo
`TWINPAD_VIRTUAL_PAD=dualsense` o preferencia guardada `on`.
```

**Proposed:**

```text
SPEC-013: DEPRECATED (superseded por este CR). No existe túnel de medios por BT;
el frame binario 0x01 de SPEC-012 §3 ya no transporta medios y se descarta como
tipo desconocido.
SPEC-012 R7: «El canal BT transporta control, inputs, rumble, estado del mando
virtual y métricas. El vídeo y el audio de la Segunda pantalla NO viajan por el
canal: exigen sesión LAN (SPEC-003/SPEC-005).»
SPEC-005 §7: el Servidor emite audio solo a sesiones con `media_route=lan`; con
`media_route=bt` no emite `audio_start` ni `audio_chunk` (ni bytes ni base64).
SPEC-002 R25: «Transporte» decide la ruta de inputs y de la sesión; el vídeo y
el audio salen siempre por LAN. Bluetooth = solo control e inputs.
SPEC-002 R26 (nuevo): la línea de detalles de «Métricas avanzadas» declara el
transporte de CADA flujo: `Vídeo: LAN·UDP|LAN·TCP|— · Audio: LAN|— ·
Inputs: BT|LAN|—`; `HW`, `E` (entrada al encoder, pre-escala) y `S` (salida del
stream) mantienen su significado y solo se muestran con dato.
SPEC-004 §8.4 / SPEC-010 W10: el mando virtual arranca ACTIVADO por defecto
si `/dev/uhid` es escribible; `TWINPAD_VIRTUAL_PAD=0|off|none` y la preferencia
guardada `off` lo desactivan.
```

## 3. Motivation

El banco de RF-3 midió el techo real del enlace clásico (`EDR`, dongle
`0bda:b00c`): **~1,4 Mbps sostenidos** para todo el tráfico multiplexado. El
vídeo a 640×360 ya ocupa ~1,3 Mbps de ese total (medido en el HUD:
`31 fps render · 33 fps recibidos · 1.3 Mbps`), así que no queda margen para
calidad ni para picos de IDR, y el audio base64 compite por el mismo aire. El
owner decide (2026-11-28) dejar BT para lo que sí es fiable sobre SPP —control e
inputs— y llevar vídeo y audio siempre por LAN. En la misma conversación pide
que el HUD diga qué viaja por qué, revisar los marcadores `HW`/`E`/`S`, y que el
mando virtual del servidor venga habilitado por defecto.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-005 | no | sigue prometiendo vídeo/audio en sesión; la ruta LAN los entrega | none |
| SPEC-013 | yes | pasa a Deprecated; su contrato deja de aplicarse | update (1.1.0) |
| SPEC-012 | yes | §2/R7: el canal vuelve a ser solo control/inputs; `0x01` se descarta | update (1.3.0) |
| SPEC-003 | yes | §4.1 recupera el rango 1 000–30 000 de `bitrate_kbps` | update (1.20.0) |
| SPEC-001 | no | `media_route` viaja como mensaje de sesión en el wire de SPEC-003 §4.1, donde la app ya envía `video_config`; el Handshake no cambia | none |
| SPEC-005 | yes | §7: audio solo con `media_route=lan` | update (1.5.0) |
| SPEC-002 | yes | R25 (Bluetooth solo inputs) y R26 (transporte por flujo en el HUD) | update (1.17.0) |
| SPEC-004 / SPEC-010 | yes | mando virtual activo por defecto | update |
| ARCH | note | el canal BT deja de transportar medios | note in CR |
| TEST | yes | TEST-0247…0252 quedan sin objeto; TEST-0253… nuevos | update |
| Code | yes | servidor (`bt_channel`, `main`, audio), app (`BtSessionBridge`, `PairingMediaSession`, `BtVideoProfile`, HUD) | este CR |
| Integrations | no | el Plugin publica medios por SPEC-003 sin cambios | none |

## 5. Options considered

1. **BT solo control/inputs + `media_route` explícito** (elegido): el servidor
   sabe por sesión si debe emitir audio, sin inferir por dirección IP ni romper
   el transcript del handshake.
2. Supresión del audio en la app: ahorra código en el servidor, pero los bytes
   siguen cruzando el enlace (~0,1 Mbps de los 1,4 disponibles).
3. Inferir BT por `peer.is_loopback()`: funciona hoy, pero convierte un detalle
   de implementación del puente en contrato y rompe clientes locales legítimos.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el enlace clásico no da para medios; se retira el túnel
  (SPEC-013) y se deja el audio bajo una señal explícita (`media_route`), que
  además evita emitir audio a sesiones sin vídeo. El HUD gana una línea que
  atribuye cada flujo a su transporte, y el mando virtual nace encendido porque
  es lo que el owner usa en el banco.
- **Rollout:** misma release. Sin túnel, una sesión BT muestra la Segunda
  pantalla como no disponible (vídeo no disponible) y conserva control e
  inputs; la ruta LAN no cambia.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged: aplicado en el árbol de trabajo y con los gates en verde; sin commit (la sesión no lo pidió)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Opened |
| 1.0.0 | 2026-11-28 | Owner + Buffy (agente) | Approved: BT solo inputs, medios siempre LAN, HUD por flujo, mando virtual on por defecto |
| 1.1.0 | 2026-11-28 | Buffy (agente) | Ejecutado: SPEC-013 `Deprecated`; SPEC-012/003/005/002/004/010 actualizadas; túnel retirado del servidor y de la app; `media_route` declarado por sesión con supresión de audio; HUD con `Vídeo·Audio·Inputs` + `HW`/`E`/`S`; mando virtual activo por defecto; TEST-0247/0248 revisados, 0249–0252 superseded y 0253–0257 nuevos |
