# Change Request (CR) — CR-186 — Twinpad

| | |
|---|---|
| ID | CR-186 |
| Title | Cemu: la aceleración H.264 por hardware deja de ser una preferencia y pasa a ser la única ruta |
| Type | Behavior change |
| Status | Applied |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-11 |
| Decided | 2026-12-11 |
| Decided by | Product owner (chat: «Ya no quiero dar la opción de usar o no aceleración por hardware, es la única opción y comportamiento por defecto») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-003, DES-004, ARCH, traceability |
| Sections | SPEC-003 §1/§4.3; DES-004 §1/§3; ARCH §5 |
| Current version → new version | SPEC-003 `1.21.0 → 1.22.0`; DES-004 `1.23.0 → 1.24.0`; ARCH `1.3.0 → 1.3.1` |

## 2. Requested change

**Current:**

```text
SPEC-003 §4.3: «La preferencia persistente local `twinpad_hardware_acceleration`
(false por defecto) habilita el intento de un encoder hardware disponible; [...]
El cambio de preferencia se aplica en el siguiente frame/configuración vigente.»

DES-004 §3: «`twinpad_hardware_acceleration`: preferencia persistente Cemu, true
por defecto.»
```

La GUI de Cemu ofrece el checkbox «Aceleración por hardware (H.264)» y persiste
la clave `twinpad_hardware_acceleration`.

**Proposed:**

```text
SPEC-003 §4.3: «Cemu intenta siempre un encoder hardware disponible; no existe
preferencia local ni opción de GUI para desactivarlo. Si no hay backend
utilizable, incumple el contrato AVC o falla la codificación, Cemu reinicia con
OpenH264 CPU sin alterar las dimensiones ni el FPS configurados.»

DES-004 §3: se elimina `twinpad_hardware_acceleration` del modelo y de la
persistencia; el adaptador no expone ninguna preferencia de encoder.
```

- Se retira el checkbox «Aceleración por hardware (H.264)» del diálogo de
  Configuraciones de Cemu.
- Se dejan de leer y escribir `twinpad_hardware_acceleration`; las configs
  existentes que aún la contengan se ignoran sin migración.
- `TwinpadClient` no envía ninguna preferencia al SDK: el SDK ya intenta
  hardware por defecto y conserva el fallback OpenH264 obligatorio por
  SPEC-003 §4.3.
- El estado `hardware_encoder_active` y el indicador `HW` del HUD se mantienen:
  informan qué backend está codificando, no son una opción.

## 3. Motivation

Petición directa del owner: la aceleración por hardware no debe ser una decisión
del usuario. El fallback CPU se conserva porque es una garantía de
disponibilidad del contrato, no una alternativa elegible por la GUI.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004/REQ-006 | no | Siguen exigiendo stream H.264 y fallback disponible | none |
| SPEC-003 | yes | §1 y §4.3 describen la preferencia opt-in | update |
| ARCH | yes | §5 lista `twinpad_hardware_acceleration` como dato persistente | update |
| DES-004 | yes | §1 y §3 describen la preferencia desactivable | update |
| TEST-082 | yes | La descripción hablaba de la preferencia apagada por defecto; pasa a describir el intento hardware fijo y el fallback | update |
| Code | yes | Cemu (`MainWindow`, `wxCemuConfig`, `TwinpadClient`); sin cambio en el SDK | applied |
| Data / migrations | no | La clave antigua se ignora y deja de escribirse | none |
| Integrations / contracts | no | Wire y ABI del SDK sin cambios | none |

## 5. Options considered

1. Ocultar el checkbox pero mantener la preferencia — deja una opción invisible y
   configurable que contradice la decisión del owner.
2. Fijar hardware siempre, con fallback CPU obligatorio — cumple la petición sin
   romper equipos sin backend utilizable.
3. Eliminar también el fallback OpenH264 — rompe SPEC-003 §4.3 y deja sin vídeo
   a los hosts sin encoder hardware.

## 6. Decision

- **Outcome:** Approved.
- **Rationale:** El owner pidió una única ruta de codificación. El intento
  hardware pasa a ser fijo; el fallback CPU sigue siendo una garantía del
  contrato, no una preferencia de usuario.
- **Rollout:** misma release; sin migración de datos.

## 7. Execution checklist

- [x] Código aplicado: checkbox, clave de config y setter retirados
- [x] SPEC-003 actualizado y versión 1.22.0
- [x] DES-004 actualizado y versión 1.24.0
- [x] ARCH actualizado y versión 1.3.1
- [x] TEST-082 actualizado en la matriz
- [x] Índice de CRs actualizado
- [x] Build de Cemu y test del SDK en verde

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-11 | Owner + Buffy (agente) | Abierto y aplicado con la petición del owner |
