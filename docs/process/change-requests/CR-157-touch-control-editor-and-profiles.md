# Change Request (CR) — CR-157 — Twinpad

| | |
|---|---|
| ID | CR-157 |
| Title | Android: editor táctil y perfiles globales y por juego |
| Type | `Behavior change` |
| Status | `Applied (2026-11-29)` |
| Author | Buffy (agente), por petición del owner («Actualiza») |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Product owner (selección de perfiles + «Eliminalos» para perfiles legacy) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-008; DES-002; `testing/traceability.md` |
| Sections | SPEC-008 §1–§17; DES-002 §5/§12 |
| Current version → new version | SPEC-008 `0.2.0 → 0.3.0` (applied); DES-002 `0.15.0 → 0.16.0` (applied) |

## 2. Requested change

**Current (SPEC-008 / CR-066 / CR-067):**

```text
SPEC-008 Draft describe edición in-app (mover, redimensionar, asignar,
agregar y eliminar), pero CR-066 retiró el editor en pantalla y el código
actual no implementa uno. CR-067 conserva `res/layout/profile_map.xml`
como distribución predeterminada de autoría del desarrollador. El store
actual persiste como máximo un perfil por juego y la superficie no consulta
ese store al cargar el perfil.
```

**Proposed (alcance confirmado por el owner):**

```text
La app Android permite mover y redimensionar controles táctiles, guardar y
seleccionar perfiles globales y por juego. La distribución predeterminada
extraída de `res/layout/profile_map.xml` es seleccionable y sirve como
referencia/plantilla para crear perfiles, pero no se edita directamente.
La edición ocurre fuera de la ruta de inputs: mientras se edita no se envían
inputs de los controles.
```

**Decisions confirmed by the owner:**

```text
Al iniciar un juego, activar en este orden: perfil seleccionado para el
juego → perfil global activo → preset inmutable. El usuario puede cambiar
la selección manualmente y guardar perfiles en ámbito global o de juego.
Los JSON legacy de `filesDir/profiles/` se eliminan; no se importan ni
migran. La limpieza se ejecuta una sola vez.
```

## 3. Motivation

El owner solicitó edición de controles táctiles en Android, perfiles que se
puedan guardar y elegir, y mantener la distribución predeterminada como
plantilla inmutable. Esto revoca CR-066 únicamente en su decisión de excluir
un editor in-app; CR-067 permanece vigente para la autoría del preset
predeterminado en Android Studio.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-008 | no | La capacidad de configuración de superficie ya está cubierta. | none |
| SPEC-008 | yes | Editor, plantilla de solo lectura, perfiles globales y por juego, selección, precedencia y borrado de legacy. | applied — SPEC-008 0.3.0 |
| DES-002 | yes | Integración de UI, editor, persistencia y carga de perfiles. | applied — DES-002 0.16.0 |
| CR-066/CR-067 | yes, parcial | CR-066 queda revocado solo respecto a prohibir edición in-app; CR-067 mantiene el preset en el layout. | documentar el estado final al aplicar |
| TEST rows | yes | Se requieren tests del editor/persistencia/carga con TEST ID nuevo. | registrar junto con implementación |
| Code | yes | Editor sobre copias nombradas, store v2 y resolución en la superficie. | applied — `surface/NamedControlProfile*`, `ui/ProfileSurface`, `ui/TouchProfileController` |
| Data / migrations | yes | Los perfiles JSON por juego se eliminan sin migrarse (decisión del owner). | applied — borrado único de `filesDir/profiles/*.json` |
| Integrations / contracts | no | Signature HID y wire no cambian. | none |

## 5. Options considered

1. **Perfil seleccionado por juego → global activo → preset**, con selección manual persistida — confirmado por el owner.
2. Importar los JSON legacy como perfiles con nombre — descartado por el owner («Eliminalos»); se borrarán con una limpieza de una sola ejecución.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el owner confirmó selección específica del juego antes del global y el preset, y pidió eliminar los JSON legacy en vez de importarlos. La limpieza será idempotente y de una sola ejecución; el preset del layout no se escribe ni modifica.
- **Rollout:** mismo release; primera apertura limpia los archivos legacy una vez y el nuevo store comienza vacío con el preset como fallback.

## 7. Execution checklist

- [x] Owner confirma precedencia juego → global → preset y la selección manual.
- [x] Owner decide eliminar, no migrar, los archivos JSON legacy.
- [x] SPEC-008 actualizado (versión 0.3.0 y changelog).
- [x] DES-002 actualizado y mapeado a componentes/tests.
- [x] TEST-0264 añadido y registrado en la matriz de trazabilidad.
- [x] Código Android aplicado y gates focalizados verificados.
- [x] Índice de CR actualizado al aplicar.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | CR abierto para registrar el alcance y las decisiones requeridas |
| 0.2.0 | 2026-11-29 | Product owner + Buffy (agente) | Owner confirma precedencia juego → global → preset y eliminación única de perfiles JSON legacy; aprobado para implementar |
