# Change Request (CR) — CR-202 — Twinpad

| | |
|---|---|
| ID | CR-202 |
| Title | RetroArch con render GPU (Azahar/3DS): el layout Twinpad muestra solo la pantalla superior en el PC y el FBO completo alimenta el recorte del teléfono |
| Type | Bug fix |
| Status | Approved |
| Author | Buffy (agent), a solicitud del Product owner |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Product owner (por chat, 2026-12-15: «El layout twinpad no funciona correctamente en 3ds, muestra las 2 pantallas en le pc y la segunfa en el dispositivo, en vez de mostrar una en cada una») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006, `docs/integrations/compatibility.md`, `integrations/retroarch/twinpad/README.md` |
| Sections | SPEC-006 §7 (host de RetroArch), §11 R19 (pantalla y táctil), §16 (verificación) |
| Current version → new version | SPEC-006 1.53.0 → 1.54.0; compatibilidad 0.2.7 → 0.2.8 |

## 2. Requested change

**Current:**

```text
Con render por GPU (p. ej. Azahar en 3DS), el layout Twinpad solo recortaba los
cuadros de software. El driver glcore dibujaba el FBO completo (400×480
apilado) en el PC, así que el PC mostraba las dos pantallas, y el plugin recibía
un readback del viewport presentado (solo el PC) para recortar la inferior del
teléfono.
```

**Proposed:**

```text
Con el layout Twinpad y un cuadro de hardware del core:

- el host construye un mapa de vistas sintético con una sola vista (pantalla 0,
  la mitad superior del cuadro del core) y glcore dibuja solo esa vista en el
  PC;
- el host lee el FBO completo del core con el callback opcional
  read_hw_frame_bgrx del driver (gl3 lee hw_render_fbo en BGRX, con el orden
  de filas de GL) y se lo pasa al plugin; el plugin recorta la pantalla
  inferior (en 3DS apilado, 320/400 del ancho centrada) para el teléfono;
- si el driver no expone read_hw_frame_bgrx se conserva el readback del
  viewport como respaldo;
- el wire no cambia.
```

## 3. Motivation

El Product owner probó el layout Twinpad con un core de 3DS con render por GPU
(Azahar) y vio las dos pantallas en el PC y solo la segunda en el teléfono. La
causa era que `video_driver_views_frame` solo aplicaba el mapa de vistas a
cuadros de software y `video_driver_publish_vp_params` excluía los cuadros de
hardware; glcore presentaba entonces el FBO entero. Con la lectura del FBO
completo también se evita depender del viewport recortado para alimentar al
teléfono.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | Sin cambio de requisito | none |
| SPEC-006 | yes | §7/§11 R19/§16 documentan el layout Twinpad en cuadros de hardware y TEST-0310 | update |
| ARCH | no | Sin cambio de límites | none |
| DES-004 | no | Sigue aplicando al host RetroArch/RetroPad | none |
| TEST-0310 | yes | Prueba viva con Azahar y *Super Mario 3D Land*: vista PC 400×240 de 400×480 y FBO 400×480 con superior arriba e inferior abajo | add row |
| Code | yes | `gfx/video_driver.h`, `gfx/video_driver.c`, `gfx/drivers/gl3.c` | same change |
| Data / migrations | no | Sin datos nuevos | none |
| Integrations / contracts | yes | Ajuste local de RetroArch; wire sin cambios | none |

## 5. Options considered

1. Leer el FBO completo con un callback opcional del driver y recortar la vista del PC con el mapa de vistas sintético — cubre Azahar/glcore sin depender del backend y conserva el recorte del plugin con el cuadro completo.
2. Recortar solo en el plugin el FBO y seguir presentando el viewport al PC — el PC seguiría mostrando las dos pantallas.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** El owner reportó el fallo con 3DS; el layout Twinpad debe repartir las pantallas también con render GPU.
- **Rollout:** `same release`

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
| 0.1.0 | 2026-12-15 | Buffy (agent) | Opened |
