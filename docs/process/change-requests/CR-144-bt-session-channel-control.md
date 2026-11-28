# Change Request (CR) — CR-144 — Twinpad

| | |
|---|---|
| ID | CR-144 |
| Title | Fase RF-1/RF-2: contrato del canal de sesión por Bluetooth (SPP) para control y dirección BT en el QR |
| Type | `New behavior` / `Scope change` |
| Status | `Approved` |
| Author | Buffy (agente) |
| Created | 2026-11-27 |
| Decided | 2026-11-27 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-001`, `SPEC-012` (nuevo), `ARCH`, `testing/traceability.md` |
| Sections | SPEC-001 §3, §4.1, §4.2 (nota de transporte); SPEC-012 completo |
| Current version → new version | SPEC-001 `1.5.2 → 1.6.0` · SPEC-012 nuevo `1.0.0` · ARCH `1.2.0 → 1.2.1` (nota de transporte) |

## 2. Requested change

**Current:**

```text
SPEC-001 §3: «PC y celular en la misma LAN (CTX-C2, CTX-A1). El Handshake no
se define en este SPEC sobre ningún otro transporte (ADR-002).»
SPEC-001 §4.1: payload `twinpad://v1#s=<server_addr>&p=<server_port>&t=<token>`
con claves exactas `s`, `p`, `t`; clave extra → E5.
ADR-011 §4: el canal RFCOMM transporta Handshake y `input_report`; el QR
deberá llevar los datos del enlace BT «en su propio CR sobre SPEC-001».
```

**Proposed:**

```text
SPEC-001 §4.1: se añade la clave OPCIONAL `b` = dirección MAC del adaptador
Bluetooth del Servidor PC (formato `AA:BB:CC:DD:EE:FF`). Sigue siendo E5
cualquier otra clave extra, clave duplicada o valor fuera de formato. Sin `b`,
el Servidor no publica el canal Bluetooth.
SPEC-001 §3: el Handshake se define sobre LAN (TCP) y sobre el canal de
sesión Bluetooth de SPEC-012; el resto de precondiciones no cambia.
SPEC-012 (nuevo): contrato del canal de sesión por Bluetooth clásico
(perfil SPP publicado por el Servidor Linux con BlueZ), que transporta el
MISMO flujo NDJSON de SPEC-001 §4.2 sobre un byte stream, con un framing
reservado para medios y con el mismo ciclo de vida que la conexión TCP.
```

### 2.1 Adición en la prueba física (2026-11-27, mismo día)

```text
SPEC-012 §5 R9: con el selector en AUTO y `b` en el QR, la app intenta LAN y,
si el intento falla (E1), reintenta UNA vez por BT y sigue el Handshake ahí.
Sin `b` o con LAN elegido, AUTO solo usa LAN. Con BLUETOOTH elegido no se
intenta LAN.
```

Motivo: en la prueba real, `AUTO` con Wi‑Fi apagado solo intentaba LAN y
mostraba «servidor no disponible» aunque el QR publicara `b`; el owner pidió
que el modo automático detecte el medio.

## 3. Motivation

RF-1 de CR-143 exige el contrato del canal antes de codificar. La petición del
owner (2026-11-27, chat): elegir BT o LAN en la app y que por el medio elegido
viajen los mismos datos con el mismo formato, de forma que Cemu siga igual
(el Plugin lee del Servidor, no del transporte). Hoy el modo «Bluetooth» del
selector solo cambia la ruta del gamepad HID: no existe canal de sesión y, sin
Wi-Fi, la app no puede vincular.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001/002 | no | la promesa y los ACs no cambian; se añade un transporte al mismo contrato | none |
| SPEC-001 | yes | §3 alcance de transporte; §4.1 clave opcional `b` | update (1.6.0) |
| SPEC-012 | new | contrato del canal SPP de sesión | add (1.0.0) |
| SPEC-002 | yes (nota) | el selector R25 gana semántica de medio cuando hay `b` | note in CR, SPEC-002 update en RF-3 |
| SPEC-003 | later | vídeo por BT con escalones de calidad | RF-3 |
| ARCH | yes | nuevo componente «canal BT» en el Servidor Linux y en la app | annotate (1.2.1) |
| ADR-011 | no | este CR lo ejecuta; no cambia la decisión | none |
| TEST | yes | TEST-0240 … TEST-0245 | add |
| Code | yes | `core::qr`, `server::qr` + canal BT, `QrParser` y transporte de la app | este CR |
| Integrations / contracts | yes | el canal reutiliza el wire de SPEC-001; no cambia el contrato del Plugin Cemu | none |

## 5. Options considered

1. **SPP con el mismo wire NDJSON de SPEC-001** (elegido): cero cambios en el
   contrato de mensajes, Handshake idéntico, el Plugin no se entera; el framing
   TLV queda reservado para los medios de RF-3.
2. Wire propio con framing binario desde el primer día: obliga a duplicar el
   codec y el Handshake antes de tener medios; más riesgo para el mismo
   resultado.
3. Do nothing: sin Wi-Fi no hay sesión y el selector «Bluetooth» sigue siendo
   decorativo para todo lo que no sea el gamepad HID.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** reutilizar el wire y el Handshake mantiene la autenticación
  intacta y hace que cualquier dato que hoy viaje por el socket de control
  (input, touch, inercia, audio de juego, rumble, métricas) funcione por BT sin
  tocar el Plugin ni Cemu. Los medios de vídeo quedan para RF-3 con su propio
  contrato de calidad, como pidió ADR-011.
- **Rollout:** misma release; el canal es aditivo y best-effort (si BlueZ no
  está, el Servidor arranca igual y la app no ofrece BT).

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-27 | Buffy (agente) | Opened |
| 1.0.0 | 2026-11-27 | Owner + Buffy (agente) | Approved; código de RF-2 (control) en curso |
| 1.0.1 | 2026-11-27 | Buffy (agente) | §2.1: degradación de `AUTO` a BT (SPEC-012 R9) tras la prueba física; la reanudación guarda y reusa el medio BT (TEST-0245) |
