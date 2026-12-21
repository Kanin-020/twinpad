# Change Request (CR) — CR-212 — Twinpad

| | |
|---|---|
| ID | CR-212 |
| Title | Android: «Ajustes de transmisión» debajo de HUD en el drawer |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «En el menu de la izuqierda de la app android cambia el orden, ajuste de transmisión por debajo de hud») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, DES-002 |
| Sections | §11 R29, R30 |
| Current version → new version | SPEC-002 1.37.0 → 1.38.0; DES-002 0.27.0 → 0.28.0 |

## 2. Requested change

**Current:**

```text
Orden del drawer: Ajustes de transmisión (Transporte), Gamepad,
Controles, HUD, Debug.
```

**Proposed / Applied:**

```text
Orden del drawer: Gamepad, Controles, HUD, Ajustes de transmisión
(Transporte), Debug.
```

## 3. Motivation

El owner pide mover «Ajustes de transmisión» (título y sección de
Transporte) por debajo de HUD en el menú izquierdo. Transporte conserva
sus opciones Auto/Bluetooth/LAN, su aviso en vivo, su ID y su persistencia.
No hay cambios de comportamiento ni de wire.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | Sin cambios | none |
| SPEC-002 | yes | R29/R30 fijan el orden con Ajustes de transmisión debajo de HUD | update a 1.38.0 |
| ARCH | no | Sin cambios | none |
| DES-002 | yes | Trazabilidad del layout del drawer | update a 0.28.0 |
| TEST-061 | yes | Comprueba el nuevo orden | update |
| Code | yes | `drawer_settings.xml` reordena bloques; sin lógica nueva | applied |
| Data / migrations | no | Mismas preferencias | none |
| Integrations / contracts | no | Sin cambios | none |

## 5. Options considered

1. **Mover el bloque de Transporte debajo de HUD (elegida).** Cumple el
   pedido literal y conserva el resto de secciones y controles.
2. Do nothing — el menú seguiría mostrando Ajustes de transmisión arriba.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** cambio de orden visual pedido por el owner; no altera
  ajustes ni contrato.
- **Rollout:** misma release; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.38.0)
- [x] Dependent documents updated (DES-002 0.28.0, traceability)
- [x] Tests added/updated (TEST-061)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: Ajustes de transmisión debajo de HUD |
