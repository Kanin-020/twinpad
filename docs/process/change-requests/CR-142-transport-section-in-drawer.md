# Change Request (CR) — CR-142 — Twinpad

| | |
|---|---|
| ID | CR-142 |
| Title | Sección «Transporte» en el drawer de ajustes (Auto / Bluetooth / LAN) |
| Type | `New behavior` |
| Status | `Approved` |
| Author | Buffy (agente) |
| Created | 2026-11-27 |
| Decided | 2026-11-27 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-002`, `SPEC-004`, `DES-002` |
| Sections | SPEC-002 §5, §11 (nueva R25), §16 · SPEC-004 §8.3 · DES-002 §12 |
| Current version → new version | SPEC-002 `1.15.0 → 1.16.0` · SPEC-004 `1.22.0 → 1.23.0` · DES-002 `0.14.0 → 0.15.0` |

## 2. Requested change

**Current:**

```text
SPEC-002 §5/§11: el drawer lateral (R12, R15–R19, R21, R22) reúne los
ajustes de transmisión: resolución, escalado, volumen de audio, HUD,
controles y distribución. No existe ninguna preferencia de transporte en
la app: la ruta del gamepad la decide sola HandoverPolicy (SPEC-004 §8.3)
según el receptor y el estado del canal BT HID.
```

**Proposed:**

```text
SPEC-002 §5 (Outputs) + §11 R25: el drawer de ajustes gana al principio la
sección «Transporte» con tres opciones: Auto, Bluetooth y LAN. El resto de
los ajustes del drawer no cambia de sitio ni de comportamiento.

R25: «Transporte» es una preferencia local persistente (`transport_mode`,
default Auto). Auto conserva la política vigente de SPEC-004 §8.3.
Bluetooth prefiere el canal BT HID cuando está operativo y cae a LAN con
sesión viva cuando no lo está. LAN prefiere la sesión LAN con sesión viva
y cae a BT cuando no hay sesión. El selector nunca cambia la ruta del
mando virtual del Servidor (CR-130) ni activa una ruta sin canal
operativo: sin ruta disponible los controles no envían (H0).

Bajo el selector, el drawer avisa cuando el transporte elegido no tiene
canal operativo: «Bluetooth sin canal operativo: los controles salen por
la sesión LAN», «Sin sesión LAN: los controles salen por Bluetooth» o
«Sin ruta disponible». Auto sólo avisa si no hay ninguna ruta. El aviso
se actualiza en vivo con el estado de los canales.

SPEC-004 §8.3: la ruta de cada `input_report` respeta la preferencia de
transporte de SPEC-002 R25 (Auto/Bluetooth/LAN) dentro de la política
existente; el mando virtual del Servidor sigue teniendo prioridad.
```

## 3. Motivation

Petición del owner: poder elegir el transporte del gamepad desde los ajustes en vez de depender sólo de la heurística de HandoverPolicy, y ver en el momento si la opción elegida no tiene canal. (Primera iteración con un botón y un modal; el owner pidió después dejar el sidebar como estaba y añadir allí la sección, así que el modal se retiró antes de aplicar nada más.)

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | la vinculación no cambia | none |
| REQ-003 | no | los inputs siguen llegando por una sola ruta | none |
| SPEC-002 | yes | §5 y nueva R25: sección de transporte en el drawer + aviso | update (1.16.0) |
| SPEC-004 | yes | §8.3: la preferencia de transporte entra en la política de ruta | update (1.23.0) |
| ARCH | no | mismas fronteras UI/ViewModel/HID | none |
| DES-002 | yes | el drawer gana la sección de transporte | update (0.15.0) |
| ADR-009 / ADR-002 | no | no se toca el reparto HID / LAN (la fase RFCOMM es CR-143/ADR-011) | none |
| TEST-0225 | yes | casos nuevos de la preferencia de transporte | update |
| TEST-0237 | new | sección: persistencia y efecto Auto/Bluetooth/LAN en la ruta | add row |
| TEST-0238 | new | aviso cuando el transporte elegido no tiene canal operativo | add row |
| Code | yes | `drawer_settings.xml`, `SettingsDrawerController`, `TransportNotice`, `AndroidSettingsStore`, `HandoverPolicy`, `GamepadBtSwitcher`, `PairingViewModel`, `PairingActivity`, `strings.xml` | ~200 líneas |
| Data / migrations | yes | clave nueva `transport_mode`; ausente → Auto (sin migración) | ninguna |
| Integrations / contracts | no | wire intacto | none |

## 5. Options considered

1. **Sección «Transporte» dentro del drawer existente** — petición del owner; no cambia la navegación ni duplica superficies.
2. Botón en el drawer que abra un modal con los ajustes de transmisión — implementado primero y retirado: el owner pidió no tocar el sidebar.
3. Selector de transporte que además transporte medios por Bluetooth (RFCOMM) — exige canal de datos nuevo en Android y Servidor Linux; va en CR-143/ADR-011, fuera de este CR.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el owner quiere el selector en el sidebar tal como está, sin reorganizar los ajustes; la preferencia se apoya en la política de ruta existente, así que tiene efecto observable sin inventar transporte nuevo, y el aviso evita que una opción sin canal parezca operativa. El reparto actual de medios (video/audio por LAN, ADR-002/ADR-009) queda intacto; los medios por BT son la fase de CR-143.
- **Rollout:** misma release; sin migración (clave ausente = Auto).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.16.0, SPEC-004 1.23.0)
- [x] Dependent documents updated (DES-002 0.15.0)
- [x] Tests added/updated (TEST-0225 ampliado, TEST-0237 y TEST-0238 nuevos)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-27 | Buffy (agente) | Abierto y aprobado por petición directa del owner: botón + modal de ajustes avanzados de transmisión con selector de transporte |
| 0.2.0 | 2026-11-27 | Buffy (agente) | R25: aviso cuando el transporte elegido no tiene canal operativo, actualizado en vivo; TEST-0238 |
| 0.3.0 | 2026-11-27 | Buffy (agente) | El owner pide dejar el sidebar como estaba: se retira el modal y los ajustes de transmisión vuelven al drawer, con la sección «Transporte» (y su aviso) dentro; sin cambios de SPEC más allá de la redacción |
