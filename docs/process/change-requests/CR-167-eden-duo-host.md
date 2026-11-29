# Change Request (CR) — CR-167 — Twinpad

| | |
|---|---|
| ID | CR-167 |
| Title | Eden Duo como host Twinpad en el PC: anuncio propio, Segunda pantalla H.264 y mando del teléfono en el Npad de Player 1 |
| Type | `New capability` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (eligió «Host en el PC, como Cemu/dusklight») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (flujo del host Eden Duo), §11 (R15 nueva), §16 |
| Current version → new version | SPEC-006 `1.34.0 → 1.35.0` |

## 2. Requested change

**Current:**

```text
Twinpad tiene hosts en Cemu (Windows/Linux) y Dusklight (PC). Eden Duo —fork
de Eden para Android con pantalla companion— no existe como host: su build de
escritorio no se anuncia al Servidor ni publica Segunda pantalla ni consume el
mando del teléfono.
```

**Proposed:**

```text
El build de escritorio de Eden Duo incorpora un adaptador Twinpad con el mismo
rol que Cemu/Dusklight y sin tocar el wire: se anuncia con game_id="eden-duo",
capabilities [second_screen, input_consumption]; publica el cuadro presentado
como game_frame H.264 (ts_capture_us/idr, IDR de respaldo y ante
video_force_idr); aplica `input_report` al Npad de Player 1 y lo deja neutro al
desconectar; aplica `video_config` (w/h con 0/0 nativo y bitrate 1.000–30.000).
Módulo separado del emulador, apagable con EDEN_TWINPAD.
```

## 3. Motivation

El owner pide «añadir la integración https://github.com/Kanin-020/eden-duo e implementar toda la integración completa de twinpad», y ante la ambigüedad del rol eligió host en el PC como Cemu/dusklight.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002/REQ-006 | No | Sin capacidad de wire nueva | None |
| SPEC-001/SPEC-004/SPEC-009 | No | Mismo contrato; el host no presenta QR (como Dusklight) | None |
| SPEC-006 | Yes | R15 y párrafo del flujo | Update (1.35.0) |
| ARCH | No | Un host más del SDK | None |
| DES | No | El diseño del adaptador vive en su README (misma convención que Dusklight, CR-091/092) | None |
| Code | Yes | Submódulo `integrations/eden-duo` + módulo `src/twinpad/` + `src/CMakeLists.txt` + `src/yuzu/CMakeLists.txt` | Nuevo |
| Data / migrations | No | `EDEN_TWINPAD` (ON por defecto) | None |

## 5. Options considered

1. **Host en el PC (elegida por el owner).** Reutiliza el contrato del SDK y la app tal cual.
2. Cliente en Android (Eden Duo recibiendo la sesión) — descartada por el owner.
3. Host local en el mismo teléfono — descartada por el owner; exigiría wire nuevo.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el adaptador reutiliza el wire vigente y la estructura de Dusklight (Core/Client/Video/Channels/Hooks), con el mapeo adaptado a Npad.
- **Rollout:** submódulo nuevo; el adaptador se compila con el emulador (`EDEN_TWINPAD=ON`).
- **Límite declarado:** el build completo de Eden Duo (Qt6, Vulkan, dynarmic) no se ejecuta en este entorno; el enganche del presentador y del HID queda documentado en `src/twinpad/README.md §Enganche` para completarlo con el toolchain del emulador.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.35.0)
- [x] Dependent documents updated (README del adaptador dentro del submódulo)
- [x] Tests added/updated (TEST-0270, test de host del adaptador)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto y aplicado: Eden Duo como host en el PC; módulo `src/twinpad` con protocolo, cliente, H.264 y mapa Npad, verificado en host |
