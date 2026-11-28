# Change Request (CR) — CR-143 — Twinpad

| | |
|---|---|
| ID | CR-143 |
| Title | Fase RFCOMM por Bluetooth: canal de datos para control y medios (sesión completa sin Wi-Fi) |
| Type | `New behavior` / `Architecture change` |
| Status | `Approved` |
| Author | Buffy (agente) |
| Created | 2026-11-27 |
| Decided | 2026-11-27 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `ADR-011` (nuevo), `ADR-009`, `ADR-002`, índices de ADR/CR, `testing/traceability.md` |
| Sections | ADR-009 §4 (anotación), ADR-002 §4/§5 (anotación) |
| Current version → new version | ADR-009 `1.0.0 → 1.1.0` (anotación) · ADR-002 `1.0.0 → 1.1.0` (anotación) · ADR-011 nuevo `1.0.0` |

## 2. Requested change

**Current:**

```text
ADR-002 §4: «Usaremos WiFi LAN para los streams de video/audio y Bluetooth
para el canal HID».
ADR-009 §4: «Video y audio: nunca viajan por BT (ADR-002): en modo BT la
Segunda pantalla/audio no están disponibles — UI lo comunica como estado,
no como error».
SPEC-004 §8.3: el canal BT HID sólo transporta reportes del gamepad; touch
e inercia quedan en LAN.
```

**Proposed:**

```text
ADR-011: se añade un canal de datos RFCOMM (perfil SPP) sobre el mismo
vínculo Bluetooth clásico — publicado por el Servidor Linux con BlueZ y
abierto por la app tras el emparejamiento del sistema — para transportar
control (Handshake, input_report que consume el Servidor, estado y rumble)
y medios (video/audio de la Segunda pantalla) cuando no hay LAN.

- LAN sigue siendo la ruta preferida de medios cuando está viva.
- El primer vínculo es emparejamiento del SO + QR; el QR deberá llevar los
  datos del enlace BT en su propio CR sobre SPEC-001.
- El HID directo se conserva para los juegos que leen el gamepad del SO.
- La calidad de video se adapta al caudal del enlace; no se promete 1080p
  por BT.
- ADR-002 y ADR-009 quedan anotadas como enmendadas por ADR-011; no se
  reescribe su texto.
```

## 3. Motivation

Petición del owner (2026-11-27): jugar una sesión completa por Bluetooth, sin Wi-Fi desde el primer vínculo, conservando el HID directo para los juegos normales y adaptando la calidad si falta caudal. CR-142 dejó el selector de transporte en la UI, pero el modo Bluetooth sólo cambia la ruta del gamepad: sin un canal de datos no hay medios que ofrecer.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001/004/005 | no | la promesa de Segunda pantalla no cambia; se amplía el transporte disponible | none |
| ADR-002 | yes | §4/§5 dejan de ser exclusivos para medios (enmienda) | annotate (1.1.0) |
| ADR-009 | yes | §4 «nunca por BT» queda superseded | annotate (1.1.0) |
| ADR-011 | new | decisión del canal RFCOMM | add |
| SPEC-001 | later | el QR debe llevar los datos del enlace BT y el canal necesita framing propio | CR de contrato antes de implementar |
| SPEC-003 | later | perfil de calidad adaptativo por caudal de RFCOMM | CR de contrato antes de implementar |
| SPEC-004 §8.3 | no | el HID sigue igual; el canal de datos es otra ruta que no sustituye al HID | none |
| SPEC-002 R25 | no | el selector ya existe (CR-142); su semántica de medios se define con el canal | none |
| ARCH | later | nuevo componente de canal BT en el Servidor Linux y en Android | CR de arquitectura |
| Code | no (en este CR) | sin implementación: la fase se ejecuta en pasos con contrato propio | follow-up CRs |
| Tests | pending | tests de caudal, reconexión y una sola ruta por reporte exigen banco físico | after implementation |

## 5. Options considered

1. **RFCOMM SPP con framing propio** — API pública en Android y BlueZ, emparejamiento del SO reutilizado, canal multiplexable. Elegido.
2. L2CAP CoC — más caudal, pero soporte irregular en Android y perfil propio en BlueZ; se replantea si RFCOMM no da video utilizable.
3. BLE GATT — throughput insuficiente para medios.
4. Mantener LAN-only — no cumple la petición del owner.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** es la única opción que da sesión completa sin Wi-Fi con las APIs públicas de ambos extremos y sin infraestructura nueva, conservando el HID directo y la LAN como ruta preferida de medios. El coste (calidad limitada, competencia con el HID, superficie nueva) queda aceptado por el owner.
- **Rollout:** por pasos, cada uno con su contrato y su banco:
  1. **RF-1 — contrato:** framing del canal (tipos, longitudes, créditos), datos BT del QR y perfiles de calidad; CRs sobre SPEC-001/SPEC-003.
  2. **RF-2 — canal de control:** perfil SPP en el Servidor Linux (BlueZ), cliente Android, Handshake y `input_report` que consume el Servidor; reconexión.
  3. **RF-3 — medios:** video/audio por el canal con escalones de calidad y medición de caudal.
  4. **RF-4 — banco físico:** caudal/latencia con HID activo, una sola ruta por reporte, caída y reconexión del enlace.
- **Sin migración:** el canal es aditivo; sin BT emparejado o sin canal operativo, la app sigue como hoy (LAN + HID).

## 7. Execution checklist

- [x] ADR-011 creado y aceptado
- [x] ADR-002 y ADR-009 anotados como enmendados
- [x] Índices de ADR/CR y `testing/traceability.md` actualizados
- [x] Contratos de canal y QR (RF-1) — cubierto por CR-144 (SPEC-012: canal SPP con el wire de SPEC-001)
- [x] Implementación del canal de control (RF-2) — cubierto por CR-144 (servidor y app sobre SPP)
- [ ] Medios por RFCOMM con calidad adaptativa (RF-3) — implementado en CR-145 y retirado por CR-146; la capacidad se conserva en CR-151 (`Draft`)
- [ ] Banco físico (RF-4) — pendiente de hardware

> **Aprobación del owner (2026-11-28):** la fase RFCOMM queda aprobada como
> plan; RF-1/RF-2 ya están entregados por CR-144 y RF-4 exige hardware.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-27 | Buffy (agente) | Aprobado por petición del owner; ADR-011 creado y ADR-002/ADR-009 anotados; implementación planificada en RF-1…RF-4 |
