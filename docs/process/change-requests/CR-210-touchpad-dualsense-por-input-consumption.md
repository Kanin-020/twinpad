# Change Request (CR) — CR-210 — Twinpad

| | |
|---|---|
| ID | CR-210 |
| Title | Touchpad del DualSense virtual según `input_consumption` |
| Type | `Defect fix` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «El touch de mando virtual no está funcionando, la idea es: cuando hay un juego con plugin que detecta touch se deshabilita el pad y la pantalla funciona como el táctil directo, cuando no hay entonces el touch sí se detecta como el pad del ds5») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-004, `docs/integrations/compatibility.md` |
| Sections | SPEC-004 §8.4 |
| Current version → new version | SPEC-004 1.27.0 → 1.28.0 |

## 2. Requested change

**Current:**

```text
Con cualquier integración seleccionada no publica el touchpad del
DualSense virtual: ni el punto de contacto ni el click de extra_2. Con
input_consumption el mando queda en neutro; con una integración que no
la anuncia (Cemu) el espejo se mantiene sin touchpad.
```

**Proposed / Applied:**

```text
El touchpad del DualSense virtual sigue el mismo criterio que el espejo
del reporte: con una integración seleccionada cuyo Plugin anuncia
input_consumption el mando queda en neutro (toque directo al Plugin);
con una integración que no la anuncia (Cemu) o sin integración
seleccionada, el espejo se mantiene completo, incluido el touchpad
(punto de contacto y click de extra_2).
```

## 3. Motivation

El owner reporta que el touch del mando virtual no funciona. El Servidor
descartaba el touchpad para cualquier integración seleccionada (CR-176),
aunque Cemu dejó de anunciar `input_consumption` (CR-187) y depende del
touchpad del DualSense virtual cuando usa un VPAD DualSense/SDL. La regla
correcta ya existe para el resto del reporte: espejo completo si el
Plugin no consume inputs; neutro si los consume.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | no | La Signature y el wire no cambian | none |
| SPEC-004 | yes | §8.4: touchpad por `input_consumption` | update a 1.28.0 |
| SPEC-006 | no | `input_consumption` ya está definida | none |
| DES-004 | no | Sin cambio de componentes | none |
| Tests | yes | TEST-0287 actualizado; TEST-0288 sigue cubriendo la capability | update |
| Code | yes | `server/src/main.rs`, `server/src/virtual_pad.rs` | applied |
| compatibility | yes | Nota de táctil y mando virtual | updated |
| Wire | no | Sin campos nuevos | none |

## 5. Options considered

1. **Usar `input_consumption` para el touchpad (elegida).** Una sola regla para todo el reporte; conserva el toque directo en RetroArch/Eden Duo/Dusklight y restaura el touchpad en Cemu.
2. Mantener el touchpad deshabilitado para cualquier integración — es el fallo reportado.
3. No hacer nada — Cemu con DualSense virtual sigue sin touchpad.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el owner describe exactamente las dos ramas de `input_consumption`: Plugin que aplica el toque → mando virtual en neutro y pantalla táctil directa; sin Plugin que consuma → toque como touchpad del DS5.
- **Rollout:** misma release; sin cambio de wire.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.28.0)
- [x] Dependent documents updated (compatibilidad)
- [x] Tests added/updated (TEST-0287)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: touchpad del DualSense virtual según `input_consumption`; TEST-0287 actualizado |
