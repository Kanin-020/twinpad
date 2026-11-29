# Change Request (CR) — CR-156 — Twinpad

| | |
|---|---|
| ID | CR-156 |
| Title | Android: resolución nativa y HUD FPS apagado por defecto |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Product owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Product owner (petición directa en esta conversación) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002 §11 R17/R18; `testing/traceability.md` |
| Sections | Defaults locales del drawer Android |
| Current version → new version | SPEC-002 `1.21.0 → 1.22.0` |

## 2. Requested change

**Current:**

```text
En instalación nueva: resolución 1920×1080 (R17), «Mostrar fps» activado
(R18), «Mostrar botones» activado. Resolución y switches son preferencias
locales persistentes.
```

**Proposed / applied:**

```text
En instalación nueva: resolución Nativa (`w=0,h=0`, CR-074) y «Mostrar
fps» apagado. «Mostrar botones» continúa activado. Los ajustes continúan
siendo preferencias locales persistentes: los valores que ya estaban
persistidos no se migran ni se sobrescriben.
```

## 3. Motivation

Petición directa del product owner para que el stream Android use la
resolución nativa del GamePad desde el primer uso y no muestre el contador
FPS por defecto. La opción Nativa y el wire `0/0` ya existen (CR-074),
por lo que el cambio se limita a los defaults.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | Sin cambio de flujo de vinculación | none |
| SPEC-002 | yes | Defaults R17/R18 cambian | Actualizado a 1.22.0 |
| ARCH / DES | no | No cambian límites ni responsabilidades | none |
| TEST-069 | yes | Aserciones de defaults nativo y HUD apagado; otras preferencias intactas | Actualizado |
| TEST-0151 | yes | «Nativa» pasa a ser el default y mantiene el wire `0/0` | Actualizado |
| Code | yes | Defaults nuevos solo para claves no persistidas; radio Nativa seleccionada como fallback | Android actualizado |
| Data / migrations | no | Sin migración; SharedPreferences existente se conserva | none |
| Integrations / contracts | no | El formato `video_config` no cambia | none |

## 5. Options considered

1. Cambiar defaults a Nativa/FPS apagado y respetar preferencias existentes — satisface la petición sin invalidar la elección previa de cada usuario.
2. Do nothing — conservaría 1080p/FPS visible y no cumpliría la petición.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el product owner pidió explícitamente ambos defaults. «Nativa» ya está soportado y solo cambia el valor inicial; el HUD permanece disponible mediante su interruptor. La persistencia existente evita alterar instalaciones con preferencias elegidas.
- **Rollout:** mismo release; sin migración de datos ni cambio de wire.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests updated (TEST-069, TEST-0151)
- [x] `testing/traceability.md` updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Product owner + Buffy (agente) | Aprobado y aplicado por petición directa del owner |
