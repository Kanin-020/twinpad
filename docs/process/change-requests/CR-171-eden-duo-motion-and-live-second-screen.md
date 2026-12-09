# Change Request (CR) — CR-171 — Twinpad

| | |
|---|---|
| ID | CR-171 |
| Title | Eden Duo: la inercia del teléfono llega al pad y la Segunda pantalla no se apaga sin cambios |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-30 |
| Decided | 2026-11-30 |
| Decided by | Owner («Twinpad debe ser la segunda pantalla Gamepad … cuando no se está en carrera no se muestra pantalla») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (párrafo del host Eden Duo), §11 (R15) |
| Current version → new version | SPEC-006 `1.37.0 → 1.38.0` |

## 2. Requested change

**Current (R15, CR-167/CR-169/CR-170):**

```text
... y aplica `input_report` al Npad de Player 1; al desconectar deja el Npad neutro.
... su táctil va a la capa táctil de esa Segunda pantalla ...
Publica siempre la Segunda pantalla del juego como `game_frame` ...
```

**Proposed:**

```text
... y aplica `input_report` al Npad de Player 1; al desconectar deja el Npad neutro.
**Consume la inercia** (`motion`, SPEC-004 §4) llevando cada muestra al sensor del
gamepad virtual de Player 1 (aceleración en g y giro en las unidades de la ruta
Android de Eden); sin `motion` o tras desconectar, el sensor queda en cero.
... su táctil va a la capa táctil de esa Segunda pantalla ...
Publica siempre la Segunda pantalla del juego como `game_frame` ... **y mantiene
el stream vivo cuando el lienzo no cambia**, reenviando el último lienzo al mismo
ritmo de repetición que Cemu (CR-036, 100 ms): en menús, pausa o cualquier página
estática el teléfono sigue recibiendo una imagen viva en vez de quedarse sin frames.
```

## 3. Motivation

Dos huecos vistos en la prueba en vivo:

1. El GamePad del teléfono solo entregaba botones, sticks y táctil; la inercia del `input_report` se validaba y se descartaba, así que los juegos con giro (apuntado, motion) no tenían sensor aunque el gamepad virtual de Eden sí lo admite. Es la última capacidad del GamePad que el host permite hoy: el pad virtual de Eden no expone rumble, y el wire no define audio ni NFC para este adaptador (el `rumble` de SPEC-006 §4 es de Cemu y `amiibo_tag` solo va a Cemu).
2. Fuera de carrera (título/menús) y en pausa el lienzo del mod no cambia. El presentador solo entregaba frames cuando el mod publicaba una versión nueva (`TakeUi` por serial), así que el stream se quedaba sin frames: el teléfono se veía negro y un `video_force_idr` de una reconexión esperaba a un frame que nunca llegaba. Cemu ya resuelve esto repitiendo el último frame cada 100 ms (CR-036).

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | Misma capacidad de Segunda pantalla e input; sin campos nuevos | None |
| SPEC-004 §4 | No | `motion` (timestamp, accel, gyro) ya está definido | None |
| SPEC-006 | Yes | §7 y R15 (texto del host Eden Duo) | Update (1.38.0) |
| Wire / Servidor | No | Ni campos ni mensajes nuevos | None |
| Code | Yes | `integrations/eden-duo`: parseo de `motion`, `mapMotion`, `TakeMotion`, aplicación al pad virtual y repetición del lienzo | ~120 líneas |
| Tests | Yes | TEST-0277 (host) | Add |

## 5. Options considered

1. **Inercia + repetición del último lienzo (elegida).** La inercia es un campo opcional del wire ya validado por el Servidor; el gamepad virtual de Eden tiene `SetMotionState`. La repetición copia el patrón de Cemu: 100 ms, mismo lienzo ya convertido, sin volver a leer el mod ni forzar redibujos.
2. Solo inercia — el teléfono seguiría negro en menús y pausa.
3. Solo repetición — el GamePad seguiría sin giro.
4. Publicar la TV en menús y pausa — descartado: contradice CR-169 (la Segunda pantalla es el panel del juego, nunca el cuadro principal) y el mod no tiene páginas para esos estados.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** ambas piezas caben en el contrato existente (SPEC-004 §4 y SPEC-003 §4) sin tocar el wire ni el Servidor. La repetición no inventa contenido: reenvía el lienzo real del mod mientras no haya uno nuevo, igual que la repetición de Cemu.
- **Rollout:** mismo release del adaptador; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.38.0, changelog con CR-171)
- [x] Tests added/updated (TEST-0277)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (submódulo `integrations/eden-duo`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-30 | Owner + Buffy (agente) | Abierto y aplicado: inercia del `input_report` en el pad virtual y repetición del último lienzo mientras no cambie |
