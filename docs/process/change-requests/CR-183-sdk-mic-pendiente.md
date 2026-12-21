# Change Request (CR) — CR-183 — Twinpad

| | |
|---|---|
| ID | CR-183 |
| Title | El SDK expone la cola del micrófono y Cemu borra su canal duplicado |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner («Quita el canal de micrófono duplicado de Cemu para que use read_mic del SDK» y «el sdk manda los datos crudos, el plugin los adapta») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §11 (R18.1), §12, §16 |
| Current version → new version | SPEC-006 `1.46.0 → 1.47.0` |

## 2. Requested change

**Current (R18.1):** el SDK valida `mic_chunk` y lo guarda en su cola de 32 kHz
(drop-old de 1 s), y `read_mic` rellena siempre `count` muestras con la demanda
vigente (silencio si aún no llegó audio). Cemu mantiene además su propio
`TwinpadMicChannel`, que vuelve a parsear `mic_chunk` y aplica su colchón de
jitter de 30 ms y su corte de frescura de 250 ms para decidir si el `nn::mic`
usa el teléfono o cae al micrófono del PC.

**Proposed:** el SDK entrega el **dato crudo** que el plugin necesita para su
política y Cemu se queda solo con la política:

```text
**R18.1 (CR-183):** ... y `twinpad_client_mic_pending`, que devuelve las
muestras de 32 kHz pendientes en la cola del micrófono (0 sin demanda), para
que el host decida su colchón de jitter y cuándo hay audio fresco.
```

`read_mic` no cambia: sigue devolviendo silencio del tamaño pedido, que es lo
que exige el contrato de micrófono de libretro (CR-175). El adaptador Cemu usa
`mic_pending` para su colchón de 30 ms y borra `TwinpadMicChannel` y la rama de
`mic_chunk` de su `DispatchLine`.

## 3. Motivation

1. **Era el último duplicado del wire en Cemu.** El `mic_chunk` ya lo valida y
   encola el SDK desde CR-181, así que el canal de Cemu parseaba dos veces el
   mismo mensaje.
2. **Borrar sin más habría roto el `nn::mic`.** `read_mic` siempre devuelve
   `count` con demanda, así que el HLE habría alimentado silencio en vez de caer
   al micrófono del PC cuando el teléfono deja de enviar, y habría perdido el
   colchón de 30 ms de CR-036 (cortes de 3 ms en cada frontera de bloque).
3. **Respeta la frontera acordada.** El SDK entrega el dato crudo (muestras
   pendientes) y el plugin aplica su formato y su política; no se mete una
   política de host en la librería.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 / REQ-006 | No | Mismo wire y mismo modelo | None |
| SPEC-003 / SPEC-005 | No | `mic_chunk`/`mic_request` ya definidos | None |
| SPEC-006 | Yes | R18.1 gana `twinpad_client_mic_pending` | Update (1.47.0) |
| Wire / Servidor | No | Ningún mensaje cambia | None |
| Code | Yes | `client-sdk` (una función) y `integrations/cemu` (borra el canal) | Implementado |
| Tests | Yes | TEST-0291 suma la frontera de `mic_pending`; TEST-0103 se queda en la fachada de Cemu (el parseo estricto vive en el test del SDK) | Update (sin TEST nuevos) |
| Data / migrations | No | Sin cambios de datos | None |

## 5. Options considered

1. **Exponer el pendiente y dejar la política en Cemu (elegida).** Una sola
   implementación del parseo y del wire; el colchón sigue donde se decidió
   (CR-036) y el fallback al micrófono del PC se conserva.
2. Meter el colchón de jitter dentro del SDK: cambia la latencia de `read_mic`
   para RetroArch (CR-175), que espera muestras inmediatas.
3. Que `read_mic` devuelva 0 sin datos frescos: rompe el contrato de libretro
   («sin muestras devuelve silencio del tamaño solicitado»).
4. Dejar el canal de Cemu: mantiene el segundo parseo que CR-180 elimina.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** una función aditiva en la ABI (`TWINPAD_CLIENT_ABI` sigue en 1),
  sin cambios de wire ni de comportamiento del micrófono.
- **Rollout:** SDK primero; después el adaptador Cemu en el mismo CR.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.47.0, changelog con CR-183)
- [x] Dependent documents updated (§12)
- [x] Tests added/updated (TEST-0291 con `mic_pending`; TEST-0103 acotado a la fachada)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (`client-sdk` + `integrations/cemu`): `mic_pending` en la ABI y Cemu sin `TwinpadMicChannel`; `Cemu_release` compila y enlaza

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: el SDK expone las muestras pendientes del micrófono y Cemu borra su canal duplicado conservando su colchón de jitter y el fallback al micrófono del PC |
