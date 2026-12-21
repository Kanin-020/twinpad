# Change Request (CR) — CR-225 — Twinpad

| | |
|---|---|
| ID | CR-225 |
| Title | Recuperación de IDR en Android/encoder hardware y VRAM en métricas de Windows |
| Type | `Bug fix` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (reportó: «El video se queda bloqueado al poco rato de empezar», «Tengo que cerrar y abrir la app android para que vuelva a funcionar» y «vram fps temp cpu y temp gpu no se muestran en el de metricas o los datos no llegan») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-003`, `SPEC-006`, `SPEC-010`, `DES-005`, `docs/engineering/guidelines.md`, `docs/specs/_index.md`, `docs/testing/traceability.md` |
| Sections | SPEC-003 §5/§14/R3 y changelog; SPEC-006 §4 (`host_metrics`) y changelog; SPEC-010 W11 y changelog; DES-005 §1/W11 y changelog; ENG §4/§13 |
| Current version → new version | SPEC-003 `1.24.0 → 1.25.0`; SPEC-006 `1.58.0 → 1.59.0`; SPEC-010 `0.11.0 → 0.12.0`; DES-005 `0.8.0 → 0.9.0`; ENG `0.1.3 → 0.1.4` |

## 2. Requested change

**Current:**

```text
Android descarta P-frames hasta una IDR cuando detecta un hueco de fn o
cuando se desborda el backlog del decoder, pero no pide una IDR al host.
El encoder hardware confía en `gop_size`, que AMF ignora en este equipo,
así que no llegan IDR periódicas y la imagen queda congelada hasta
reconectar la app.

SPEC-006/SPEC-010 (CR-224) omiten VRAM y temperaturas en Windows.
```

**Proposed:**

```text
SPEC-003: cuando el decoder Android entra en espera de IDR por hueco o
  desbordamiento, la app reenvía el `video_config` vigente (con un máximo
  de un pedido por segundo) para que el servidor solicite
  `video_force_idr`; el encoder hardware emite además una IDR de respaldo
  cada 120 frames si el backend no cumple su GOP. Wire sin cambios.
SPEC-006 §4: en Windows la VRAM se informa como par usado/total en MiB
  con PDH `\GPU Adapter Memory(*)\Dedicated Usage` y el tamaño del
  adaptador en el Registro del driver; temperaturas siguen «sin dato».
SPEC-010 W11: la VRAM ya no se omite en Windows; temperaturas siguen
  «sin dato» y FPS sigue viniendo del Plugin.
TEST-0335 (política de throttle del pedido de IDR).
```

## 3. Motivation

El owner reportó que el video se congela a poco de empezar y solo vuelve
al reabrir la app, y que VRAM/FPS/temperaturas no aparecen en métricas.
El congelamiento coincide con el gate de espera de IDR del decoder sin
pedido de IDR ni IDR periódica efectiva del backend AMF. La VRAM sí tiene
una fuente nativa en Windows (PDH + Registro del driver); las temperaturas
no tienen API estándar sin permisos elevados ni software externo.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 / REQ-004 / REQ-006 | No | Sin cambios de wire ni de contrato de pairing/SDK | None |
| SPEC-003 | Yes | §5/§14/R3 precisan el pedido de IDR desde Android y la IDR de respaldo hardware | Update (1.25.0) |
| SPEC-006 | Yes | §4 precisa la fuente Windows de VRAM; temperaturas siguen omitidas | Update (1.59.0) |
| SPEC-010 | Yes | W11: VRAM disponible en Windows; temperaturas omitidas | Update (0.12.0) |
| DES-005 | Yes | `host_metrics.rs` consulta PDH de VRAM y el Registro del adaptador | Update (0.9.0) |
| ENG §4/§13 | Yes | Declara la lectura del Registro del driver dentro de la frontera FFI existente | Update (0.1.4) |
| Code | Yes | `client-sdk/.../TwinpadH264.cpp`, `android/.../PairingMediaSession.kt`, `android/.../H264SurfaceDecoder.kt`, `android/.../KeyframeRequestPolicy.kt`, `server/src/host_metrics.rs` | Applied |
| Tests | Yes | TEST-0335 (`KeyframeRequestPolicyTest.first_request_passes_and_repeats_are_throttled`); TEST-0334 sigue cubriendo el sampler Windows | Added; test Android pendiente de compilar en CI; sampler Windows pasado |
| Integrations / contracts | No | Wire sin cambios | None |

## 5. Options considered

1. **Pedir IDR desde Android + IDR periódica hardware + VRAM por PDH/Registro (elegida).**
   Recupera el video en menos de un segundo en builds nuevas y da una
   red de seguridad de 2 s con la APK ya instalada; la VRAM usa APIs
   nativas ya declaradas en la frontera FFI.
2. **Solo corregir el GOP de AMF.** Depende del backend y no cubre el
   desbordamiento del backlog ni los huecos del decoder.
3. **Leer temperaturas por WMI.** Requiere permisos de administrador y en
   este equipo devuelve acceso denegado; se dejan «sin dato».
4. **Añadir librerías externas de sensores.** Dependencia y riesgo nuevos
   para un gauge de diagnóstico; fuera de alcance.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el pedido de IDR con throttle y la IDR hardware de
  respaldo eliminan el congelamiento permanente; la VRAM Windows se
  reporta con datos reales y las temperaturas permanecen «sin dato» sin
  inventar valores.
- **Rollout:** misma iteración.
- **Límite declarado:** no hay JDK/Android SDK en el equipo del agente,
  así que la APK Android no se recompiló aquí; el test Kotlin TEST-0335 se
  añade para CI. Las temperaturas CPU/GPU no se pueden leer en este
  Windows sin permisos elevados o software externo. El servidor release y
  `Cemu_release.exe` se compilaron y enlazaron; la prueba visual en el
  teléfono queda pendiente.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-003 1.25.0, SPEC-006 1.59.0, SPEC-010 0.12.0)
- [x] Dependent documents updated (DES-005 0.9.0, ENG 0.1.4, índices)
- [x] Tests added/updated (TEST-0335)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code applied in the `windows` branch
- [x] Builds locales: servidor release y Cemu Release enlazados; Android pendiente de CI

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: pedido de IDR en Android con throttle, IDR hardware cada 120 frames y VRAM Windows por PDH/Registro; TEST-0335 |
