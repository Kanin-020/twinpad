# Change Request (CR) — CR-211 — Twinpad

| | |
|---|---|
| ID | CR-211 |
| Title | La distribución aplicada al mando físico se reevalúa en caliente |
| Type | `Defect fix` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «El cambio de distribución no se está aplicando al mando físico en android») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002 |
| Sections | §11 R19 |
| Current version → new version | 1.36.0 → 1.37.0 |

## 2. Requested change

**Current:**

```text
R19: Elegir una distribución se aplica en caliente a la superficie táctil
y al mando físico conectado al teléfono.
```

**Proposed / Applied:**

```text
R19: Elegir una distribución se aplica en caliente a la superficie táctil
y al mando físico conectado al teléfono. El cambio reevalúa también una
tecla física ya sostenida y emite el reporte con el intercambio vigente,
sin esperar a otra pulsación.
```

## 3. Motivation

El owner reporta que el cambio de distribución no se aplica al mando
físico. `PhysicalGamepadAlgo.nintendoFaceDistribution` cambiaba sin
recalcular los botones ya pulsados y `ProfileSurface.setDistribution` no
emitía un reporte nuevo hasta el siguiente evento físico. Además, el
«Olvidar» de una fila inactiva ahora revoca sin depender de que la sesión
esté activa (CR-209), sin cambiar la distribución del mando.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | no | Misma Signature | none |
| SPEC-002 | yes | R19 precisa la reevaluación en caliente | update a 1.37.0 |
| SPEC-004 | no | Sin cambios de Signature | none |
| SPEC-011 | no | El mapeo físico por perfil no cambia | none |
| Tests | yes | TEST-0313 nuevo | add |
| Code | yes | `PhysicalGamepadAlgo`, `ProfileSurface` | applied |
| Wire | no | Sin cambios | none |

## 5. Options considered

1. **Recomputar al cambiar el flag y emitir desde la superficie (elegida).** El cambio se nota aunque una tecla esté sostenida y el reporte sale de inmediato.
2. Esperar a la siguiente pulsación — ya era el comportamiento y no cubre el estado sostenido.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el contrato ya prometía aplicación en caliente; ahora el estado pulsado y el reporte también se actualizan en el instante del cambio.
- **Rollout:** misma release; sin migración ni wire.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.37.0)
- [x] Dependent documents updated (traceability)
- [x] Tests added/updated (TEST-0313)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: la distribución reevalúa el estado físico pulsado y emite el reporte |
