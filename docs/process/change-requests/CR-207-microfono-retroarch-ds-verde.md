# Change Request (CR) — CR-207 — Twinpad

| | |
|---|---|
| ID | CR-207 |
| Title | Tabla de compatibilidad: micrófono en verde para RetroArch DS |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | `2026-12-15` |
| Decided | `2026-12-15` |
| Decided by | Owner (chat: «Marca microfono en verde para DS») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `docs/integrations/compatibility.md` (referencia no normativa) |
| Sections | Matriz, Notas de estado |
| Current version → new version | `0.2.10 → 0.2.11` |

## 2. Requested change

**Current:**

```text
La fila «Micrófono» marca RetroArch (DS) en amarillo (experimental).
```

**Proposed / Applied:**

```text
La fila «Micrófono» marca RetroArch (DS) en verde. RetroArch (3DS) sigue en
amarillo. La nota de estado indica que RetroArch DS queda en verde y RetroArch
3DS sigue experimental.
```

## 3. Motivation

Petición directa del owner. El micrófono de RetroArch DS ya está probado en vivo con melonDS DS, Servidor y teléfono.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | Sin cambio de contrato | none |
| Código | no | Solo cambia el estado documentado en la tabla | none |
| Tests / traceability | no | Sin comportamiento nuevo | none |

## 5. Options considered

1. **Marcar RetroArch DS en verde (elegida).** Refleja la prueba en vivo del micrófono en DS.
2. Dejar DS en amarillo. No coincide con la petición del owner.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** petición directa del owner.
- **Rollout:** actualización de documentación en esta iteración.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped)
- [x] Dependent documents updated (no aplica)
- [x] Tests added/updated (no aplica)
- [x] `testing/traceability.md` rows updated (no aplica: sin cambio de SPEC)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (no aplica)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened + applied: micrófono de RetroArch DS en verde |
