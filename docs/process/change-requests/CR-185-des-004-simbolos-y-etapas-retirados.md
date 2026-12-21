# Change Request (CR) — CR-185 — Twinpad

| | |
|---|---|
| ID | CR-185 |
| Title | DES-004: retirar los símbolos y etapas del encoder que ya no existen en el adaptador Cemu |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner («Abre el CR de documentación y actualiza DES-004 §12 con los símbolos y etapas que ya no existen») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | DES-004, SPEC-002 |
| Sections | DES-004 §1, §4, §7.5, §7.6, §12; SPEC-002 §11 R26a |
| Current version → new version | DES-004 `1.22.0 → 1.23.0`; SPEC-002 `1.29.0 → 1.30.0` |

## 2. Requested change

**Current (DES-004 §12, filas afectadas):**

```text
| IPC del frame Cemu y encoding Base64URL sin padding | `TwinpadClient::Base64Url` y `FrameLoop` | TEST-065; ... |
| Micrófono ... | `mic.cpp`, `TwinpadClient::PublishMicRequest/FeedMicChunk/ConsumeMicSamples`, ... | TEST-0101... |
| Teclado ... | `...`, `TwinpadClient::PublishKeyboardRequest/FeedKeyboardInput/ConsumeKeyboardInput`, ... | ... |
| IDR inmediata ... | `TwinpadClient::RequestKeyframe` + bucle de lectura, ... | TEST-0113 |
| HUD por etapas ... | `TwinpadClient::FlushVideoMetricsIfDue` ..., `VideoStageStatsCodec`, ... | TEST-0115... |
| Canal media binario ... | ..., `TwinpadClient::ConnectMedia/CloseMedia/SendMediaFrame/SendBytes`, `VideoSendLoop` ... | ... |
```

Y en DES-004 §7.5 las etapas `scale`, `i420_convert`, `hardware_encoder`,
`openh264`, `encode_pipeline`, `base64_json`, `ipc_send`, más
`TwinpadVideoMetrics::BuildStatsLine` y `RestartWindow()`; §7.6 describe al
adaptador serializando AUs y midiendo `base64_json`; §4 asigna a Cemu la
conversión RGB8→YUV SSSE3 y el encoder.

**Proposed:** DES-004 describe solo lo que el adaptador ejecuta tras
CR-182/CR-183/CR-184:

```text
§7.5: el Plugin mide sus etapas de host (`readback_copy`, `readback_ready`,
`pixel_convert`) y los eventos `drc_callback`…`frame_queued`; la conversión,
el escalado, el encoder y el framing son del SDK y no aparecen en la línea.
§12: símbolos reales — `PublishGamePadFrame`, `PublishMicRequest` +
`twinpad_client_mic_pending`, `PublishKeyboardRequest`/`ConsumeKeyboardInput`,
`twinpad_client_request_keyframe` (bucle del SDK), `twinpad_video_metrics::
FlushIfDue`/`BuildStatsLine`, y el canal media del SDK.
```

SPEC-002 R26a pierde la cláusula de reinicio de ventana por recreación del
encoder y la referencia a la etapa `hardware_encoder` del Plugin:

```text
**R26a (CR-147, revisado por CR-185):** ... `HW` es el backend del encoder
vigente que reporta el SDK en el momento del envío. El encoder, el escalado y
la conversión viven en el SDK (CR-182): el Plugin solo aporta sus etapas de
host (`readback_copy`, `readback_ready`, `pixel_convert`) y la línea no
incluye una etapa `hardware_encoder` del Plugin. ...
```

## 3. Motivation

- CR-182 trasladó al SDK el encoder, la conversión RGB→YUV, el escalado, el
  framing media y el canal 8426; CR-183/CR-184 hicieron lo propio con la cola
  del micrófono y el teclado. El adaptador ya no ejecuta esas etapas ni
  conserva esos símbolos.
- Evidencia de código: `integrations/cemu` solo registra
  `READBACK_COPY`, `READBACK_READY` y `PIXEL_CONVERT`; los eventos llegan
  hasta `FRAME_QUEUED`; `Base64Url`, `FeedMicChunk`, `FeedKeyboardInput`,
  `RequestKeyframe`, `RestartWindow`, `ConnectMedia`, `SendMediaFrame` y
  `VideoSendLoop` no existen. TEST-065 quedó `Deprecated`.
- SPEC-002 R26a exigía reiniciar la ventana de métricas al recrear el encoder
  para que `HW` no contradijera la etapa `hardware_encoder`; el adaptador ya
  no emite esa etapa y las recreaciones ocurren dentro del SDK, así que la
  cláusula quedó sin objeto. No cambia el wire ni el comportamiento.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-005 | no | El HUD sigue mostrando `HW`/`E`/`S` y las etapas del host | none |
| SPEC-002 | yes | R26a ya no exige reiniciar la ventana por recreación del encoder del Plugin; `HW` lo reporta el SDK | update (aplicado) |
| ARCH | no | Frontera host → SDK → servidor sin cambios | none |
| DES-004 | yes | §1/§4/§7.5/§7.6/§12 alineadas con el adaptador delgado | update (aplicado) |
| TEST-0258 | no | Sigue cubriendo `BuildStatsLine`/`HudRefreshDue` con la línea actual | none |
| TEST-065, TEST-088, TEST-0150, TEST-0201 | no | Ya figuran `Deprecated` | none |
| Code | no | Los símbolos se retiraron en los commits de limpieza; CR solo documenta | none |
| Data / migrations | no | Sin datos persistidos afectados | none |
| Integrations / contracts | no | Wire sin cambios | none |

## 5. Options considered

1. Actualizar solo §12 — deja §7.5/§7.6 describiendo etapas y símbolos
   inexistentes y R26a sin objeto. **Rechazada.**
2. Actualizar DES-004 y R26a (elegida) — una sola corrección documental,
   sin tocar wire ni código.
3. Reintroducir en Cemu una ventana reiniciable y etapas del encoder para
   satisfacer R26a — duplica telemetría que ya vive en el SDK. **Rechazada.**

## 6. Decision

Opción 2. La línea `video_stage_stats` de Cemu describe únicamente las etapas
del host; el encoder y su telemetría son responsabilidad del SDK. Sin cambio
de wire.

## 7. Execution checklist

- [x] SPEC-002 1.30.0: R26a revisada.
- [x] DES-004 1.23.0: §1, §4, §7.5, §7.6 y §12.
- [x] Traceability: fila de historial de CR-185.
- [x] Índice de CR actualizado.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.0 | 2026-12-10 | Owner + Buffy (agente) | CR creada y aplicada |
