# Change Request (CR) — CR-201 — Twinpad

| | |
|---|---|
| ID | CR-201 |
| Title | Selección automática de `Screen Layout = Twinpad` al conectar Twinpad y vuelta al layout por defecto al desconectar |
| Type | New behavior |
| Status | Approved |
| Author | Buffy (agent), a solicitud del Product owner |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Product owner (por chat, 2026-12-15: «revisa que tambien esté en 3ds y además haz que cuando twinpad esté conectado se ponga esa opción automaticamente, cuando no esté conectado que tenga la que trae por defecto») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006, `docs/integrations/compatibility.md`, `integrations/retroarch/twinpad/README.md` |
| Sections | SPEC-006 §7 (host de RetroArch), §11 R19 (pantalla y táctil), §16 (verificación) |
| Current version → new version | SPEC-006 1.52.0 → 1.53.0; compatibilidad 0.2.6 → 0.2.7 |

## 2. Requested change

**Current:**

```text
El layout Twinpad es una opción global de Settings > Video > Game Screens >
Screen Layout (video_screen_layout = 3), disponible igual para cores de DS y
3DS. El usuario debe activarla a mano; cuando no está activa, el teléfono
duplica el cuadro completo. No hay cambio automático al conectar o desconectar
Twinpad.
```

**Proposed:**

```text
La opción Screen Layout = Twinpad sigue siendo global (aparece también con
cores de 3DS, como Azahar) y el host de RetroArch lleva su valor según la
conexión Twinpad:

- al conectarse el plugin al Servidor, twinpad_host_auto_layout() pone
  video_screen_layout en Twinpad (VIDEO_SCREEN_LAYOUT_TWINPAD = 3) antes de
  calcular el viewport del cuadro y sincroniza el layout con el plugin;
- al desconectarse, lo devuelve al valor por defecto Vertical
  (VIDEO_SCREEN_LAYOUT_VERTICAL = 0);
- el cambio solo se registra cuando el estado de conexión cambia y deja una
  línea [Twinpad] Screen Layout auto -> Twinpad o
  [Twinpad] Screen Layout auto -> Vertical (default);
- el wire no cambia.
```

## 3. Motivation

El Product owner pidió revisar que la opción de layout Twinpad que usa DS
exista también para 3DS y que se seleccione sola al conectar Twinpad, volviendo
al valor por defecto al desconectarse. La opción ya es global en RetroArch
(`DISPLAYLIST_VIDEO_GAME_SCREENS_SETTINGS_LIST` no depende del core), pero el
host no la cambiaba según la conexión; en vivo con Azahar y *Super Mario 3D
Land* el valor quedaba fijo en `3` aunque el Servidor no estuviera disponible.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | Sin cambio de requisito | none |
| SPEC-006 | yes | §7/§11 R19/§16 documentan la selección automática y TEST-0309 | update |
| ARCH | no | Sin cambio de límites | none |
| DES-004 | no | Sigue aplicando al host RetroArch/RetroPad | none |
| TEST-0309 | yes | Prueba viva del cambio automático con Azahar y Servidor | add row |
| Code | yes | `twinpad_host.c/.h` y `video_driver_publish_vp_params` | same change |
| Data / migrations | no | Sin datos nuevos | none |
| Integrations / contracts | yes | Solo ajuste local de RetroArch; wire sin cambios | none |

## 5. Options considered

1. Cambiar `settings->uints.video_screen_layout` al detectar transiciones de conexión en `video_driver_publish_vp_params` — mantiene la opción global, no toca el wire y respeta cambios manuales entre transiciones.
2. Do nothing — el usuario tendría que activar o desactivar el layout a mano en cada sesión.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** El owner pidió el comportamiento automático en el chat; la opción ya es global para DS y 3DS per SPEC-006 §11 R19 (CR-200), así que solo falta el cambio automático del ajuste.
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
