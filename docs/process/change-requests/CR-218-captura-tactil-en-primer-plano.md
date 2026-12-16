# Change Request (CR) — CR-218 — Twinpad

| | |
|---|---|
| ID | CR-218 |
| Title | Captura del táctil solo en primer plano y resto de inputs por el DualSense virtual |
| Type | `New behavior` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-16 |
| Decided | 2026-12-16 |
| Decided by | Owner (chat: «Esto de que los botones se queden atrapados en la integración debe ocurrir 1. Cuando la integración esté en primer plano 2. Solo el tactil»; «cuando la integración esté en primer plano el tactil de android se comporte exclusivamente como el tactil de la integración (No como el cursor)»; «Todos los demás inputs quedarán como no capturados o atrapados»; «2. Si» a incluir el menú de RetroArch y el overlay de Steam según el foco de ventana) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-004, SPEC-006, `docs/integrations/compatibility.md`, `server/integrations.json` |
| Sections | SPEC-004 §8.4; SPEC-006 §4/§7/§11 R20/§12/§16 |
| Current version → new version | SPEC-004 1.28.0 → 1.29.0; SPEC-006 1.55.0 → 1.56.0 |

## 2. Requested change

**Current:**

```text
RetroArch anuncia `input_consumption`: su Plugin consume el input_report
completo (botones, sticks, gatillos, D-pad, táctil e inercia) y el
Servidor deja el DualSense virtual en neutro. El menú de RetroArch y el
overlay de Steam no reciben botones/Home por ese camino, y el táctil se
queda atrapado en la integración aunque RetroArch no esté en primer plano.
```

**Proposed / Applied:**

```text
Nueva capability `touch_consumption` (SPEC-006 §4): un Plugin que la
anuncia consume solo el puntero táctil del jugador 1 (touch_x, touch_y,
touch_pressed) mientras su ventana está en primer plano; el resto del
input_report se espeja siempre en el DualSense virtual (botones —Home→PS,
extra_2→click del touchpad—, sticks, gatillos, D-pad e inercia). El Plugin
publica la captura con `input_capture {"on": boolean}` por la conexión IPC
primaria; nace desactivada y se limpia al desconectar.

Con captura activa, el Servidor espeja el reporte sin punto de contacto
táctil: el dedo es exclusivamente el táctil de la integración y no mueve
el cursor. Con captura inactiva (ventana sin foco), el espejo es completo
y el táctil vuelve a actuar como touchpad/cursor del DualSense virtual.
El menú de RetroArch abierto con la ventana enfocada sigue contando como
primer plano; si el overlay de Steam deja la ventana sin foco, la captura
se desactiva. Los botones/Home nunca se capturan: llegan por el DualSense
virtual (también al menú y a Steam).

RetroArch anuncia `second_screen,touch_consumption` (deja de anunciar
`input_consumption`): su Plugin solo expone `RETRO_DEVICE_POINTER` al core
(con `has_touch` solo si hay contacto capturado) y deja de inyectar pad,
analog y sensores del teléfono; el host informa del foco de ventana
(`video_driver_has_focus`) con `twinpad_set_capture` (ABI 5). Eden Duo y
Dusklight conservan `input_consumption` (sin cambios en esta CR).
```

## 3. Motivation

El owner reporta que, con RetroArch seleccionado, los botones quedan
atrapados en la integración y el DualSense virtual queda en neutro: el menú
de RetroArch y el overlay de Steam no se pueden operar, y el táctil no se
comporta como táctil de la integración cuando la ventana no está en primer
plano. La capability `input_consumption` es todo-o-nada; se necesita una
vía intermedia en la que solo el táctil pertenezca al Plugin y el resto del
reporte siga siendo un mando del SO.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | no | La Signature y el wire Android→Servidor no cambian | none |
| SPEC-004 | yes | §8.4: espejo `WithoutTouch` con `touch_consumption` y captura | update a 1.29.0 |
| SPEC-006 | yes | §4: capability y mensaje `input_capture`; §7/§11 R20 | update a 1.56.0 |
| DES-004 | no | Sin cambio de componentes ni del relay | none |
| Tests | yes | TEST-0319 (core), TEST-0320 (registro), TEST-0321 (DualSense), TEST-0322 (plugin RetroArch) | added |
| Code | yes | `core/src/game.rs`, `server/src/games.rs`, `server/src/main.rs`, `server/src/virtual_pad.rs`, plugin y pegamento de RetroArch | applied |
| Data / migrations | no | Sin persistencia | none |
| Integrations / contracts | yes | RetroArch anuncia `touch_consumption`; ABI del plugin RetroArch 4→5 (símbolo `twinpad_set_capture`); Eden Duo y Dusklight sin cambios | updated |

## 5. Options considered

1. **Capability `touch_consumption` con captura de foco reportada por el host (elegida).** Separa el táctil del resto del reporte, mantiene el resto en el DualSense virtual (menú/Steam) y deja el cursor libre cuando la integración no está en primer plano.
2. Migrar todas las integraciones a solo táctil — rompe la inyección directa de Eden Duo/Dusklight en hosts sin DualSense virtual (Windows) y amplía el riesgo sin necesidad.
3. Do nothing — los botones siguen atrapados en RetroArch y el menú/Steam quedan sin mando.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el owner fijó el alcance: solo el táctil se captura, solo con la integración en primer plano, y todos los demás inputs quedan sin capturar; confirmó que el menú de RetroArch y el overlay de Steam se rigen por el foco de ventana. El menú abierto con foco sigue capturando el táctil (no se convierte en cursor) y se opera con los botones que van por el DualSense virtual.
- **Rollout:** misma release; wire Android→Servidor sin cambios; RetroArch adopta `touch_consumption` y ABI 5 del plugin.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.29.0; SPEC-006 1.56.0)
- [x] Dependent documents updated (compatibilidad, manifiesto)
- [x] Tests added/updated (TEST-0319/0320/0321/0322)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-16 | Owner + Buffy (agente) | Abierto y aplicado: `touch_consumption`, `input_capture`, captura del táctil por foco en RetroArch; TEST-0319/0320/0321/0322 |
