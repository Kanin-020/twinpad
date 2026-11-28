# Change Request (CR) — CR-152 — Twinpad

| | |
|---|---|
| ID | CR-152 |
| Title | `SPEC-003` §4.3/§8.4: el suelo de la escalera R10 pasa a 1 000 kbps para no emitir un `bitrate_kbps` fuera de §4.1 |
| Type | `Correction` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Product owner (explicit request to apply CR-152) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-003-video-stream.md` |
| Sections | §4.3 (R10), §8.4 (degradación por congestión) |
| Current version → new version | `1.20.0 → 1.20.1` |

## 2. Requested change

**Current** (§4.3, y la misma frase en §8.4):

```text
Ante ≥ 2 ventanas congestionadas el Servidor baja un rung de la escalera del encoder
[configurado → 1/2 → 1/4 → 1/8 → suelo 500 kbps] reenviando `video_config` con el
nuevo `bitrate_kbps` ...
```

**Proposed:**

```text
Ante ≥ 2 ventanas congestionadas el Servidor baja un rung de la escalera del encoder
[configurado → 1/2 → 1/4 → 1/8 → suelo 1 000 kbps] reenviando `video_config` con el
nuevo `bitrate_kbps` ...
```

(solo cambia el literal del suelo, `500 kbps` → `1 000 kbps`, en §4.3 y en el
flujo §8.4; ni la ventana, ni los umbrales, ni la histéresis, ni la regla de
«nunca por encima del bitrate configurado» cambian.)

## 3. Motivation

Defecto interno del documento, detectado al revisar el código contra SPEC-003 1.20.0:

- §4.1 (CR-146) fija el rango de `video_config.bitrate_kbps` en **1.000–30.000**, con clavado idéntico en Servidor y adaptador.
- §4.3 y §8.4 (texto de CR-058, 1.13.0) siguen ordenando un rung final de **500 kbps**, que el propio §4.1 prohíbe: el Servidor no puede reenviar un `video_config` con 500 sin incumplir su rango normativo.
- El motivo original del suelo 500 era el techo de 800 kbps de la ruta BT de SPEC-013 (CR-145 amplió el rango a 500–30.000 justo por eso). CR-146 retira el túnel de medios por BT y deja los medios siempre por LAN (`media_route: "bt"` = solo control e inputs), así que esa razón ya no existe.
- Evidencia en código: `core::bitrate::LADDER_FLOOR_KBPS`, `VideoConfig::from_env`, `parse_video_config` y `GameRegistry::send_cemu_video_config` se alinearon a 1.000 con esta misma revisión; el test de la escalera es `core::bitrate::tests::ladder_floors_at_1000_kbps_and_never_exceeds_configured` (TEST-0131).

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 | no | el contrato de calidad/degradación no cambia | none |
| SPEC-003 | yes | §4.3/§8.4: literal del suelo de la escalera | update al aprobar (1.20.1) |
| ARCH | no | el Servidor sigue sin transcodificar | none |
| DES-004 | no | la escalera vive en `core::bitrate` | none |
| TEST-0131 | yes | nombre/rango del test de la escalera (`ladder_floors_at_1000_kbps_…`) | row de traza ya actualizada |
| TEST-0132 | no | integración de ventanas → rung; no fija el literal | none |
| Code | yes | ya aplicado: suelo y clamps a 1.000 (`core/src/bitrate.rs`, `server/src/video.rs`, `server/src/main.rs`, `server/src/games.rs`) | none |
| Data / migrations | no | no hay dato persistido con el suelo | none |
| Integrations / contracts | no | wire sin cambios; Cemu/Dusklight solo ven un `bitrate_kbps` válido | none |

## 5. Options considered

1. Subir el suelo del texto a 1 000 kbps — única opción coherente con §4.1 y con el retiro del túnel BT (CR-146).
2. Do nothing — la SPEC seguiría ordenando al Servidor emitir un valor que su propio rango normativo rechaza, y los tests de la escalera quedarían rojos o habría que volver a bajar el suelo (revirtiendo CR-146).
3. Volver §4.1 a 500–30.000 — reintroduce un rango que CR-146 acaba de retirar (hoy ningún cliente lo necesita) y contradice la decisión del owner.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** Alinear el suelo de la escalera R10 con el rango aprobado de `bitrate_kbps` en §4.1; el límite de 500 kbps ya no es necesario tras CR-146.
- **Rollout:** Actualización documental inmediata; sin cambio de wire ni migración.

## 7. Execution checklist

- [x] SPEC-003 §4.3/§8.4 actualizadas (versión 1.20.1, changelog con este CR)
- [x] Documentos dependientes revisados (sin cambios)
- [x] Tests: TEST-0131 ya nombra el suelo de 1 000
- [x] `testing/traceability.md` actualizada (fila TEST-0131 y nota del CR)
- [x] `_index.md` actualizado
- [x] Código aplicado

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto: suelo de la escalera R10 alineado con el rango 1.000–30.000 de §4.1 |
| 0.2.0 | 2026-11-28 | Product owner + Buffy (agente) | Aprobado y aplicado: SPEC-003 1.20.1 actualizada; suelo de R10 a 1 000 kbps |
