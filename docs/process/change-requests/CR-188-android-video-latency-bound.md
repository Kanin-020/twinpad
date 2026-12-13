# Change Request (CR) — CR-188 — Twinpad

| | |
|---|---|
| ID | CR-188 |
| Title | El video del teléfono deja de acumular retraso: presentación acotada a un hueco y cola del decoder limitada |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Product owner (conversación; «el cursor del PC aparece a tiempo, en el teléfono aparece con retraso») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-003, DES-003 |
| Sections | SPEC-003 §11 R3, §13 (Verified by), §Changelog; DES-003 §7, §10, §11, §12, §Changelog |
| Current version → new version | SPEC-003 1.22.0 → 1.23.0; DES-003 0.3.0 → 0.5.0 |

## 2. Requested change

**Current (al abrir el CR):**

```text
SPEC-003 §11 R3: «la latencia objetivo es NFR-001. Encoder sin B-frames;
servidor conserva como máximo un AU pendiente por cliente y reemplaza por el
más nuevo; no acumula ni retransmite AU antiguas.» (sin regla para el receptor)

DES-003 no documenta la política de presentación del decoder Android.

Android (H264SurfaceDecoder): presenta un buffer en `lastPresentNs + EMA` si
sale antes de ese hueco. Con llegada en ráfagas el EMA (hasta 100 ms) crece y
el ancla se adelanta un hueco por frame, de modo que el retraso se mantiene
para toda la sesión. El backlog interno admite 64 AU sin descartes (~1 s de
imagen en cola si el codec se atasca).
```

**Proposed / Applied (2026-12-12):**

```text
SPEC-003 §11 R3 (añadido): «El receptor tampoco acumula: presenta cada frame
en cuanto el codec lo libera y aplaza como máximo un hueco («slot») de
presentación por delante del último presentado; con el ancla por delante del
reloj del teléfono presenta de inmediato y resincroniza. Su cola de entrada
está acotada y, al desbordarse, espera la siguiente IDR en vez de acumular
frames viejos.»

DES-003 §7 (concurrencia) y §10 (algoritmos): la presentación la decide
`VideoPresentationPolicy` con la regla anterior; el backlog del decoder queda
en 8 AU y su desbordamiento sigue el camino de discontinuidad (flush + espera
de IDR).
```

## 3. Motivation

El owner reporta que, tocando la pantalla del teléfono, el cursor del PC aparece
a tiempo y el del teléfono aparece con ~0,5 s de retraso. Medido por la vía
descrita: el `input_report` llega al PC en decenas de milisegundos (TCP con
`TCP_NODELAY`, relay con `TCP_NODELAY`, sondeo del Plugin cada 5 ms), así que el
retraso se añade en el camino de la imagen hacia el teléfono.

En el reproductor Android hay dos fuentes de retraso sostenido, ambas en
`H264SurfaceDecoder`:

1. **Ancla de presentación encadenada** (CR-048): el hueco de presentación se
   deriva del EMA de llegada de las AU. Con entrega en ráfagas el hueco crece
   (tope 100 ms) y cada buffer se aplaza un hueco más que el anterior; como
   llega un frame por hueco, el retraso no se recupera en toda la sesión.
2. **Backlog de 64 AU**: absorbe ráfagas sin descartar, así que un atasco del
   codec deja hasta ~1 s de imagen en cola, que también se presenta tarde.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 | no | La latencia objetivo (NFR-001) no cambia; la realized es menor | none |
| SPEC-003 | yes | R3 añade la regla del receptor (sin wire, sin campos nuevos) | update (1.23.0) |
| ARCH | no | Fronteras iguales: el decoder sigue siendo parte de Android | none |
| DES-003 | yes | §7/§10/§11/§12 documentan la política y el tope del backlog | update (0.5.0) |
| TEST-074 | no | Sigue verificando la puerta de IDR y la recuperación por dispositivo | none |
| TEST-0294 | yes | Nueva cobertura JVM de la política de presentación | add |
| Code | yes | `VideoPresentationPolicy` nuevo, `H264SurfaceDecoder` (presentación y tope del backlog) | 1 archivo nuevo + 1 modificado |
| Data / migrations | no | Sin persistencia ni wire | none |
| Integrations / contracts | no | Ni el Plugin ni el SDK cambian: el retraso es local del teléfono | none |

## 5. Options considered

1. **Presentación acotada a un hueco + backlog de 8 AU** — conserva el suavizado
   de CR-048 (dos buffers del mismo instante no caen en el mismo vsync) y quita
   la acumulación; el peor caso queda en un hueco (≈17–33 ms).
2. Presentar siempre de inmediato (volver a CR-080) — quita el retraso, pero
   pierde el suavizado que CR-048 añadió para los tirones.
3. Do nothing — el retraso de ~0,5 s se queda y crece con cada ráfaga.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 corrige la acumulación sin renunciar al suavizado y
  no toca el wire ni el PC. El retraso del teléfono queda acotado por diseño.
- **Rollout:** misma entrega; solo app Android.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: presentación acotada a un hueco, backlog de 8 AU, TEST-0294 |
