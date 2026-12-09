# Change Request (CR) — CR-172 — Twinpad

| | |
|---|---|
| ID | CR-172 |
| Title | Eden Duo: el keyframe de respaldo se cumple por reloj, no por número de frames |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-01 |
| Decided | 2026-12-01 |
| Decided by | Owner («0 fps revisa que pasa pantalla en negro») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (párrafo del host Eden Duo), §11 (R15) |
| Current version → new version | SPEC-006 `1.38.0 → 1.39.0` |

## 2. Requested change

**Current (R15, CR-167…CR-171):**

```text
Publica siempre la Segunda pantalla del juego como `game_frame` con `fmt:"h264"`
(Annex B, SPS/PPS por IDR, `ts_capture_us`/`idr`, keyframe de respaldo cada ~2 s)
...
**Mantiene vivo el stream**: si el lienzo no cambia durante más de 100 ms ... reenvía
el último lienzo ...
```

**Proposed:**

```text
Publica siempre la Segunda pantalla del juego como `game_frame` con `fmt:"h264"`
(Annex B, SPS/PPS por IDR, `ts_capture_us`/`idr`, keyframe de respaldo cada ~2 s
**de reloj de pared**, no cada N frames)
...
... y un `video_force_idr` de reconexión no espera a un cambio de contenido.
El plazo del respaldo de keyframe se cumple aunque el juego dibuje poco: el Servidor
solo anuncia `stream_start` —y el relay media solo entrega su primera access unit—
cuando ve un IDR, así que un plazo medido en frames dejaría al teléfono en negro
decenas de segundos en el título, los menús y la pausa, donde el lienzo cambia
a 1–9 fps.
```

## 3. Motivation

El owner reporta «0 fps», pantalla negra y el caso de fuera de carrera/pausa. La
reproducción en vivo (Eden + Servidor + teléfono por adb) muestra:

1. El Servidor solo anuncia `stream_start` cuando la AU más reciente tiene
   `idr=Some(true)` (`server/src/video.rs`), y `handle_media_client`
   (`server/src/media.rs`) solo reenvía la primera AU de una conexión media nueva
   mientras `last_fn` es `None` y la AU es IDR. Es decir: **sin IDR no hay vídeo**,
   por mucho que la conexión media esté abierta (el HUD del teléfono marca
   `0 fps recibidos · 0.0 Mbps` y el lienzo queda negro).
2. El adaptador de Eden solo pedía IDR al conectar (`mForceIdr`), con
   `video_force_idr` (que el Servidor hoy dirige solo a Cemu) y por el intra-period
   del encoder: `uiIntraPeriod = 60`, es decir **cada 60 frames**, no cada 2 s.
3. En el título, los menús y la pausa el lienzo del mod cambia a 1–9 fps (y por CR-171
   la repetición del lienzo solo empuja el frame ya codificable a ese ritmo). 60
   frames son entre 7 y 60 segundos: el teléfono que entra a la sesión con el juego
   en marcha se queda en negro hasta el siguiente keyframe. Medido con el teléfono:
   `join` a los +3,3 s del arranque y primer frame a los +0,8 s del join solo después
   de este cambio; antes el negro duraba decenas de segundos.

R15 ya prometía «keyframe de respaldo cada ~2 s»: el código medía frames, no reloj.
No se cambia comportamiento del contrato, se cumple el que ya estaba escrito.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | Misma Segunda pantalla; sin campos nuevos | None |
| SPEC-003 | No | `stream_start`/relay y su gate de IDR quedan igual | None |
| SPEC-006 | Yes | §7 y R15 (texto del host Eden Duo) | Update (1.39.0) |
| Wire / Servidor | No | Ni campos ni mensajes nuevos; el Servidor no cambia | None |
| Code | Yes | `integrations/eden-duo`: `Core/TwinpadKeyframes.h` y el punto de codificación de `Client/TwinpadClient.cpp` | ~40 líneas |
| Tests | Yes | TEST-0278 (host) | Add |

## 5. Options considered

1. **Respaldo por reloj (elegida).** Un planificador puro (`KeyframeScheduler`) pide
   IDR cada 2 s de `steady_clock`, independiente del ritmo del juego; el primer
   frame también lo pide. A 60 fps son ~1 IDR cada 120 frames, menos que los 60
   frames de `uiIntraPeriod`, así que no sube el bitrate en carrera.
2. Bajar `uiIntraPeriod` a, p. ej., 6 frames: a 1–9 fps seguirían siendo hasta 6 s de
   negro, y a 60 fps multiplicaría los IDR por diez.
3. Que el Servidor mande `video_force_idr` a todos los plugins al entrar una conexión
   media: es el arreglo «definitivo», pero cambia el Servidor y el reparto actual
   (hoy solo Cemu recibe ese mensaje), fuera del alcance de este adaptador.
4. No hacer nada: el teléfono sigue negro al entrar con el juego ya en marcha.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el código pasa a cumplir el plazo que R15 ya fija, sin tocar el wire,
  el Servidor ni el pipeline de captura. La opción 3 queda anotada como mejora
  futura del Servidor (no se implementa aquí).
- **Rollout:** mismo release del adaptador; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.39.0, changelog con CR-172)
- [x] Tests added/updated (TEST-0278)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (submódulo `integrations/eden-duo`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-01 | Owner + Buffy (agente) | Abierto y aplicado: keyframe de respaldo por reloj (≤2 s) en el adaptador de Eden Duo |
