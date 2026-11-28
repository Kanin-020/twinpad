# Change Request (CR) — CR-148 — Twinpad

| | |
|---|---|
| ID | CR-148 |
| Title | `Inputs:` de «Métricas avanzadas» rotula el medio real de los `input_report` (sesión SPP o ruta HID de Bluetooth), no el canal LAN por descarte |
| Type | `Bug fix` |
| Status | `Approved` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-002` (R26), `testing/traceability.md` |
| Sections | SPEC-002 §11 R26 |
| Current version → new version | SPEC-002 `1.18.0 → 1.19.0` |

## 2. Requested change

**Current:**

```text
La app derivaba `Inputs:` de `btBridge.isActive`: con la sesión por el canal
SPP de Bluetooth decía `BT` y en cualquier otro caso, con sesión enlazada,
`LAN`. Ignoraba la ruta HID del gamepad (`HandoverPolicy`), que es la que
decide de verdad por dónde sale cada `input_report`.
```

**Proposed:**

```text
`Inputs:` = medio real de los `input_report`: `BT` cuando la sesión enlazada
viaja por el canal SPP de Bluetooth (todo el wire va por BT) o cuando la ruta
del gamepad es el HID de Bluetooth; `LAN` cuando la ruta es la sesión; `—`
sin ninguna ruta. La preferencia del drawer no se rotula: si el canal elegido
no está operativo, se muestra la ruta vigente.
```

## 3. Motivation

El owner elige «Bluetooth» en Transporte y el HUD dice `Inputs: LAN`. Hay dos
causas legítimas que el rótulo no distinguía: la preferencia solo ordena
canales y nunca activa una ruta inexistente (R25, CR-142), y con Cemu el
Plugin consume el `input_report` de la sesión, así que CR-128 fuerza la ruta
LAN aunque el HID de BT esté operativo. Pero además el rótulo tenía un fallo
propio: en una sesión LAN con el HID de BT enviando los reportes decía `LAN`.
El contrato (R26) manda atribuir cada flujo al transporte por el que se manda,
no al canal con el que se abrió la sesión.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | el HUD es diagnóstico | none |
| SPEC-002 | yes | R26 define qué medio rotula `Inputs` | update (1.19.0) |
| DES-002 | no | la ruta del gamepad ya está descrita (CR-059/CR-128/CR-142) | none |
| Wire | no | no cambia ningún mensaje | none |
| Servidor | no | no interpreta este rótulo | none |
| Cemu | no | sigue recibiendo los `input_report` por la sesión | none |
| App Android | yes | `inputsTransport()` pasa a leer `HandoverPolicy` (helper puro `inputsTransportMode`) | este CR |
| TEST | yes | TEST-0259 nuevo (JVM, helper puro) | update |

## 5. Options considered

1. **Dejar el rótulo y explicar la preferencia en el chat** (descartado): el
   rótulo seguiría mintiendo en el caso HID de BT con sesión LAN.
2. **Rotular la preferencia elegida** (descartado): diría `BT` con los inputs
   saliendo por LAN, justo lo contrario de lo que el owner quiere ver.
3. **Derivar el rótulo de la ruta efectiva** (elegido): una función pura que
   combina el canal de la sesión y `HandoverPolicy`, testeable en JVM.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el HUD existe para ver por dónde se manda cada flujo; la
  preferencia es una intención, no un hecho. Con Cemu el resultado sigue
  siendo `LAN` (por diseño de CR-128), pero ahora es un `LAN` que describe el
  camino real.
- **Rollout:** misma release; solo UI.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.0.0 | 2026-11-28 | Owner + Buffy (agente) | Approved: `Inputs:` = ruta real de los `input_report` (SPP o HID de BT), nunca la preferencia |
