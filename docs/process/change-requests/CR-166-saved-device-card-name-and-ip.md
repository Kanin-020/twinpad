# Change Request (CR) — CR-166 — Twinpad

| | |
|---|---|
| ID | CR-166 |
| Title | Android: las tarjetas de conexiones guardadas muestran nombre del dispositivo y IP |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (petición directa de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002 |
| Sections | §11 (R32 nueva), §16 |
| Current version → new version | SPEC-002 `1.27.0 → 1.28.0` |

## 2. Requested change

**Current:**

```text
Cada tarjeta de «Conexiones guardadas» pinta en la línea principal
saved_device_name con `link.name` y, si está vacío, la dirección; la línea
inferior repite la dirección. `link.name` nunca se rellena (el Handshake de
SPEC-001 §4.2 no transporta nombre del servidor), así que la tarjeta muestra
la IP dos veces y ninguna identificación nominal.
```

**Proposed:**

```text
La tarjeta muestra SIEMPRE (a) un nombre visible en la línea principal y
(b) la dirección (IP o nombre mDNS) en la línea inferior. El nombre es el
persistido en la vinculación cuando existe y, si no, la etiqueta local del
servidor («Servidor Twinpad»), un string de recursos. La IP nunca se oculta
ni se sustituye por el nombre.
```

## 3. Motivation

El owner reporta: «en la lista de tarjetas sale solo la IP, pero así el usuario no sabrá qué dispositivo es; debe tener el nombre del dispositivo y la IP».

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | No | La lista de guardadas ya existe; solo cambia su presentación | None |
| SPEC-001 | No | El Handshake no transporta nombre: no se añade ningún campo al wire | None |
| SPEC-002 | Yes | R32 nueva | Update (1.28.0) |
| ARCH / DES-004 | No | Sin cambios de frontera ni del adaptador | None |
| DES-002 | Yes | Renderer de guardadas | Update (0.25.0) |
| Code | Yes | `ui/SavedDevicesRenderer` + string nueva | ~10 líneas |
| Data / migrations | No | `SavedLink.name` ya existía; las vinculaciones viejas caen a la etiqueta | None |
| Integrations / contracts | No | Sin cambios en `pair_ack`, QR ni mensajes | None |

## 5. Options considered

1. **Nombre persistido o etiqueta local (elegida):** cambio solo de UI; funciona con las vinculaciones ya guardadas y no toca el protocolo.
2. Añadir `name` al `pair_ack` y al anuncio mDNS: daría el nombre real del PC, pero es un cambio de contrato de SPEC-001/SPEC-009 con servidor, core y pruebas criptográficas; queda fuera de esta petición y se puede abrir como CR propia.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la petición es de presentación; el nombre real del PC no existe en el contrato vigente y no se inventa. La etiqueta local es un recurso de UI, no un dato del wire.
- **Rollout:** mismo binario; sin migración (el nombre vacío cae a la etiqueta).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.28.0)
- [x] Dependent documents updated (DES-002 0.25.0)
- [x] Tests added/updated (TEST-0269)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto y aplicado: la tarjeta de conexión guardada muestra nombre + IP; el nombre real del PC requeriría un campo nuevo en el contrato de pairing |
