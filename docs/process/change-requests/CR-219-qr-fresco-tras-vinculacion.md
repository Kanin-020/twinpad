# Change Request (CR) — CR-219 — Twinpad

| | |
|---|---|
| ID | CR-219 |
| Title | QR vigente en la página local tras consumirse el token para permitir más dispositivos |
| Type | `Defect fix` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-16 |
| Decided | 2026-12-16 |
| Decided by | Owner (chat: «La función de multigamepad no funciona, cuando un segundo dispositivo trata de conectarse a un servidor que ya tiene conexión con un cliente le sale servidor no disponible o conexión invalida») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-010 |
| Sections | SPEC-010 §5 W9, §9 AC-5/AC-9, §10 NFR-003, §12 |
| Current version → new version | `0.7.0 → 0.8.0` |

## 2. Requested change

**Current:**

```text
La página local consulta GET /qr solo al vencer el contador de 300 s o al
pulsar «Regenerar QR». Cuando un teléfono completa el Handshake, su token
queda consumido (SPEC-001 R2), pero la página sigue mostrando ese mismo QR
y URI hasta que vence el contador. Un segundo teléfono que escanea el QR
visible presenta un token consumido y el Servidor responde E3.
```

**Proposed / Applied:**

```text
Mientras la página está visible consulta GET /qr con cadencia acotada
(2 s) y sustituye QR y URI juntos cuando el token vigente cambió (por
consumo de una vinculación o por rotación). La consulta NO rota el token:
solo pide el vigente (W8/R7). Si no hay respuesta válida mantiene el QR
actual y reintenta a los 15 s (fail-soft existente). Con la pestaña oculta
no consulta; al volver a estar visible actualiza de inmediato.
```

## 3. Motivation

Multigamepad necesita que cada teléfono tenga su propia sesión
(SPEC-006 R16). Cada vinculación consume un token distinto (SPEC-001 R2):
tras el primer teléfono, el segundo necesita el QR nuevo. La página no
refrescaba tras el consumo y el segundo teléfono recibía un rechazo al
escanear el QR viejo, por lo que la función parecía no funcionar.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 | no | El comportamiento de REQ-001 no cambia | none |
| SPEC-001 | no | El token sigue siendo de un solo uso (R2) | none |
| SPEC-006 | no | El reparto de jugadores de multigamepad no cambia | none |
| SPEC-010 | yes | W9/NFR-003: consulta periódica acotada para reflejar el consumo del token; AC-9 y TEST-0323 | update to 0.8.0 |
| DES-005 | no | Sigue siendo la misma página y la misma ruta `/qr` | none |
| Code | yes | `server/ui/index.html` (sondeo y actualización) y `server/src/tokens.rs` (test de `ensure_fresh_qr` tras consumo) | applied |
| Data / migrations | no | Sin persistencia | none |
| Integrations / contracts | no | Sin cambio de wire ni de rutas HTTP | none |

## 5. Options considered

1. **Consultar el QR vigente con cadencia acotada mientras la página está visible (elegida).** No añade rutas ni protocolo nuevo, reutiliza `GET /qr` y respeta la rotación solo manual.
2. Reutilizar el mismo token en varias vinculaciones — viola SPEC-001 R2 (un solo uso) y el test de segundo dispositivo con el mismo QR.
3. Do nothing — el segundo teléfono sigue necesitando pulsar «Regenerar QR» manualmente en la PC y falla si escanea el QR visible.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el defecto rompe el flujo natural de vincular un segundo teléfono para multigamepad; la página debe mostrar siempre un QR vigente (SPEC-010 W8/W9), no uno ya consumido.
- **Rollout:** misma release; el segundo teléfono escanea el QR actualizado que muestra la página (sin necesidad de pulsar «Regenerar QR»).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.8.0)
- [x] Dependent documents updated
- [x] Tests added/updated (TEST-0323)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-16 | Owner + Buffy (agente) | Abierto y aplicado: la página local refleja el QR nuevo tras consumirse el token para permitir un segundo dispositivo; TEST-0323 |
