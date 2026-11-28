# Change Request (CR) — CR-151 — Twinpad

| | |
|---|---|
| ID | CR-151 |
| Title | El vídeo por Bluetooth se conserva como capacidad: SPEC-013 vuelve a `Draft`, con perfil y cadencia a fijar por medición |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión: «NO se descarta video por bluetooth» → «Mantenerlo como capacidad») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-013`, `specs/_index.md` |
| Sections | SPEC-013 (estado, nota de cabecera, §8) · `specs/_index.md` (Active/Deprecated) |
| Current version → new version | SPEC-013 `1.1.0 → 1.2.0` (`Deprecated → Draft`) |

## 2. Requested change

**Current:**

```text
SPEC-013: Status `Deprecated`; nota «superseded por CR-146: el canal BT queda
en control e inputs y el vídeo/audio viajan siempre por LAN. El contrato de
este documento NO se aplica». Sin preguntas abiertas.
```

**Proposed:**

```text
SPEC-013: Status `Draft`; nota «capacidad conservada (CR-151): el vídeo de la
Segunda pantalla puede viajar por el canal Bluetooth, pero no se implementa
hasta medir el perfil y la cadencia en banco. El contrato vigente sigue siendo
el de CR-146: hoy el vídeo exige sesión LAN».
§8 Open questions: perfil y cadencia de la ruta BT a fijar con medición —el
banco de CR-146 midió ~1,4 Mbps multiplexados y 640×360 a ~31 fps ocupaba
~1,3 Mbps—; el caso de contenido poco exigente (menús, 1–10 fps) es la
referencia a medir, no un requisito fijado.
```

## 3. Motivation

CR-146 retiró el túnel de medios por Bluetooth tras medir el enlace clásico y
dejó SPEC-013 `Deprecated`. El owner corrige esa lectura (2026-11-28): el
vídeo por BT **no se descarta**, porque hay juegos que solo muestran un menú
pequeño y admiten cadencias de 1–10 fps, donde el caudal del enlace sí puede
bastar.

ADR-011 §7 ya prevé este replanteamiento («si el caudal medido no sostiene
video utilizable, se replantea… o se limita el canal a control») y su
validación exige banco físico. Por eso este CR conserva la capacidad y el
contrato en `Draft`, sin reimplementar ni prometer un perfil que nadie ha
medido.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-005 | no | sigue prometiendo la Segunda pantalla; el medio de la vía BT queda por medir | none |
| SPEC-013 | yes | vuelve a `Draft`: capacidad viva, contrato no vinculante | update (1.2.0) |
| SPEC-012 | no | R7 (bindante) mantiene que hoy el canal BT no transporta medios | none |
| SPEC-003 / SPEC-005 | no | sin cambio: el vídeo exige sesión LAN mientras SPEC-013 no esté aprobado | none |
| SPEC-002 R25 | no | sigue diciendo que el vídeo y el audio salen por LAN | none |
| ARCH / ADR-011 | no | ADR-011 ya contempla el replanteamiento por medición | none |
| TEST-0249…0252 | no | siguen `Superseded by CR-146`; no hay tests que reabrir | none |
| Code | no | sin implementación en este CR (requiere banco de RF-3) | none |
| Data / migrations | no | — | none |
| Integrations / contracts | no | wire sin cambios | none |

## 5. Options considered

1. **Conservar SPEC-013 en `Draft` con perfil y cadencia por medir** (elegido): no promete comportamiento no medido y no cierra la capacidad.
2. Mantenerlo `Deprecated`: se pierde la capacidad que el owner quiere conservar.
3. Reabrirlo `Approved` con el perfil de CR-145: afirma un contrato que el banco ya descartó y que el código no implementa hoy.
4. Reimplementar el túnel ahora: no hay banco para medir cadencia ni caudal, así que no podría verificarse.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el owner no descarta el vídeo por Bluetooth y el caso de menús a baja cadencia justifica reabrirlo, pero fijar perfil o cadencia sin medición repetiría el error que CR-146 corrigió. Se conserva el contrato como `Draft` y la implementación queda a la espera de mediciones (ADR-011 §7, RF-4).
- **Rollout:** sin cambios de comportamiento en esta release; el vídeo sigue exigiendo sesión LAN (CR-146).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-013 1.2.0 `Draft`)
- [x] Dependent documents updated (`specs/_index.md`)
- [x] Tests added/updated (ninguno: no hay implementación)
- [x] `testing/traceability.md` rows updated (tabla de CRs)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (n/a)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto y aplicado: SPEC-013 vuelve a `Draft` como capacidad conservada, perfil y cadencia por medir |
