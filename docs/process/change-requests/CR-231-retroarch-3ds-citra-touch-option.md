# Change Request (CR) — CR-231 — Twinpad

| | | |
|---|---|---|
| ID | CR-231 |
| Title | RetroArch 3DS: activar el táctil del core Citra mediante `Citra.opt` y registrar la prueba del core Cemu |
| Type | `Correction / Integration configuration` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (chat: «3DS no tiene touch», «Probar wii u en retro arch») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `docs/integrations/compatibility.md`, `integrations/retroarch/twinpad/README.md`, `integrations/retroarch/twinpad/core-options/Citra/Citra.opt`, `docs/testing/traceability.md`, `docs/process/change-requests/_index.md` |
| Sections | Compatibilidad RetroArch 3DS/Wii U; README de RetroArch (Táctil en 3DS); sin cambio de SPEC |
| Current version → new version | Compatibilidad `0.2.15 → 0.2.16` |

## 2. Requested change

**Current:** RetroArch 3DS usa el core `citra_libretro` porque el core Azahar
nightly cae tras `GET_SENSOR_INTERFACE`. El core Citra declaraba
`citra_touch_touchscreen = "disabled"` por defecto y `citra_mouse_touchscreen =
"enabled"`, así que ignoraba el puntero `RETRO_DEVICE_POINTER` que entrega el
plugin Twinpad y no había toque en la pantalla inferior. La configuración no
estaba versionada en el repositorio.

**Proposed:** versionar la plantilla
`integrations/retroarch/twinpad/core-options/Citra/Citra.opt` con
`citra_touch_touchscreen = "enabled"` y `citra_mouse_touchscreen = "disabled"`,
documentar su copia a `config/Citra/Citra.opt` y registrar la prueba del core
Cemu en RetroArch (arranque de *Nintendo Land*, plugin Twinpad y publicación de
cuadro; límites de giro y de recorte de GamePad).

## 3. Motivation

El diagnóstico en la fuente de `libretro/citra`
(`src/citra_libretro/citra_libretro.cpp`) confirma que
`citra_touch_touchscreen` tiene default `disabled` y que el core solo procesa
`RETRO_DEVICE_POINTER` con esa opción activada. En vivo, con el `.opt` aplicado,
RetroArch cargó el core Citra, el plugin cargó con `layout on` y el teléfono
quedó habilitado (`phone frame on (400x480)` en el log de la sesión 3DS); no
había teléfono físico conectado para confirmar el toque en pantalla.

La prueba Wii U con el core Cemu (`cemu_libretro.dll`, build
`2.6-411-gb487cb70`) y *Nintendo Land* USA (`.wux`) confirmó el arranque del
juego (`Game loaded successfully - Nintendo Land`), el plugin cargado con
layout Twinpad y `phone frame on (1920x1080)`. Con
`cemu_gamepad_motion = "enabled"` el core pide `GET_SENSOR_INTERFACE` y avisa
`GamePad Motion: unavailable (sensor interface yes, accelerometer no,
gyroscope no)` porque CR-218 retiró el override de sensores del host; el giro
del teléfono va por el DualSense virtual y no se verificó en este core. Tampoco
se probó con teléfono conectado ni se confirmó el reparto/recorte del GamePad.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| SPEC-006 | No | No cambia el contrato del host RetroArch ni el wire; solo configuración de un core y documento de compatibilidad | None |
| REQ-xxx | No | Sin cambio de requisitos | None |
| Compatibilidad | Yes | Estado de RetroArch 3DS y notas de prueba Wii U/Cemu | Update (`0.2.16`) |
| RetroArch (submódulo) | Yes | Plantilla `core-options/Citra/Citra.opt` y README | Applied |
| Code | No | Sin cambios de código | None |
| Tests | Yes | TEST-0338 (config Citra), TEST-0339 (prueba Wii U/Cemu) | Rows added |

## 5. Options considered

1. **Versionar `Citra.opt` y documentarlo** — pequeña, reproducible y no
   modifica el core ni el contrato; el usuario lo copia a su carpeta `config`.
2. **Cambiar el plugin para inyectar la opción del core** — RetroArch no expone
   al plugin una API para reescribir opciones por core; descartado.
3. **Do nothing** — el táctil 3DS sigue ignorado con el core Citra.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el fallo era una opción del core, no del plugin; la plantilla
  versionada evita perderla al reconstruir RetroArch en Windows. La prueba Wii U
  queda documentada con sus límites para no marcar como verificado lo que no se
  probó con teléfono.
- **Rollout:** mismo release; copiar el `.opt` a `config/Citra/Citra.opt`.

## 7. Execution checklist

- [x] Target document(s) updated (compatibilidad `0.2.16`)
- [x] Dependent documents updated (README del submódulo y traceability)
- [x] Tests added/updated (TEST-0338/0339, pruebas vivas parciales)
- [x] `testing/traceability.md` rows updated (including CR history)
- [x] Indexes (`_index.md`) updated
- [x] Configuration template added

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: `Citra.opt` para táctil 3DS, README y resultado de la prueba Wii U/Cemu; TEST-0338/0339 |
