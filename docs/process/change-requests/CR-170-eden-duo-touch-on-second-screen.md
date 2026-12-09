# Change Request (CR) — CR-170 — Twinpad

| | |
|---|---|
| ID | CR-170 |
| Title | Eden Duo consume el táctil del teléfono sobre la Segunda pantalla |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-30 |
| Decided | 2026-11-30 |
| Decided by | Owner («El tacctil no está mapeado») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (párrafo del host Eden Duo), §11 (R15) |
| Current version → new version | SPEC-006 `1.36.0 → 1.37.0` |

## 2. Requested change

**Current (R15, CR-167/CR-169):**

```text
... y aplica `input_report` al Npad de Player 1; al desconectar deja el Npad neutro.
La captura del cuadro y la inyección en el Npad son los dos enganches del emulador ...
```

**Proposed:**

```text
... y aplica `input_report` al Npad de Player 1; al desconectar deja el Npad neutro.
**Consume el táctil del `input_report`** (`touch_x`/`touch_y`/`touch_pressed`,
SPEC-004 §4) traduciéndolo a los gestos down/move/up de la capa táctil de la
Segunda pantalla, con las coordenadas normalizadas a la imagen publicada (el
lienzo cuando el teléfono es la única salida). El táctil nativo del panel sigue
operativo y gana el último que escriba. La captura del cuadro, la inyección en el
Npad y el táctil son los tres enganches del emulador ...
```

## 3. Motivation

El wire ya transporta el táctil (SPEC-004 §4) desde CR-005, y el host de Dusklight lo consume desde CR-092; el adaptador de Eden Duo lo descartaba (límite conocido en `Channels/TwinpadPadMap.h`). En la prueba en vivo el teléfono muestra el lienzo de MK8 pero los toques no llegan a los widgets del mod, así que el mapa y las páginas de la Segunda pantalla no responden.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | Misma capacidad de Segunda pantalla; sin campos nuevos | None |
| SPEC-004 §4 | No | `touch_x`/`touch_y`/`touch_pressed` ya están definidos | None |
| SPEC-006 | Yes | §7 y R15 (texto del host Eden Duo) | Update (1.37.0) |
| Wire / Servidor | No | Ni campos ni mensajes nuevos | None |
| Code | Yes | `integrations/eden-duo`: canal `TwinpadTouch`, `TakeTouch`, panel del runtime y pump del táctil | ~150 líneas |
| Tests | Yes | TEST-0276 (host) | Add |

## 5. Options considered

1. **Entregar el toque a la capa táctil de la Segunda pantalla (elegida).** Es la misma que usa el panel nativo: down/move/up con coordenadas normalizadas a la imagen publicada. Con el teléfono como única salida el panel del runtime pasa a ser el lienzo, así que el mapa panel→lienzo es la identidad.
2. Enviar el toque a la pantalla táctil del juego — descartada: la pantalla táctil de Switch es la principal, no la Segunda pantalla que se publica; habría que inventar un mapeo entre dos superficies distintas.
3. Do nothing — el teléfono enseña la Segunda pantalla pero no se puede interactuar con ella.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el táctil pertenece a la imagen que el teléfono muestra. Se reutiliza el contrato del wire y la capa táctil existente (`AuxRouting::SetTouch`), sin tocar SPEC-004 ni el Servidor.
- **Rollout:** mismo release del adaptador; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.37.0, changelog con CR-170)
- [x] Tests added/updated (TEST-0276)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (submódulo `integrations/eden-duo`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-30 | Owner + Buffy (agente) | Abierto y aplicado: el host de Eden Duo consume el táctil del `input_report` sobre la Segunda pantalla |
