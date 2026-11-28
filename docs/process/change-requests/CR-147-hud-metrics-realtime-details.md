# Change Request (CR) — CR-147 — Twinpad

| | |
|---|---|
| ID | CR-147 |
| Title | «Métricas avanzadas» en tiempo real: los detalles del HUD se refrescan cada ≤1 s y `HW` describe el backend vigente, no una muestra tomada al cerrar la ventana de 5 s |
| Type | `Bug fix` / `Behavior change` |
| Status | `Approved` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-002` (R26), `DES-004` (§7.5), `testing/traceability.md` |
| Sections | SPEC-002 §11 R26 · DES-004 §7.5 |
| Current version → new version | SPEC-002 `1.17.0 → 1.18.0` · DES-004 `1.20.0 → 1.21.0` |

## 2. Requested change

**Current:**

```text
CR-053/CR-075: la línea `video_stage_stats` se compone SOLO cuando vence la
ventana de 5 s del log `[TwinpadPerf]`; esa misma línea alimenta el chip de
etapas y la línea de detalles del HUD. `hw` es `IsHardwareEncoderActive()`
muestreado en ese instante (al cerrar la ventana).
```

**Proposed:**

```text
La ventana de 5 s queda como ventana del LOG `[TwinpadPerf]` (etapas y
eventos agregados). El HUD se refresca aparte: como máximo cada 1 000 ms y
además al cerrar cada ventana, con los detalles vivos (`hw`, `E`, `S`) y las
etapas/eventos de la última ventana cerrada. `window_ms` sigue declarando la
ventana a la que pertenecen esas etapas.

`hw` = backend del encoder vigente en el momento del envío (≤1 s de
antigüedad) y ya no puede contradecir a la etapa `hardware_encoder` de la
misma línea: cada recreación del encoder (cambio de resolución, de bitrate,
de la preferencia HW o fallback a OpenH264) reinicia la ventana de métricas,
de modo que las etapas que acompañan a `hw` describen solo frames del backend
vigente.

Con la cadencia a 1 s la línea no puede seguir usando el drop-old de la cola
de vídeo (4 posiciones): con la cola llena la línea de estadísticas se
descarta a sí misma en vez de desplazar un AU. La telemetría repone sus datos
en el refresco siguiente; el vídeo nunca paga por ella.
```

## 3. Motivation

El owner reporta dos síntomas en el banco: «el monitor de métricas avanzadas
parece tardar en actualizarse» y «`HW` dice no cuando en Cemu está activado y
el rendimiento parece indicar que sí». El primero es la ventana de 5 s: un
cambio de resolución, bitrate o backend tarda hasta 5 s en verse. El segundo
es la combinación de esa misma ventana con una muestra tomada en el instante
del cierre: la etapa `hardware_encoder` puede tener actividad en la ventana y
`hw` valer `false` (fallback o recreación justo antes del flush), que es la
contradicción que el owner ve en pantalla.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-005 | no | el HUD es diagnóstico; no cambia el stream | none |
| SPEC-002 | yes | R26: cadencia del HUD y significado de `HW` | update (1.18.0) |
| DES-004 | yes | §7.5: dos cadencias (log 5 s / HUD ≤1 s), reinicio de ventana al recrear el encoder y constructor único de la línea | update (1.21.0) |
| SPEC-006 | no | el mensaje `video_stage_stats` y su validación estricta no cambian (mismo wire, mismos rangos) | none |
| Wire | no | misma línea NDJSON y mismas claves; solo cambia cuándo se emite y cómo se calcula `hw` | none |
| App Android | no | el codec ya acepta etapas vacías con detalles válidos y la app refresca el HUD cada 1 s | none |
| Servidor | no | sigue reteniendo la última línea por juego y drenándola a la sesión | none |
| Cemu | yes | `TwinpadVideoMetrics` (construcción de la línea, cadencia del HUD, reinicio de ventana) y `TwinpadClient` (envío) | este CR |
| TEST | yes | TEST-0258 nuevo (Cemu, helpers puros de línea y cadencia) | update |
| Integrations | no | el Plugin Dusklight no reporta detalles (`hw`/dims ausentes) y sigue funcionando igual | none |

## 5. Options considered

1. **Bajar toda la ventana a 1 s** (descartado): multiplicaría por cinco el
   log `[TwinpadPerf]` y cambiaría el agregado que ya se usa para diagnosticar
   tirones en el log.
2. **Reenviar la línea cada 1 s con detalles vivos y las etapas de la última
   ventana cerrada** (elegido): el HUD deja de esperar 5 s, el log conserva su
   ventana y el wire no cambia.
3. **Que la app interpole o pregunte** (descartado): no hay mensaje de petición
   de métricas y añadirlo sería más wire para el mismo resultado.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el HUD es diagnóstico en vivo; 5 s de retraso lo hacen inútil
  para lo que el owner lo usa (ver si el encoder cayó a CPU o si el ajuste de
  resolución se aplicó). Mantener la ventana de 5 s para el log conserva la
  atribución de tirones y no duplica telemetría pesada. El reinicio de ventana
  al recrear el encoder elimina la contradicción `hw` vs `hardware_encoder`.
- **Rollout:** misma release; sin migración ni cambio de wire. Un Plugin que no
  mande `hw`/dims sigue mostrando solo lo conocido (R26).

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
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto |
| 1.0.0 | 2026-11-28 | Owner + Buffy (agente) | Approved: detalles del HUD cada ≤1 s, `HW` = backend vigente y ventana reiniciada al recrear el encoder |
