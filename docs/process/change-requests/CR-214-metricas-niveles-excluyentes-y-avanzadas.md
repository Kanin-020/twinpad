# Change Request (CR) — CR-214 — Twinpad

| | |
|---|---|
| ID | CR-214 |
| Title | Android: niveles de métricas excluyentes, nivel 4 avanzado visible y texto alineado a la derecha |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Las métricas avanzadas de nivel 4 no se están mostrando»; «solo deben mostrarse las del nivel indicado»; «deben estar alineados al lado derecho») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, DES-002 |
| Sections | §11 R18, R26, R33 |
| Current version → new version | SPEC-002 1.39.0 → 1.40.0; DES-002 0.29.0 → 0.30.0 |

## 2. Requested change

> Sustituye el comportamiento acumulativo de CR-213.

**Current:**

```text
Slider de 4 niveles acumulativos: 2 = FPS + texto, 3 = FPS + texto +
avanzadas. Las métricas en texto se alinean a la izquierda. El nivel 4
no pinta las líneas avanzadas si no hay mensaje de etapas.
```

**Proposed / Applied:**

```text
Slider de 4 niveles excluyentes; cada nivel muestra solo su capa:
  0 Sin métricas (default)
  1 FPS: solo el chip de FPS/kbps
  2 Métricas en texto: solo la línea delgada superior, con el texto
    alineado a la derecha
  3 Métricas avanzadas (nivel 4): solo las líneas hud_stage y
    hud_stage_details, siempre visibles en este nivel
Sin mensaje de etapas, hud_stage muestra «Métricas avanzadas» con «—» y
hud_stage_details muestra los flujos conocidos (Vídeo/Audio/Inputs) con
«—» en lo ausente y omite HW/E/S si no hay dato. Nunca se inventan datos.
```

## 3. Motivation

El owner reporta tres defectos de CR-213: el nivel 4 no muestra las
métricas avanzadas, los niveles suman todas las capas anteriores en lugar
de mostrar solo la indicada, y la línea de métricas en texto queda a la
izquierda. El nivel 4 debe ser visible desde que se selecciona, aunque el
Plugin aún no haya enviado estadísticas de etapa.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | Sin cambios | none |
| SPEC-002 | yes | R18/R26/R33 pasan a niveles excluyentes y bloque avanzado con «—» | update a 1.40.0 |
| ARCH | no | Sin cambios | none |
| DES-002 | yes | Trazabilidad del renderer y layout | update a 0.30.0 |
| TEST-0303/0314/061 | no | Sin cambios de formato ni persistencia | none |
| TEST-0315 | yes | Niveles excluyentes y detalles sin etapas | add |
| Code | yes | `MetricsLevel`, `SessionHudRenderer`, `VideoStageStatsCodec`, `fragment_session.xml` | applied |
| Data / migrations | no | Misma clave `metrics_level` | none |
| Integrations / contracts | no | Sin cambios de wire | none |

## 5. Options considered

1. **Niveles excluyentes y avanzado con marcador «—» (elegida).** Cada
   nivel muestra solo su capa y el nivel 4 siempre es visible.
2. Mantener niveles acumulativos — no cumple la corrección del owner.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el owner corrige el comportamiento acumulativo de CR-213
  y pide que el nivel 4 muestre sus métricas; los datos ausentes se
  representan con «—».
- **Rollout:** misma release; sin migración nueva.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.40.0)
- [x] Dependent documents updated (DES-002 0.30.0, traceability)
- [x] Tests added/updated (TEST-0315)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: niveles excluyentes, avanzado visible y texto a la derecha |
