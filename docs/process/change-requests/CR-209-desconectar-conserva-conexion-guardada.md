# Change Request (CR) — CR-209 — Twinpad

| | |
|---|---|
| ID | CR-209 |
| Title | «Desconectar» conserva la conexión guardada; «Olvidar» revoca y borra |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Cuando en la app android se desconecta de un servidor, desaparece de la lista de conexiones guardadas, desconectar no es lo mismo que olvidar») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002 |
| Sections | §6 (fila U4), §11 R24 |
| Current version → new version | 1.35.0 → 1.36.0 |

## 2. Requested change

**Current:**

```text
U4 «Desconectar dispositivo» envía pair_revoke en un socket nuevo,
olvida la vinculación local y cierra la sesión.
R24: «Desconectar dispositivo» envía pair_revoke ... y a continuación
olvida la vinculación local; la UI vuelve a U1.
```

**Proposed / Applied:**

```text
U4 «Desconectar dispositivo» cierra la sesión y vuelve a U1; no envía
pair_revoke ni borra la vinculación local, que permanece en «Conexiones
guardadas» como inactiva.
R24: «Desconectar dispositivo» cierra la sesión sin pair_revoke ni borrar
la vinculación; la conexión queda inactiva y se puede reanudar con
«Conectar». «Olvidar» (fila inactiva) envía pair_revoke best-effort en un
socket nuevo y quita la vinculación local.
```

## 3. Motivation

El owner reporta que al desconectar de un servidor la conexión
desaparece de la lista de conexiones guardadas. Desconectar es cerrar la
sesión actual; olvidar es revocar y borrar la vinculación.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | Mismo requisito de conexión persistente | none |
| SPEC-002 | yes | §6 U4 y R24 redefinen «Desconectar» y «Olvidar» | update a 1.36.0 |
| SPEC-004 | no | Sin cambios de Signature ni de transporte | none |
| DES-002 | no | Mismo ViewModel y controlador de enlaces | none |
| Tests | yes | TEST-0195 y TEST-0219 actualizados; TEST-0312 nuevo | update/add |
| Code | yes | `PairingViewModel.onDisconnectRequested`, `SavedLinksController.forget` | applied |
| Wire | no | `pair_revoke` sigue igual; solo cambia qué acción lo envía | none |

## 5. Options considered

1. **Separar «Desconectar» (cerrar sesión) de «Olvidar» (revocar y borrar) (elegida).** Conserva la conexión guardada y deja la revocación en la acción explícita.
2. Mantener el revoke al desconectar — es justo el comportamiento reportado como error.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el owner distingue cerrar la sesión de olvidar el dispositivo; la UI ya muestra «Desconectar» en la fila activa y «Olvidar» en las inactivas.
- **Rollout:** misma release; sin cambio de wire ni migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.36.0)
- [x] Dependent documents updated (traceability)
- [x] Tests added/updated (TEST-0195, TEST-0219, TEST-0312)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: «Desconectar» conserva la vinculación; «Olvidar» revoca y borra |
