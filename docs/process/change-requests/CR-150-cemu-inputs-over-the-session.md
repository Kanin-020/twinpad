# Change Request (CR) — CR-150 — Twinpad

> Corrección de redacción y un aviso de UI; no cambia el wire, ni la ruta, ni el reparto HID/sesión.

| | |
|---|---|
| ID | CR-150 |
| Title | Cemu recibe los inputs por la sesión, sea LAN o por Bluetooth (SPP), y el drawer lo avisa |
| Type | `Clarification` / `Behavior change` (aviso de UI) |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión: «Debe permitir usar bluetooth para inputs» → «Sí, por SPP al servidor») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-004`, `SPEC-002`, `DES-002` |
| Sections | SPEC-004 §8.3 (Flow/Result) · SPEC-002 §11 R25 (aviso) · DES-002 §12 |
| Current version → new version | SPEC-004 `1.24.0 → 1.24.1` · SPEC-002 `1.19.0 → 1.20.0` |

## 2. Requested change

**Current:**

```text
SPEC-004 §8.3 Flow: «con un receptor que no consume el HID del sistema —el
Plugin Cemu (`game_id` `cemu`) lee los inputs por LAN— y la sesión Linked, la
ruta es LAN aunque el canal BT esté operativo».
SPEC-004 §8.3 Result: «con Cemu los inputs llegan por LAN (el Plugin los
consume) y el BT queda como respaldo sin sesión».
SPEC-002 R25: el aviso del drawer cubre «Bluetooth sin canal operativo»,
«Sin sesión LAN» y «Sin ruta disponible»; con el canal BT HID operativo no
avisa, aunque el receptor no pueda consumir ese HID.
```

**Proposed:**

```text
SPEC-004 §8.3 Flow: «con un receptor que no consume el HID del sistema —el
Plugin Cemu (`game_id` `cemu`) lee el `input_report` que viaja por la sesión—
y la sesión Linked, la ruta es la sesión, sea LAN o el canal SPP de Bluetooth
(SPEC-012), aunque el canal BT HID esté operativo (CR-128/CR-150); sin sesión,
el BT HID sigue siendo la ruta».
SPEC-004 §8.3 Result: «con Cemu los inputs llegan al Plugin por la sesión
(LAN o Bluetooth, según el medio con el que se vinculó)».
SPEC-002 R25: el selector avisa además, con el transporte en Bluetooth y el
plugin seleccionado consumiendo solo el `input_report` de la sesión (Cemu),
que los controles salen por la sesión y que para enviarlos por Bluetooth hay
que vincular por Bluetooth. Con la sesión ya por SPP no se muestra aviso.
```

## 3. Motivation

El owner pidió (2026-11-28) que Bluetooth sirva para los inputs y, al
precisarse el medio, eligió el canal SPP de la sesión hacia el Servidor (el
Plugin Cemu consume el `input_report` del IPC local, no el HID del sistema).

La revisión del código Android detectó que la frase «la ruta es LAN» se leía
como «Cemu nunca usa Bluetooth» y que el drawer callaba en ese caso: con el
canal BT HID operativo no aparecía aviso aunque la sesión viva fuera LAN, de
modo que elegir «Bluetooth» parecía tener efecto cuando no lo tenía. El
comportamiento real ya era correcto —`InputTransport.LAN` significa «por la
sesión», y sobre SPP ese mismo envío viaja por Bluetooth—; faltaba nombrarlo
y avisar.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | no | «los inputs llegan al juego» se cumple por la sesión, en cualquiera de sus medios | none |
| SPEC-004 | yes | §8.3: «LAN» → «la sesión (LAN o SPP)»; sin cambio de política ni de wire | update (1.24.1) |
| SPEC-002 | yes | R25: nuevo caso de aviso cuando el receptor solo consume la sesión | update (1.20.0) |
| SPEC-012 | no | R7 ya deja el control y los inputs en el canal | none |
| ARCH | no | mismos canales y misma frontera | none |
| DES-002 | yes | fila de trazabilidad del aviso y del estado de disponibilidad | update |
| TEST-0225 | yes | el parámetro `preferLan` pasa a `sessionReceiver` (mismo comportamiento) | update |
| TEST-0238 | yes | casos nuevos de Cemu con sesión LAN y con sesión SPP | update |
| Code | yes | `hid/HandoverPolicy`, `pairing/GamepadBtSwitcher`, `pairing/network/BtSessionBridge` (`active`), `pairing/PairingViewModel`, `ui/TransportNotice`, `ui/SettingsDrawerController`, `strings.xml` | aplicado en este CR |
| Data / migrations | no | `transport_mode` no cambia | none |
| Integrations / contracts | no | mismo wire de SPEC-001/SPEC-012 | none |

## 5. Options considered

1. **Nombrar la ruta como «sesión» y avisar cuando la sesión viva es LAN** (elegido): el comportamiento ya entrega los inputs al Plugin por SPP; el usuario ve por qué el HID no se usa.
2. Enviar los inputs por el HID con Cemu: el Plugin no lee el HID del sistema, así que el juego no recibiría nada.
3. Abrir un segundo canal SPP solo para inputs con la sesión viva en LAN: exigiría una segunda sesión y un contrato nuevo; fuera de alcance.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el owner quiere Bluetooth para los inputs de Cemu y el medio elegido es el SPP de la sesión; el código ya lo entrega así, y el hueco era de redacción y de aviso. No se toca la política de una sola ruta por reporte (CR-120) ni el reparto HID/sesión de ADR-009.
- **Rollout:** misma release; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.24.1, SPEC-002 1.20.0)
- [x] Dependent documents updated (DES-002 §12)
- [x] Tests updated (TEST-0225, TEST-0238)
- [x] `testing/traceability.md` rows updated (incluida la tabla de CRs)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied (ktlint, detekt y tests JVM verdes)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto y aplicado por la decisión del owner: inputs de Cemu por la sesión SPP y aviso del drawer |
