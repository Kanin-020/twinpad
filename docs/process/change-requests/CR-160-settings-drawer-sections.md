# Change Request (CR) — CR-160 — Twinpad

| | |
|---|---|
| ID | CR-160 |
| Title | Android: reorganizar las secciones del drawer de ajustes |
| Type | Clarification |
| Status | Applied |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (solicitud explícita) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, DES-002 |
| Sections | SPEC-002 §11 R29; DES-002 §12 |
| Current version → new version | SPEC-002 1.23.0 → 1.24.0; DES-002 0.18.0 → 0.19.0 |

## 2. Requested change

**Current:** el drawer muestra Escalado antes de Transporte y no presenta Controles, Gamepad y HUD como secciones principales distintas.

**Proposed:** dentro de Ajustes de transmisión, mostrar resolución, Transporte y luego Escalado. A continuación, presentar las secciones Controles, Gamepad, HUD y Debug, en ese orden. El slider de volumen local pertenece a Gamepad. Mantener los controles, valores, preferencias y su comportamiento sin cambios.

## 3. Motivation

Solicitud del owner: «Ajuste del slider de menu», «Intercambair taransporte con escalado de pantalla», crear las secciones «controles» y «gamepad y HUD»; aclaración: «Volumen va a la sección de gamepad».

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ | No | Organización visual del drawer; no cambia capacidad | None |
| SPEC-002 | Yes | Define orden y agrupaciones | R29 en SPEC-002 1.24.0 |
| ARCH | No | Sin cambio de límites | None |
| DES-002 | Yes | Documenta el orden del layout | Actualizar DES-002 |
| TEST-061 | Yes | Añadir aserciones de orden y pertenencia del volumen | Extender test instrumentado existente |
| Code | Yes | Reordenar vistas del XML conservando sus IDs | Ajuste de layout y string de Gamepad |
| Data / migrations | No | Preferencias intactas | None |
| Integrations / contracts | No | Sin cambio de wire o integración | None |

## 5. Options considered

1. Reordenar y agrupar las vistas existentes — coincide con la petición y no altera comportamiento.
2. Do nothing — mantiene el orden actual y deja mezcladas las secciones solicitadas.

## 6. Decision

- **Outcome:** Approved / Applied
- **Rationale:** el owner solicitó directamente el nuevo orden y confirmó que el volumen pertenece a Gamepad. La implementación solo reorganiza el drawer; las preferencias y lógica se conservan.
- **Rollout:** mismo cambio de UI, sin migración.

## 7. Execution checklist

- [x] SPEC-002 actualizado a 1.24.0 con R29
- [x] DES-002 actualizado
- [x] TEST-061 actualizado y matriz de trazabilidad registrada
- [x] Índice de CR actualizado
- [x] Layout Android actualizado; verificación de compilación reportada al completar

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto, aprobado y aplicado a solicitud del owner |
