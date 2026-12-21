# Change Request (CR) — CR-215 — Twinpad

| | |
|---|---|
| ID | CR-215 |
| Title | Android: todas las variantes de métricas del HUD en un contenedor único y misma posición |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Están a diferentes alturas todos deben estar en la misma posición, si se puede que sea el mismo contenedor y solo cambie el contenido») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, DES-002 |
| Sections | §11 R33 |
| Current version → new version | SPEC-002 1.40.0 → 1.41.0; DES-002 0.30.0 → 0.31.0 |

## 2. Requested change

**Current:**

```text
hud_chip, hud_metrics_text, hud_stage y hud_stage_details son vistas
sueltas del ConstraintLayout; según el nivel aparecen a alturas distintas
(la línea de texto arriba del todo, el bloque avanzado debajo del chip y
del botón de ajustes).
```

**Proposed / Applied:**

```text
Las cuatro vistas viven dentro de un mismo LinearLayout superior
(`hud_metrics_container`), anclado arriba y a ancho completo. Cada nivel
muestra solo sus hijos: chip (FPS), línea de texto (nivel 3) o líneas
avanzadas (nivel 4). Todas empiezan en la misma altura y con la misma
alineación derecha; el botón de ajustes permanece fijo arriba a la
izquierda y el contenido reserva su margen inicial para no solaparlo.
```

## 3. Motivation

El owner reporta que las variantes del slider aparecen a alturas
diferentes. Un contenedor común con el mismo anclaje superior mantiene la
posición estable y solo cambia el contenido visible.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | Sin cambios | none |
| SPEC-002 | yes | R33 fija contenedor y posición comunes | update a 1.41.0 |
| ARCH | no | Sin cambios | none |
| DES-002 | yes | Trazabilidad del layout de sesión | update a 0.31.0 |
| Tests | no | Sin cambios de lógica | none |
| Code | yes | `res/layout/fragment_session.xml` | applied |
| Data / migrations | no | Sin cambios | none |
| Integrations / contracts | no | Sin cambios | none |

## 5. Options considered

1. **Contenedor común superior (elegida).** Una sola posición y un solo
   contenedor con hijos visibles según el nivel.
2. Mantener vistas sueltas con constraints equivalentes — más frágil y no
   cumple «mismo contenedor».

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** pedido directo del owner para alinear todas las
  variantes del HUD en la misma posición.
- **Rollout:** misma release; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.41.0)
- [x] Dependent documents updated (DES-002 0.31.0, traceability)
- [x] Tests added/updated (sin cambio de lógica)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: contenedor único de métricas del HUD |
