# Change Request (CR) — CR-158 — Twinpad

| | |
|---|---|
| ID | CR-158 |
| Title | Android: el monitor de métricas solo se abre sin conexión, con margen anti-parpadeo |
| Type | `Behavior change` |
| Status | `Applied (2026-11-29)` |
| Author | Buffy (agente), por petición del owner |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Product owner (petición directa) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002 (§11, R28), DES-002 (§4/§12), `testing/traceability.md` |
| Sections | SPEC-002 §11 (R28); DES-002 §4 y §12 |
| Current version → new version | SPEC-002 `1.22.0 → 1.23.0` (applied); DES-002 `0.16.0 → 0.17.0` (applied) |

## 2. Requested change

**Current:**

```text
Sin transmisión (`StreamState != STREAMING`) el slider pasa a WAITING: la
retícula de gauges se abre a pantalla completa sobre el tapete. Como el
watchdog marca `INTERRUPTED` en cuanto pasan 2 000 ms sin cuadros, cualquier
corte breve (una pérdida de señal de un instante) abre el monitor, tapa el
vídeo y provoca parpadeo al recuperarse los cuadros.
```

**Proposed:**

```text
El monitor de espera (WAITING) solo se abre cuando NO hay conexión (la sesión
no está enlazada, U4/U6). Sin cuadros pero con la sesión viva (`INTERRUPTED`)
el slider conserva el modo vigente: la hoja plegada sigue sobre el vídeo y no
se tapa la imagen. La pérdida de conexión espera un margen anti-parpadeo de
2 500 ms antes de abrir el monitor: si la sesión vuelve dentro del margen, no
se abre.
```

## 3. Motivation

Petición del owner: «el slider de métricas se abre ante cualquier corte menor,
pero solo debe salir cuando de plano no haya conexión, añade un mecanismo para
evitar parpadeos cuando la señal se pierde por pequeño instante». El umbral de
`INTERRUPTED` (2 000 ms, `StreamStateMachine`) es deliberadamente corto para
reaccionar a caídas reales; el monitor a pantalla completa no debe reaccionar a
esa misma escala.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | El slider y sus gauges siguen siendo el mismo mecanismo; cambia cuándo se abre el monitor. | none |
| SPEC-002 | yes | R28 nueva: visibilidad del monitor (solo sin conexión) y margen anti-parpadeo. | applied — SPEC-002 1.23.0 |
| ARCH | no | Sin cambios de frontera ni de canal. | none |
| DES-002 | yes | `sheetTarget` puro y la conmutación temporizada del `MetricsSliderController`. | applied — DES-002 0.17.0 |
| TEST-0160/0172..0166 | no | Cubren preferencia, gesto y ajuste del panel; no cambian. | none |
| TEST-0265 | yes | Test JVM nuevo de la regla de visibilidad. | añadido |
| Code | yes | `MetricsSliderController.setStreaming(streaming, sliderEnabled, linked)` + `sheetTarget`; llamadas de `PairingActivity`. | applied |
| Data / migrations | no | Sin persistencia nueva. | none |
| Integrations / contracts | no | Wire sin cambios; el desenlace del monitor es local. | none |

## 5. Options considered

1. **Hold del modo vigente + margen de 2 500 ms al perder la sesión** — evita el parpadeo sin ocultar el monitor cuando de verdad no hay conexión.
2. Alargar el timeout de `INTERRUPTED` (2 000 ms) — retrasa el HUD y la recuperación de vídeo, que sí necesitan reaccionar rápido; descartado.
3. Ocultar el slider siempre durante `INTERRUPTED` — dejaría la pantalla sin monitor también en caídas largas con la sesión zombi; descartado.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el monitor es la vista de «sin segunda pantalla activa»; con la sesión viva el vídeo sigue siendo la vista útil y no debe taparse. El margen de 2 500 ms absorbe los cortes de un instante sin retrasar la apertura cuando la conexión se ha perdido.
- **Rollout:** mismo release; sin migración ni cambio de preferencias.

## 7. Execution checklist

- [x] SPEC-002 actualizado (R28, versión 1.23.0 y changelog).
- [x] DES-002 actualizado (interfaz `sheetTarget`, versión 0.17.0, §12).
- [x] TEST-0265 añadido y registrado en la matriz de trazabilidad.
- [x] Código Android aplicado y gates focalizados verificados.
- [x] Índice de CR actualizado al aplicar.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | CR abierto con el alcance pedido por el owner y aplicado en SPEC-002/DES-002/código/tests |
