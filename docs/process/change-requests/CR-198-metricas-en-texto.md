# Change Request (CR) — CR-198 — Twinpad

| | |
|---|---|
| ID | CR-198 |
| Title | Opción «Mostrar métricas en texto»: los datos del panel visual como líneas sobre el vídeo |
| Type | `New behavior` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-14 |
| Decided | 2026-12-14 |
| Decided by | Owner (pedido directo) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-002` |
| Sections | §5 (R33 nueva), §11 (tabla de tests), historial |
| Current version → new version | `1.32.0 → 1.33.0` |

## 2. Requested change

**Current:** el drawer ofrece dos lecturas de rendimiento sobre el vídeo: el chip
de fps (CR-112, interruptor «Mostrar FPS») y la hoja de gauges del panel visual
(CR-079, interruptor «Mostrar slider de métricas») con CPU, GPU, RAM, VRAM, FPS
del juego y temperaturas del host (CR-076 v2, CR-085, CR-086). No hay forma de
ver esos datos sin abrir la hoja.

**Proposed (R33):**

```text
- **R33 (CR-198):** la sección «HUD» del drawer añade el interruptor «Mostrar
  métricas en texto», apagado por defecto (opt-in). Marcado, la vista de sesión
  muestra un bloque de texto con el mismo aspecto del chip de fps (fondo
  `bg_hud_chip`, texto claro, monoespaciado, esquina superior derecha bajo el
  chip y las líneas de métricas avanzadas) con los MISMOS datos del panel
  visual: porcentaje de CPU y GPU, RAM usada/total en GB, VRAM usada/total en
  MB, FPS del juego y temperatura de CPU y GPU. La fuente es la misma: el
  `host_metrics` del Servidor (CR-076 v2); nunca se muestran las métricas del
  teléfono. Un dato que el host no reporta se pinta «—», igual que los gauges.
  El bloque no abre la hoja ni depende de ella: puede verse con la hoja
  cerrada, y con el interruptor apagado no existe. Se refresca con el mismo
  tick de ≤1 s del chip de fps. Sin cambio de wire, de mensajes ni de
  Servidor. Ver TEST-0303.
```

## 3. Motivation

Pedido del owner (2026-12-14): «quiero otra opción de métricas que las muestre
como el de fps de texto pero mostrando los datos de gpu cpu etc que el de
métricas visual muestra». La hoja tapa el vídeo mientras se mira el
rendimiento; un bloque de texto discreto permite verlo sin interrumpir la
sesión.

## 4. Impact analysis

| Area | Effect |
|---|---|
| Wire / Servidor / Plugin | Sin cambios: se reutiliza `host_metrics`. |
| SPEC-002 | R33 nueva, fila de tests e historial. |
| Código Android | `AndroidSettingsStore` (ajuste persistido), drawer (interruptor), `SessionHudRenderer` (bloque) y formateador puro `MetricsText`. |
| Tests | TEST-0303: formateador puro (datos completos, sin dato y sin `host_metrics`). |

## 5. Decision

Aprobado por el owner en el pedido. `Applied`.
