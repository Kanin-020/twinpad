# Change Request (CR) — CR-208 — Twinpad

| | |
|---|---|
| ID | CR-208 |
| Title | RetroArch DS con layout Twinpad: el segundo layout del core intercambia pantallas (superior al teléfono, inferior al PC) |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «en ds para twinpad tiene 2 layouts pero el segundo no hace nada. El segundo layout debe intercambiar pantallas, pasar la superior abajo y la inferior arriba») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `docs/specs/SPEC-006-plugin-sdk-detection.md`, `docs/integrations/compatibility.md`, `integrations/retroarch/twinpad/README.md` |
| Sections | SPEC-006 §7, §11 R19, §16; compatibilidad, notas RetroArch DS |
| Current version → new version | SPEC-006 `1.54.0 → 1.55.0`; compatibilidad `0.2.11 → 0.2.12` |

## 2. Requested change

**Current:**

```text
Con el layout Twinpad, en DS cualquier cuadro lado a lado (relación ≥ 2:1,
p. ej. 512×192 del layout Left/Right de melonDS DS) reparte la mitad
izquierda (pantalla superior) al PC y la mitad derecha (pantalla táctil)
al teléfono. El segundo layout del core no produce ningún cambio visible.
```

**Proposed:**

```text
Con el layout Twinpad y un cuadro de DS lado a lado que no es de 3DS
(relación 2:1..2,83:1, p. ej. 512×192 del segundo layout Left/Right de
melonDS DS), el reparto se invierte: el teléfono recibe la mitad izquierda
(pantalla superior) y el PC la mitad derecha (pantalla inferior).
El recorte del PC se aplica también a cuadros de software (origen x/y) y al
mapa de vistas de hardware (vista sintética en la mitad derecha).
El toque del teléfono sigue apuntando a la pantalla táctil del juego
(mitad derecha del cuadro), aunque el teléfono muestre la superior.
DS apilado, DS de pantalla única, todo 3DS y el layout sin Twinpad no cambian.
El wire no cambia.
```

## 3. Motivation

El Product owner comprobó que melonDS DS tiene dos layouts (por defecto
`top-bottom` y `left-right`) y que, con `Screen Layout = Twinpad`, al cambiar
al segundo layout la pantalla que ve cada dispositivo no cambia: el PC sigue
mostrando la superior y el teléfono la inferior. El segundo layout debe
intercambiar las pantallas para que la inferior quede en el PC y la superior
abajo, en el teléfono.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | Sin cambio de requisito | none |
| SPEC-006 | yes | §7/§11 R19/§16 documentan el segundo layout de DS y TEST-0311 | update |
| ARCH | no | Sin cambio de límites | none |
| DES-004 | no | Sigue aplicando al host RetroArch/RetroPad | none |
| TEST-0305 | yes | El casó DS lado a lado de `TestScreenRect` ahora espera la mitad izquierda en el teléfono | update |
| TEST-0311 | yes | Prueba unitaria del reparto invertido de DS, el táctil y que 3DS no se invierte | add row |
| Code | yes | `Channels/TwinpadScreen.*`, `TwinpadModule.cpp`, `api.h`, `twinpad_host.*`, `gfx/video_driver.c` | same change |
| Data / migrations | no | Sin datos nuevos | none |
| Integrations / contracts | yes | Ajuste local de RetroArch y del plugin; wire sin cambios | none |

## 5. Options considered

1. Invertir el reparto en el layout Twinpad cuando el cuadro DS es lado a lado (2:1..2,83:1) — resuelve el segundo layout por defecto (`Left/Right`) sin añadir opciones nuevas.
2. Añadir un quinto `Screen Layout` o una opción de core — más configuración y el pedido es que el segundo layout existente haga el intercambio.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** Pedido directo del Product owner; el segundo layout debe intercambiar las pantallas en DS.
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
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened |
| 0.2.0 | 2026-12-15 | Owner + Buffy (agente) | Applied: código, tests y documentos actualizados |
