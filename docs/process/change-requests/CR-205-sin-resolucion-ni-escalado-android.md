# Change Request (CR) — CR-205 — Twinpad

> ⚠️ TEMPLATE — the ONLY mechanism to change an `Approved` document. One CR per logical change.

> **What this is:** a controlled, reviewable change to an approved artifact (REQ, SPEC, ARCH, DES, guidelines, strategy). It records what, why, impact and decision.
> **What it is NOT:** a bug report (use the issue tracker) or a discussion thread — keep it decidable.

| | |
|---|---|
| ID | CR-205 |
| Title | Android: sin opciones de resolución ni de escalado; resolución nativa fija |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | `2026-12-15` |
| Decided | `2026-12-15` |
| Decided by | Owner (petición directa) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-002`, `DES-002`, `docs/integrations/compatibility.md` |
| Sections | SPEC-002 §5, §11 R12/R13/R17/R25/R29; compatibilidad (matriz y definiciones); DES-002 (§12) |
| Current version → new version | SPEC-002 `1.34.0 → 1.35.0`; DES-002 `0.26.0 → 0.27.0`; compatibilidad `0.2.8 → 0.2.10` |

## 2. Requested change

**Current:**

```text
El drawer de ajustes ofrece selector de resolución (Nativa, 960×540, 1280×720,
1920×1080) y selector de escalado (Contener/Estirar), ambos con preferencia
local persistente. La app puede enviar w/h distintos de 0/0 en video_config.
El manifiesto del Servidor declara la función screen_scaling.
```

**Proposed:**

```text
La única resolución disponible es la nativa: la app envía siempre video_config
con w=0 y h=0 y no existe selector ni preferencia de resolución. Se retiran del
drawer las opciones de escalado y toda su lógica y persistencia: la Segunda
pantalla se encuadra siempre con su relación de aspecto (barras si hace falta)
y el mapeo táctil usa ese rectángulo. Las claves persistidas stream_width,
stream_height y video_scale_mode se ignoran al cargar y se borran al guardar.
El manifiesto del Servidor retira screen_scaling. En la tabla de compatibilidad,
la fila de resolución pasa a llamarse «Transmisión de vídeo».
```

## 3. Motivation

Petición directa del owner: «Se descarta el uso de escalado, (las opciones de escalado que trae android y todo lo que corresponde), la unica resolución disponible será la nativa, estará por defecto y ya no estará la opción para cambiarla».

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002/REQ-004 | no | No cambia el objetivo de producto ni el wire de SPEC-001/SPEC-003 | none |
| SPEC-002 | yes | R12/R13 retiran el modo de escalado; R17 fija resolución nativa; R25/R29 actualizan el contenido del drawer; §5 | update (1.35.0) |
| ARCH | no | Sin componentes ni fronteras nuevas | none |
| DES-002 | yes | Se retiran preferencias/controles de resolución y escalado; encuadre fijo con relación de aspecto; fila de trazabilidad y changelog | update (0.27.0) |
| `docs/integrations/compatibility.md` | yes | Se retira la fila/definición de escalado en pantalla y resolución pasa a nativa | update (0.2.9) |
| `server/integrations.json`, `server/src/integrations.rs` | yes | Se retira la función `screen_scaling` del manifiesto y de `FEATURE_NAMES` | update |
| TEST-061/069/086/0151/0152/0183 | yes | Se adaptan las pruebas existentes a la ausencia de selectores y a `w/h = 0/0` | update |
| Code (Android) | yes | Bajo: layout, strings, `AndroidSettingsStore`, `SettingsDrawerController`, `PairingActivity`, `PairingViewModel`, `VideoContentRect`, tests | app Android |
| Data / migrations | yes | Claves antiguas `stream_width`, `stream_height`, `video_scale_mode` se ignoran y se limpian al guardar | sin migración de datos |
| Integrations / contracts | yes | `video_config` conserva el campo `w`/`h` con centinela nativo `0/0`; sin cambio de wire | none |

## 5. Options considered

1. Retirar las opciones y dejar resolución nativa fija y encuadre automático con relación de aspecto — conserva el comportamiento visual por defecto y el mapeo táctil sin exponer ajustes.
2. Do nothing — mantiene opciones de resolución/escalado que el owner descarta.

## 6. Decision

- **Outcome:** `Applied`
- **Rationale:** Petición directa del owner; se elimina la configuración de resolución y escalado en Android y la capacidad declarada que ya no existe.
- **Rollout:** same release (app Android y Servidor incluidos en el árbol).

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (pendiente de commit del owner)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened and applied by direct owner request |
