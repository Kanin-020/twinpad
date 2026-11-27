# Change Request (CR) — CR-141 — Twinpad

| | | |
|---|---|---|
| ID | CR-141 |
| Title | Android: el canal HID deja de renombrar el adaptador Bluetooth del teléfono |
| Type | `Removal` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-27 |
| Decided | 2026-11-27 |
| Decided by | Owner (petición directa) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-004` |
| Sections | §8.3 (registro HID / arranque del canal) |
| Current version → new version | `1.21.0 → 1.22.0` |

## 2. Requested change

**Current:**

```text
- `BluetoothHidGamepad.start()` guarda el nombre del adaptador y lo cambia a
  «Twinpad» (CR-122), y `stop()` —o el siguiente arranque si la app murió— lo
  devuelve al original.
```

**Proposed (petición del owner):**

```text
- Se elimina el renombrado: la app nunca pone «Twinpad» como nombre Bluetooth
  del teléfono; el nombre del dispositivo permanece el que el usuario tenga.
- `stop()` ya no restaura nada porque no hay nada que restaurar.
- Compatibilidad: si una versión anterior dejó el nombre cambiado y guardó el
  original (cierre sin restaurar), la app lo devuelve **una sola vez** al
  arrancar/parar y borra la marca; en instalaciones nuevas no hace nada.
```

## 3. Motivation

El owner reporta que la app cambia el nombre del dispositivo a «Twinpad» al
conectar y lo renombra al desconectar; ese comportamiento ya no se quiere y el
teléfono debe conservar su nombre habitual.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | no | El canal HID y el descriptor no cambian | none |
| SPEC-004 | yes | §8.3: sin renombrado del adaptador | update 1.22.0 |
| ARCH | no | Sin componentes nuevos | none |
| DES | no | El diseño no dependía del nombre del adaptador | none |
| TEST-0218/TEST-0225 | no | Siguen cubriendo el canal y la ruta BT/LAN | none |
| Code | yes | `hid/BluetoothHidGamepad` | aplicado |
| Data / migrations | parcial | La marca `original_adapter_name` se consume y borra una vez | none |
| Integrations / contracts | no | Sin cambios de wire | none |

## 5. Options considered

1. Quitar todo el código de renombrado, incluida la restauración heredada —
   sencillo, pero deja con el nombre «Twinpad» a quien actualice con la app
   cerrada a la fuerza.
2. Quitar el renombrado y conservar una restauración **única** de la marca
   heredada — **elegida**: cumple «el nombre permanece normal» también en la
   actualización.
3. Mantener el renombrado y solo hacerlo opt-in — descartada: el owner pide
   eliminarlo, no configurarlo.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** petición directa del owner; el nombre del adaptador no forma
  parte del contrato HID (el descriptor y el rol no lo usan).
- **Rollout:** cambio local del módulo `hid/`; sin cambios de protocolo,
  servidor ni Cemu. Steam/el PC verán el nombre normal del teléfono.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.22.0)
- [x] Dependent documents updated (SPEC-004 §8.3 + changelog)
- [x] Tests: no aplica (sin cambio de contrato; el canal sigue cubierto)
- [x] `testing/traceability.md` historial actualizado
- [x] Indexes (`_index.md`) updated
- [x] Code applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-27 | Buffy (agente) | Abierto y aplicado por petición del owner |
