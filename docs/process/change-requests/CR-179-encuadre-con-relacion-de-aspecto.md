# Change Request (CR) — CR-179 — Twinpad

| | | |
|---|---|---|
| ID | CR-179 |
| Title | La resolución de emisión es presupuesto de calidad: el contenido se encuadra con su relación de aspecto y nunca se deforma |
| Type | `Behavior change` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner (petición directa: «El escalado no debe cambiar el aspect ratio sino influir en la calidad de la transmisión… manteniendo su relación de aspecto correcta») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-003` |
| Sections | §4.1 (`video_config`), §8.1 (cambio de resolución) |
| Current version → new version | `SPEC-003 1.20.1 → 1.21.0` |

## 2. Requested change

**Current:** `video_config` fija la "resolución de emisión": el adaptador escala el frame capturado a exactamente `w`×`h` (nearest-neighbor, en ambas direcciones). Elegir 1920×1080 con una fuente 4:3 **deforma** la imagen (la estira), porque el escalado no conserva la relación de aspecto.

**Proposed:** `w`/`h` pasan a ser el **marco de emisión** (presupuesto de calidad y de píxeles), no la geometría del contenido: el adaptador escala el frame al mayor rectángulo **con la relación de aspecto del contenido** que cabe en `w`×`h`, lo centra y rellena el resto del marco con negro. El frame codificado sigue siendo exactamente `w`×`h`; la relación de aspecto del contenido nunca cambia. `0/0` (nativo) se comporta como hoy: se emite el frame tal cual, sin escalar ni barras.

## 3. Motivation

El escalado por resolución se pidió como control de **calidad** («calidad full HD»), y hoy cambia además la geometría: en DS/3DS cualquier escalón 16:9 estira la imagen y, en la Segunda pantalla, deforma el contenido del teléfono. Con la regla de encuadre, elegir 1080p significa «hasta 1080 líneas de calidad» sin tocar la forma de lo que se ve.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 | No | El stream sigue siendo un H.264 de la Segunda pantalla | None |
| SPEC-003 | Yes | §4.1/§8.1: encuadre con relación de aspecto | Update (1.21.0) |
| SPEC-002 | No | El drawer mantiene sus radios; solo cambia lo que significan | None |
| SPEC-006 | No | El reparto de `video_config` por manifiesto no cambia | None |
| Wire | No | Mismo `video_config`, mismo `stream_start` con el marco codificado | Compatible |
| Server | No | Sigue retransmitiendo opaco y clampeando 16..3840 × 16..2160 | None |
| Adaptadores | Yes | RetroArch, Cemu, Dusklight y Eden Duo encuadran con barras | Small |
| Android | No | El reproductor ya dibuja según el `w`/`h` del `stream_start` | None |
| Tests | Yes | Encuadre por adaptador (relación de aspecto, centrado, marco exacto) | TEST-0290 |

## 5. Options considered

1. **Marco fijo + contenido encuadrado con barras (elegida).** El frame codificado mide exactamente lo elegido (1920×1080 = 1080p real), la imagen conserva su forma y el teléfono no necesita cambios. Coste: los píxeles de las barras se codifican (negro: coste muy bajo).
2. Encodear a la altura pedida y derivar el ancho del contenido (1080p 4:3 → 1440×1080, sin barras). Más eficiente en bits, pero la opción «1080p» dejaría de dar un frame 1080p y el tamaño dependería del contenido.
3. No tocar nada: la imagen se estira al elegir un escalón con otra relación de aspecto.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la opción 1 mantiene el significado del drawer («1080p» = frame de 1920×1080), arregla la deformación en todos los adaptadores y no cambia wire, Servidor ni Android.
- **Rollout:** mismo release; un adaptador antiguo sigue estirando hasta actualizarse (el wire es idéntico).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-003 1.21.0)
- [x] Dependent documents updated (ninguno requerido)
- [x] Tests added/updated (TEST-0290 en los cuatro adaptadores)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change applied in the worktree (commit pending)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: `video_config` fija el marco de emisión; el contenido se encuadra con su relación de aspecto y se centra con barras negras |
