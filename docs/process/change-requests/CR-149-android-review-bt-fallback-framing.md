# Change Request (CR) — CR-149 — Twinpad

> Corrección de implementación detectada en la revisión del código Android; no cambia el texto de ningún documento aprobado.

| | |
|---|---|
| ID | CR-149 |
| Title | Acotar el fallback BT al intento de conexión y endurecer el framing del canal BT |
| Type | `Correction` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner (petición: «haz las correcciones» tras la revisión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-012` (ninguno: el código se alinea a R4, R5, R9 y §4) |
| Sections | `§4`, `R4`, `R5`, `R9`, `BT-3` |
| Current version → new version | `1.3.0 → 1.3.0` (sin cambio de contrato) |

## 2. Requested change

**Current (comportamiento del código):**

```text
- AUTO con `b`: el fallback BT se arma al emitir Connect y solo se limpia al
  conectar por BT o al desconectar; si la LAN completa el Handshake queda armado.
- Un `null` del canal abre el SPP con el Handshake guardado aunque la sesión ya
  estuviera Linked; el servidor responde E3 (Handshake consumido).
- pumpPairingUp cierra el canal al ver un frame binario o un byte desconocido.
- readLine acumula sin tope; readFrame reserva hasta 1 MB de payload y lo tira.
- isActive lee rfcomm sin visibilidad entre hilos.
```

**Proposed (comportamiento alineado a SPEC-012):**

```text
- El fallback se consume una vez (`claim`) y se desarma al entrar en U4; una
  caída posterior sigue el camino de HB5 (R5), no un SPP nuevo.
- Los frames binarios y los bytes desconocidos se descartan en ambos sentidos
  (R4/BT-5); el canal solo se cierra si el framing es inválido (BT-3).
- Una línea de control > 65 536 bytes cierra el canal (§4); el payload de un
  frame binario se descarta sobre la marcha sin reservarlo.
```

## 3. Motivation

Revisión del código Android del 2026-11-28: el fallback de `AUTO` sobrevivía al
Handshake completado y una caída de sesión podía reabrir el SPP con un
Handshake consumido (E3), dejando la sesión muerta sin `Reconnecting`; además el
framing no acotaba la línea (§4) y cerraba el canal por bytes que el contrato
manda descartar (R4/BT-5).

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | — | none |
| SPEC-012 | no | el código pasa a cumplir R4/R5/R9 y §4 tal como están | none |
| ARCH | no | — | none |
| DES-002 | no | — | none |
| TEST-0254 | yes | se extiende con el tope de línea (TEST-0260) | update |
| TEST-0261 | yes | nuevo: fallback consumible una sola vez | add |
| Code | yes | `AutoBtFallback`, `PairingViewModel`, `BtFrameCodec`, `BtSessionBridge` | this change |
| Data / migrations | no | — | none |
| Integrations / contracts | no | mismo wire | none |

## 5. Options considered

1. Acotar el fallback al intento y descartar lo que el wire manda descartar — el canal se comporta como el TCP (R5).
2. Dejar el estado armado y limpiarlo solo en `Disconnect` — mantiene el E3 tras una caída y el cierre del canal por bytes legales.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** son correcciones para cumplir el contrato vigente, sin cambio de documentos ni del wire.
- **Rollout:** misma release.

## 7. Execution checklist

- [x] Documentos objetivo: sin cambios (contrato ya correcto)
- [x] Documentos dependientes: ninguno
- [x] Tests añadidos/actualizados (TEST-0260, TEST-0261)
- [x] Filas de `testing/traceability.md` actualizadas
- [x] Índice (`_index.md`) actualizado
- [x] Código aplicado

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierta y aplicada con la corrección |
