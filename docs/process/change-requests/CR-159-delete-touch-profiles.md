# Change Request (CR) — CR-159 — Twinpad

| | |
|---|---|
| ID | CR-159 |
| Title | Android: eliminar perfiles táctiles guardados con confirmación y aplicar el fallback por precedencia |
| Type | `New behavior` |
| Status | `Applied` |
| Author | Product owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Product owner |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-008, DES-002 |
| Sections | SPEC-008 §11/§16; DES-002 §4/§12 |
| Current version → new version | SPEC-008 0.3.0 → 0.4.0; DES-002 0.17.0 → 0.18.0 |

## 2. Requested change

**Current:** SPEC-008 no ofrece una acción para eliminar un perfil guardado.

**Proposed:** agregar SPEC-008 R8:

> El usuario puede eliminar cualquier perfil guardado, nunca la plantilla predeterminada. La app pide confirmación; al confirmar, elimina el perfil y sus selecciones globales o por juego que lo referencian, y aplica de nuevo la precedencia juego → global → distribución predeterminada.

## 3. Motivation

El owner indicó «Falta eliminar perfil». Se confirmó que el borrado debe pedir confirmación y que, tras eliminar, se aplica el fallback según la precedencia acordada.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-008 | no | Capacidad de gestión de perfiles ya contemplada; se precisa la interacción en SPEC | ninguna |
| SPEC-008 | yes | Define eliminación confirmada y fallback | 0.4.0, R8 y verificación |
| ARCH | no | Persistencia local Android existente | ninguna |
| DES-002 | yes | Controlador presenta confirmación, store borra, surface aplica resolución | 0.18.0 |
| TEST-0266 | yes | Verifica limpieza de selección y fallback y persistencia del borrado | añadir y registrar |
| Code | yes | Acción por perfil en la lista, confirmación, persistencia y actualización de superficie | Android app |
| Data / migrations | no | Mismo esquema `twinpad-profiles-v2` | ninguna |
| Integrations / contracts | no | Sin cambios wire | ninguna |

## 5. Options considered

1. Eliminar con confirmación — evita pérdida accidental y permite continuar con el perfil de juego, global o plantilla según corresponda.
2. Do nothing — el usuario no puede retirar perfiles guardados desde la app.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** agregar una acción de eliminación explícita con confirmación; borrar referencias de selección al mismo perfil y volver a resolver con la precedencia vigente. La plantilla predeterminada no se puede eliminar.
- **Rollout:** misma versión de la app; no requiere migración.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST-0266)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Product owner + Buffy (agente) | Aprobado y aplicado: eliminación confirmada de perfiles táctiles con fallback por precedencia |
