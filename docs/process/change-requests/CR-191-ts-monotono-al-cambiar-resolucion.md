# Change Request (CR) — CR-191 — Twinpad

| | |
|---|---|
| ID | CR-191 |
| Title | La imagen deja de congelarse al cambiar de resolución: el timestamp del encoder no retrocede |
| Type | `Defect fix` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Owner (chat: «El cambio de resolución se queda colgado en cada integración») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-003 |
| Sections | SPEC-003 §4.3 (`ts_capture_us`), §8.1 |
| Current version → new version | 1.23.0 → 1.24.0 |

## 2. Requested change

**Current (al abrir el CR):**

```text
Al cambiar la resolución desde el drawer (540p / 720p / 1080p / nativa), la
imagen del teléfono se queda congelada y no vuelve. Pasa con Cemu, Dusklight,
Eden Duo y RetroArch, es decir con cualquier host que use el SDK.

Causa: el SDK recrea el encoder cuando cambian `w`/`h` o el bitrate
(`H264Encoder::ensureEncoder` → `destroy()` + encoder nuevo) y con él reinicia
su época de timestamps (`mEpochUs = ahora`). La primera AU del encoder nuevo sale
con `ts_capture_us` ≈ 0, muy por debajo del de la AU anterior de la sesión.

Los tres receptores descartan toda AU con timestamp no creciente:
  - relay TCP (`server/src/media.rs`) y relay UDP (`server/src/media_udp.rs`):
    `au.timestamp_us > last_timestamp_us` dentro de `forwardable`;
  - Android UDP (`UdpReassembler.validateAndYield`): `timestampUs <= previous`;
  - Android TCP (`H264MediaClient`): `require(timestampUs > lastTimestamp)`,
    que además cierra el canal.

`last_timestamp_us` no se reinicia al publicar una resolución nueva (solo al
cambiar de juego seleccionado), así que el relay no vuelve a considerar
reenviable ninguna AU: el teléfono se queda con el último frame presentado.
```

**Proposed / Applied (2026-12-12):**

```text
La época del timestamp se fija con el primer encoder de la instancia y sobrevive
a las recreaciones (`if (mEpochUs == 0)`), y `encode()` garantiza que el
timestamp sea estrictamente creciente aunque el reloj no avance
(`timestampUs = max(reloj - época, anterior + 1)`).

El encoder nuevo sigue emitiendo un IDR con SPS/PPS (lo pide el cliente con
`forceIdr` el propio adaptador al aplicar `video_config`), así que el teléfono
rearma el gate de decodificación con la geometría nueva y la imagen continúa sin
reconectar el canal media.
```

## 3. Motivation

El owner reporta un cuelgue reproducible en las cuatro integraciones al cambiar
la resolución. Al ser un fallo en el SDK se explica que afecte a todas, y al
depender de la comparación de timestamps explica también por qué el canal no se
recupera: no hay error visible, solo AUs descartadas.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 | no | El comportamiento esperado no cambia; ahora se cumple | none |
| SPEC-003 | yes | §4.3: `ts_capture_us` es monótono durante toda la sesión, también tras recrear el encoder por `video_config` | bump a 1.24.0 |
| SPEC-006 | no | Anuncio, detección y SDK iguales | none |
| ARCH / ADR-012 | no | Mismos hilos, misma frontera | none |
| DES-003 | no | El receptor ya exigía timestamp creciente | none |
| DES-004 | no | Cemu sigue igual: aplica `video_config` a través del SDK | none |
| Tests | yes | TEST-0295 en `client-sdk/test/client_sdk_test.cpp` | añadido |
| Wire | no | Mismo formato; solo el valor del campo deja de retroceder | none |

## 5. Options considered

1. **Mantener la época del timestamp entre recreaciones (elegida).** Cambio de
   dos líneas en el SDK, sirve para los cuatro hosts y no toca el wire.
2. Reiniciar `last_timestamp_us` en los relays al anunciar una resolución nueva.
   Habría que tocar Servidor y Android, y deja el bug vivo en cualquier otro
   receptor (y en las métricas por etapa).
3. Reiniciar la sesión media al cambiar de resolución. Añade un corte visible y
   una IDR nueva con reconexión: peor que no hacer nada para la latencia.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 corrige la causa en el único sitio donde se
  incumplía la condición que ya exigen todos los receptores.
- **Rollout:** misma entrega que CR-188/189/190. La prueba en dispositivo (cambiar
  resolución con el juego en marcha) queda pendiente: no hay teléfono ni ROM en
  este entorno.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-003 1.24.0)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST-0295)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: época del timestamp conservada al recrear el encoder y timestamp estrictamente creciente; TEST-0295 |
