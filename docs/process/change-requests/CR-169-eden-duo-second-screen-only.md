# Change Request (CR) — CR-169 — Twinpad

| | |
|---|---|
| ID | CR-169 |
| Title | Eden Duo publica siempre la Segunda pantalla del juego, nunca el cuadro principal |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-30 |
| Decided | 2026-11-30 |
| Decided by | Owner («Twinpad siempre presenta la pantalla secundaria») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (párrafo del host Eden Duo), §11 (R15) |
| Current version → new version | SPEC-006 `1.35.0 → 1.36.0` |

## 2. Requested change

**Current:**

```text
R15 (CR-167): ... Publica el cuadro presentado como `game_frame` con `fmt:"h264"`
(Annex B, SPS/PPS por IDR, `ts_capture_us`/`idr`, keyframe de respaldo cada ~2 s)
y aplica `input_report` al Npad de Player 1 ...
```

**Proposed:**

```text
R15 (CR-167/CR-169): ... Publica SIEMPRE la Segunda pantalla del juego como
`game_frame` con `fmt:"h264"` (Annex B, SPS/PPS por IDR, `ts_capture_us`/`idr`,
keyframe de respaldo cada ~2 s) y aplica `input_report` al Npad de Player 1 ...
La fuente es, por este orden, la cuña inline del frame presentado cuando el panel
companion se dibuja dentro de la ventana, el lienzo del mod (o su composición GPU)
cuando el juego no muestra la segunda pantalla en este PC, y — con el teléfono como
única salida — ese mismo lienzo, que el runtime de DSMod debe seguir generando
aunque no haya ventana auxiliar ni cuña. El cuadro principal (la TV) nunca se
publica por sí mismo: solo es fuente en la porción de la cuña inline.
```

## 3. Motivation

El owner reporta que el teléfono mostraba la pantalla principal duplicada y pide «la que se debe mandar es la segunda pantalla»; al confirmar el rol del host añade «Twinpad siempre presenta la pantalla secundaria». En la prueba en vivo el paquete y el módulo de MK8 cargan, el teléfono se conecta, pero el runtime de DSMod sale en su rama de «segunda pantalla oculta» (`aux.present` falso, sin ventana auxiliar ni cuña) y nunca publica el lienzo: el log muestra `Twinpad: el juego no publica Segunda pantalla`. R15 de 1.35.0 describía el «cuadro presentado», que permitía leer el envío de la TV como conforme.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004/REQ-006 | No | Misma capacidad de Segunda pantalla; sin campos ni mensajes nuevos | None |
| SPEC-003/SPEC-005 | No | El wire H.264 y el audio no cambian | None |
| SPEC-006 | Yes | R15 y párrafo del flujo del host Eden Duo | Update (1.36.0) |
| ARCH | No | El adaptador sigue siendo un host del SDK | None |
| DES-004 | No | Diseño de Cemu, no del host Eden Duo | None |
| Code | Yes | `integrations/eden-duo`: presencia de la Segunda pantalla para el runtime de DSMod | ~30 líneas |
| Data / migrations | No | Ninguna | None |
| Integrations / contracts | No | Sin cambio de wire ni de capabilities | None |

## 5. Options considered

1. **Mantener el runtime con la bandera de presencia que Twinpad publica (elegida).** El teléfono pasa a contar como pantalla presente, así que DSMod muestrea, dibuja y publica el lienzo; la TV no se envía.
2. Verter el cuadro principal cuando no hay cuña ni lienzo — descartada: duplica la TV en el teléfono, que es justo el defecto reportado.
3. Do nothing — el teléfono queda en negro a 0 fps aunque todo lo demás funcione.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la Segunda pantalla es la del juego; el teléfono es una salida más de esa pantalla, no un espejo del frame principal. La presencia se publica mientras el teléfono esté conectado y no exista otra salida (ventana auxiliar o cuña), y se retira al desconectar para que el runtime vuelva a su rama de pantalla oculta.
- **Rollout:** mismo release del adaptador; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.36.0, changelog con CR-169)
- [x] Dependent documents updated (R15 y §7 del host Eden Duo)
- [x] Tests added/updated (TEST-0275)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (submódulo `integrations/eden-duo`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-30 | Owner + Buffy (agente) | Abierto y aplicado: Eden Duo publica siempre la Segunda pantalla; el teléfono cuenta como presencia del panel |
