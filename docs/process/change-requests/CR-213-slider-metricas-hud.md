# Change Request (CR) — CR-213 — Twinpad

| | |
|---|---|
| ID | CR-213 |
| Title | Android: slider de 4 niveles para las métricas del HUD y métricas en texto en una línea delgada |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Quiero que sea un slider de 4 niveles…»; aclaración: nivel 4 «Acumulativo») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, DES-002 |
| Sections | §11 R18, R30, R33 |
| Current version → new version | SPEC-002 1.38.0 → 1.39.0; DES-002 0.28.0 → 0.29.0 |

## 2. Requested change

**Current:**

```text
La sección HUD tiene los interruptores «Mostrar FPS» y «Mostrar slider de
métricas»; «Mostrar métricas en texto» cuelga de HUD; «Mostrar métricas
avanzadas» está en Debug. Las métricas en texto se pintan como un bloque
de varias líneas bajo chip y métricas avanzadas.
```

**Proposed / Applied:**

```text
La sección HUD tiene un slider «Métricas en pantalla» de 4 niveles
acumulativos (0..3), con el nivel seleccionado visible:
  0 Sin métricas (default)
  1 FPS (chip HUD)
  2 FPS + métricas en texto
  3 FPS + métricas en texto + métricas avanzadas
Se retiran los interruptores «Mostrar FPS», «Mostrar métricas en texto» y
«Mostrar métricas avanzadas». «Mostrar slider de métricas» (hoja de
gauges, CR-079) permanece aparte. El nivel se persiste como
`metrics_level` (OFF/FPS/TEXT/ADVANCED) y se migra desde las claves
antiguas `show_hud`, `metrics_text_over_stream` y
`show_advanced_metrics` tomando el nivel más alto activo; las claves
antiguas se limpian al guardar.
Las métricas en texto pasan a una sola línea delgada a ancho completo en
la parte superior de la sesión (fondo `bg_metrics_line`, monoespaciado
11 sp, elipsis final), con los mismos datos del `host_metrics` y «—» en lo
ausente.
```

## 3. Motivation

Pedido directo del owner para simplificar el control en un slider de
cuatro niveles y reducir el espacio de las métricas en texto. El nivel 4
es acumulativo según aclaración del owner. No cambia el wire ni el Servidor.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 | no | Sin cambios | none |
| SPEC-002 | yes | R18/R30/R33 actualizados al slider y la línea única | update a 1.39.0 |
| ARCH | no | Sin cambios | none |
| DES-002 | yes | Trazabilidad de componentes del HUD y ajustes | update a 0.29.0 |
| TEST-0303/061/069 | yes | Formato de una línea, orden/controles del drawer y persistencia | update |
| TEST-0314 | yes | Migración y persistencia de niveles | add |
| Code | yes | `AndroidSettingsStore`, `SettingsDrawerController`, `PairingActivity`, `SessionHudRenderer`, `MetricsText`, layouts, strings | applied |
| Data / migrations | yes | Nueva clave `metrics_level`; migración y limpieza de tres claves antiguas | migration in store |
| Integrations / contracts | no | Sin cambios | none |

## 5. Options considered

1. **Slider único acumulativo y línea de texto superior (elegida).** Un
   solo control reúne los tres ajustes retirados y cumple la aclaración
   del owner.
2. Mantener los tres interruptores — no cumple el pedido.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el owner define los cuatro niveles y confirma que el
  nivel 4 incluye todo lo anterior; la hoja de gauges se mantiene como
  ajuste separado.
- **Rollout:** misma release; migración automática de preferencias.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.39.0)
- [x] Dependent documents updated (DES-002 0.29.0, traceability)
- [x] Tests added/updated (TEST-0303/061/069/0314)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Abierto y aplicado: slider de 4 niveles y línea única de métricas |
