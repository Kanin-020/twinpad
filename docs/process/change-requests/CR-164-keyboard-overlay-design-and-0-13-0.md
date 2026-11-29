# Change Request (CR) — CR-164 — Twinpad

| | |
|---|---|
| ID | CR-164 |
| Title | Android y Servidor 0.13.0 y rediseño visual del teclado de la sesión |
| Type | Clarification |
| Status | Applied |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (solicitud explícita) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | DES-002 |
| Sections | DES-002 §12 |
| Current version → new version | DES-002 0.22.0 → 0.23.0 |

## 2. Requested change

**Current:** la app Android declara `versionName 0.12.0` / `versionCode 1200` y el workspace Rust declara `0.12.0`. El overlay del teclado de la sesión (`keyboard_overlay`) usa como fondo el tapete `bg_table_logo` (degradado con el logo de la app), un `EditText` con el subrayado por defecto y dos botones llenos idénticos (Cancelar y Aceptar), sin márgenes ni jerarquía visual.

**Proposed:**

1. Versión visible **0.13.0** en Android (`versionCode 1300`) y en el workspace Rust (`Cargo.toml`/`Cargo.lock`: `twinpad-core`, `twinpad-server`, `twinpad-sdk`, `twinpad-capture`, `twinpad-config-loader`).
2. El overlay del teclado pasa a ser una tarjeta de la interfaz, con los tokens de DESIGN.md:
   - panel Charcoal Panel (`#0F1219`) con borde Slate Edge de 1 px y radio 16 dp, márgenes de 12 dp y ancho máximo 560 dp;
   - campo de texto Ink Surface con borde Slate Edge y radio 12 dp, texto Frost, pista Misted Slate y alto mínimo 48 dp;
   - acciones con jerarquía: «Cancelar» con estilo de contorno y «Aceptar» con el estilo lleno, separadas 8 dp y con el mismo alto.

Solo cambia la presentación: IDs, comportamiento del IME, envío de `keyboard_input` y el wire permanecen intactos.

## 3. Motivation

Solicitud del owner: «Tambien al server, tambien necesito otro ajuste: EL teclado no me gusta el diseño hazlo mas bonito». El overlay era el único panel de la sesión que no seguía los tokens de DESIGN.md y se leía como una franja pegada al vídeo.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ | No | Sin cambio de capacidad | None |
| SPEC-002 | No | R27 describe comportamiento; la presentación vive en DES-002 | None |
| ARCH | No | Sin cambio de límites | None |
| DES-002 | Yes | Documenta la presentación del overlay | Actualizar a 0.23.0 |
| TEST-XXX | No | Sin cambio de comportamiento que testear; el layout ya se infla en la app | None |
| Code | Yes | `fragment_session.xml`, dos drawables nuevos, manifiestos de versión | `fragment_session.xml`, `res/drawable/bg_keyboard_{panel,field}.xml`, `build.gradle.kts`, `Cargo.toml`, `Cargo.lock` |
| Data / migrations | No | Sin preferencias nuevas | None |
| Integrations / contracts | No | Sin cambio de wire | None |

## 5. Options considered

1. Reutilizar `bg_hud_chip` y los estilos existentes con márgenes y jerarquía de botones — mínimo cambio, pero el chip del HUD está pensado para textos cortos, no para un formulario.
2. Crear dos drawables propios (`bg_keyboard_panel`, `bg_keyboard_field`) con los mismos tokens — panel y campo con radios distintos y lectura clara sobre el vídeo.
3. Do nothing — el overlay sigue fuera del lenguaje visual del resto de la app.

## 6. Decision

- **Outcome:** Approved / Applied (opción 2)
- **Rationale:** el owner pidió mejorar el diseño del teclado; se usan los tokens ya aprobados en DESIGN.md (Charcoal, Ink Surface, Slate Edge, Frost/Misted Slate, radios 12/16 dp) sin introducir colores ni dependencias nuevas.
- **Rollout:** misma entrega 0.13.0; sin migración.

## 7. Execution checklist

- [x] DES-002 actualizado a 0.23.0
- [x] Código y recursos Android actualizados; sin cambios de comportamiento
- [x] Versiones 0.13.0 en `android/app/build.gradle.kts`, `Cargo.toml` y `Cargo.lock`
- [x] Fila de trazabilidad e índice de CR actualizados
- [x] Compuertas del repo ejecutadas al completar

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto, aprobado y aplicado a solicitud del owner |
