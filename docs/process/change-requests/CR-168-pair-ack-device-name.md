# Change Request (CR) — CR-168 — Twinpad

| | |
|---|---|
| ID | CR-168 |
| Title | Android/Servidor: el `pair_ack` transporta el nombre del PC y las conexiones guardadas muestran ese nombre |
| Type | `Contract change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (petición directa de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-001, SPEC-002 |
| Sections | SPEC-001 §4.2, §7 paso 10, §16; SPEC-002 §11 (R32), §17 |
| Current version → new version | SPEC-001 `1.6.0 → 1.7.0`; SPEC-002 `1.28.0 → 1.29.0` |

## 2. Requested change

**Current:**

```text
CR-166 hace que cada tarjeta de «Conexiones guardadas» muestre SIEMPRE un
nombre visible, pero el Handshake no transporta ningún nombre del servidor:
`link.name` nunca se rellena y todas las tarjetas caen a la misma etiqueta
local («Servidor Twinpad»). El owner no puede distinguir sus PCs.
```

**Proposed:**

```text
`pair_ack` (SPEC-001 §4.2) añade el campo OPCIONAL `device_name`: el nombre
legible del equipo servidor (nombre de host), string de 1 a 64 caracteres
UTF-8 sin caracteres de control y sin blancos en los extremos. El servidor lo
emite cuando conoce su nombre de host; si no puede obtenerlo, omite el campo.
La app lo guarda en `SavedLink.name` al vincular y al reanudar, y la tarjeta
de conexiones guardadas lo usa como nombre visible; la etiqueta local
(«Servidor Twinpad») queda solo como respaldo cuando el servidor no lo envía
(vinculaciones antiguas). `device_name` es solo presentación: no interviene en
la autenticación, no cambia el `session_id` ni la `session_key`, y un nombre
inválido invalida la línea por E4 como cualquier otra desviación del contrato.
```

## 3. Motivation

El owner reporta: «en la lista de conexiones todos sale como servidor Twinpad, cuando debería salir el nombre del dispositivo, ej.: este pc se llama fedora». La etiqueta de CR-166 era un respaldo de UI; el nombre real solo puede venir del servidor, que es quien conoce su nombre de host.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | No | La lista de guardadas no cambia de alcance | None |
| SPEC-001 | Yes | §4.2: campo opcional `device_name` en `pair_ack` + constraints; §7 paso 10 y §16 | Update (1.7.0) |
| SPEC-002 | Yes | R32: el nombre sale de `device_name`; la etiqueta local es respaldo | Update (1.29.0) |
| ARCH / DES-001 | No | Sigue siendo servidor → app por el socket de control | None |
| DES-002 | Yes | Codec del ack, máquina de estados y renderer de guardadas | Update (0.26.0) |
| Code | Yes | `core/src/message.rs`, `server/src/session.rs`, `HandshakeCodec`, `PairingStateMachine`, `SavedLinksController` | ~60 líneas |
| Data / migrations | No | `SavedLink.name` ya se persiste; las vinculaciones viejas siguen con etiqueta | None |
| Integrations / contracts | Yes | El `pair_ack` es contrato compartido; los clientes viejos ignoran un campo desconocido, pero el decode estricto de esta app exige conocerlo (ya se conoce). El servidor no requiere el campo para funcionar | Server + core + Android en el mismo release de protocolo `twinpad.v1` |

## 5. Options considered

1. **`device_name` en `pair_ack` (elegida):** el servidor ya está en el socket de control y entrega el nombre en la vinculación y en cada reanudación; no requiere re-escanear el QR ni tocar SPEC-009.
2. Añadir `n=` al QR (§4.1): el nombre llegaría antes, pero obliga a cambiar QR, parser E5 y no se refresca al reanudar; además el QR puede generarse en un sitio distinto del host.
3. Dejar solo la etiqueta local (CR-166): insuficiente, es justo el defecto reportado.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el nombre del PC es un dato del servidor y el `pair_ack` es el punto del contrato donde la app ya recibe la identidad de la sesión; el campo es opcional para no romper hosts sin nombre de host legible.
- **Rollout:** mismo protocolo `twinpad.v1`; servidor y app actualizados juntos. Las vinculaciones existentes adoptan el nombre en la siguiente reanudación sin re-vincular.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-001 1.7.0, SPEC-002 1.29.0)
- [x] Dependent documents updated (DES-002 0.26.0)
- [x] Tests added/updated (TEST-0271, TEST-0272, TEST-0273, TEST-0274)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Owner + Buffy (agente) | Abierto y aplicado: `pair_ack.device_name` opcional con el nombre del PC; la app lo persiste y la tarjeta lo muestra |
