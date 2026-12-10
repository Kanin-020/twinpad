# Change Request (CR) — CR-176 — Twinpad

| | | |
|---|---|---|
| ID | CR-176 |
| Title | Con cualquier integración seleccionada el toque del teléfono no alimenta el touchpad del DualSense virtual (no mueve el cursor) |
| Type | `Behavior change` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-09 |
| Decided | 2026-12-09 |
| Decided by | Owner (petición directa: «el tactil no debe comportarse como cursor… cuando está activado la opción de mando virtual») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-004` |
| Sections | §8.4 (mando virtual del Servidor) |
| Current version → new version | `SPEC-004 1.24.1 → 1.25.0` |

## 2. Requested change

**Current:**

```text
Por cada `input_report` aceptado el Servidor actualiza el DualSense virtual con
sticks, D-pad, botones, triggers, touch y muestras inerciales. El touch normalizado
se empaqueta en el touchpad (puntos 0x33 y 0x37 del reporte 0x01), también cuando
la sesión tiene un Plugin seleccionado que ya recibe ese mismo toque para la
pantalla táctil del juego.
```

**Proposed:**

```text
El `input_report` sigue llevando `touch_x`/`touch_y`/`touch_pressed` a la
integración seleccionada, que lo aplica a la pantalla táctil del juego (en Cemu,
`tpData`). Pero con cualquier Plugin seleccionado el Servidor NO publica el
touchpad en el DualSense virtual: ni el punto de contacto ni el click de
`extra_2`. Así el SO no interpreta el dedo del teléfono como puntero y el único
destino del toque es la pantalla táctil del juego. Sin Plugin seleccionado se
conserva el comportamiento anterior: el touchpad del mando virtual sigue
reflejando el toque y su click.
```

## 3. Motivation

El owner reporta que con el mando virtual activo el táctil «se comporta como
cursor» en un juego compatible. El Servidor duplica el toque en el touchpad del
DualSense (`server/src/virtual_pad.rs`, `pack_touch_point`), y Linux/Steam lo
tratan como puntero del escritorio; a la vez, Cemu ya recibe el mismo toque por
el `input_report` y lo aplica a `tpData` (`VPADController::apply_twinpad_input`).
El resultado es un cursor que se mueve con el dedo además del toque del juego.
El toque debe tener un solo destino cuando hay Plugin: la pantalla táctil.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | No | La Signature y el wire no cambian | None |
| SPEC-004 | Yes | §8.4: el touchpad del DualSense virtual no recibe toque con Plugin seleccionado | Update (1.25.0) |
| SPEC-006 | No | Los hosts ya aplican el toque a la pantalla del juego | None |
| Wire / Servidor | Yes | `PadState::set_from` puede ignorar el toque; sin campos nuevos | Code + TEST-0287 |
| Code | Yes | `server/src/virtual_pad.rs`, `server/src/main.rs` | Small |
| Tests | Yes | Reporte DualSense sin punto de contacto con Plugin | TEST-0287 |

## 5. Options considered

1. **No publicar el toque en el DualSense virtual con Plugin seleccionado
   (elegida).** Conserva el toque para el juego y elimina el cursor sin tocar el
   wire ni la ruta de Cemu.
2. Quitar siempre el touchpad del mando virtual — rompe el uso del touchpad
   como puntero cuando no hay juego/Plugin seleccionado y no es lo pedido.
3. No hacer nada — el dedo sigue moviendo el cursor además de tocar el juego.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el toque del teléfono ya tiene un destino de juego cuando hay
  Plugin; duplicarlo en el touchpad del DualSense introduce un puntero del SO
  que el owner no quiere, y el click de `extra_2` actuaría en ese cursor. La
  regla vale para todas las integraciones. Sin Plugin se mantiene el touchpad.
- **Rollout:** mismo release; sin migración ni cambio de wire.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.25.0)
- [x] Dependent documents updated (compatibilidad)
- [x] Tests added/updated (TEST-0287)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-09 | Owner + Buffy (agente) | Abierto y aplicado: con cualquier integración seleccionada el toque no publica punto ni click en el touchpad del mando virtual |
