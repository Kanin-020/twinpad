# Change Request (CR) — CR-217 — Twinpad

| | |
|---|---|
| ID | CR-217 |
| Title | RetroArch emite `video_stage_stats` con la etapa `pixel_convert` |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Haz las correcciones», tras el diagnóstico de «Métricas avanzadas» sin datos) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `integrations/retroarch/twinpad/README.md`, `docs/integrations/compatibility.md` (referencia no normativa), `docs/testing/traceability.md` |
| Sections | Notas de estado, referencia del plugin |
| Current version → new version | compatibilidad `0.2.12 → 0.2.13` |

## 2. Requested change

**Current:**

```text
El plugin de RetroArch no envía `video_stage_stats`. Aunque el Servidor
declara el mensaje para RetroArch y el SDK expone
`twinpad_client_build_stats_line`, el HUD «Métricas avanzadas» del teléfono
queda en «—» (sin etapas ni HW/E/S) mientras RetroArch emite vídeo.
```

**Proposed / Applied:**

```text
El plugin de RetroArch mide su conversión/recorte RGBA (`pixel_convert`) y
envía `video_stage_stats` cada ≤1 s con `window_ms:5000`, `hw` del encoder
vigente, geometría E/S del frame publish y las etapas de la última ventana
cerrada; sin eventos propios (events vacío). La línea usa el serializador del
SDK y no cambia el wire.
```

## 3. Motivation

El owner reportó que «Métricas avanzadas» no mostraba datos en RetroArch.
SPEC-002 R26/R26a ya exige que el Plugin reenvíe `hw`/`E`/`S` cada ≤1 s y que
la ventana declare sus etapas; RetroArch simplemente no implementaba ese
envío. `Audio: —` sigue siendo lo esperado en RetroArch porque su manifiesto
tiene `gamepad_audio: not_compatible`.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | R26/R26a ya definen el comportamiento; no se cambia el contrato | none |
| Tests | yes | TEST-0318 (ventana, `pixel_convert`, geometría, cadencia y línea del SDK) | added |
| Code | yes | `integrations/retroarch/twinpad/src/Channels/TwinpadMetrics.*`, `src/TwinpadModule.cpp`, `CMakeLists.txt` | applied |
| Data / migrations | no | Sin datos | none |
| Integrations / contracts | no | El wire no cambia; el Servidor ya declara `video_stage_stats` para RetroArch | none |

## 5. Options considered

1. **Agregar `pixel_convert` en el plugin y serializar con el SDK (elegida).** Muestra etapas reales de la copia/recorte de RetroArch y HW/E/S con la cadencia que exige R26a.
2. Inventar etapas de encoder/readback en el plugin — R26a las reserva al SDK/Cemu; sería datos falsos.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** pedido directo del owner; completa la implementación de SPEC-002 R26/R26a en RetroArch sin tocar el wire.
- **Rollout:** misma release; el plugin reconstruido empieza a emitir la línea al conectar.

## 7. Execution checklist

- [x] Target document(s) updated (README del plugin y compatibilidad 0.2.13)
- [x] Dependent documents updated (`docs/testing/traceability.md`)
- [x] Tests added/updated (TEST-0318)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied en árbol de trabajo (sin commit)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened + applied: `video_stage_stats` en RetroArch |
