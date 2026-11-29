# Change Request (CR) — CR-162 — Twinpad

| | |
|---|---|
| ID | CR-162 |
| Title | Android: rótulo «Mostrar FPS» y todos los interruptores del drawer alineados |
| Type | Clarification |
| Status | Applied |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (solicitud explícita) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, DES-002 |
| Sections | SPEC-002 §11 R18/R30; DES-002 §12 |
| Current version → new version | SPEC-002 1.25.0 → 1.26.0; DES-002 0.20.0 → 0.21.0 |

## 2. Requested change

**Current:** el interruptor del HUD se rotula «fps» (`settings_show_fps`) y cada `SwitchMaterial` del drawer usa `layout_width="wrap_content"`, de modo que cada control queda a una distancia distinta del borde derecho según el largo de su texto.

**Proposed:**

```text
HUD
  Mostrar FPS                    [interruptor]
  Mostrar slider de métricas     [interruptor]
```

1. El texto del interruptor del HUD pasa de «fps» a «Mostrar FPS»; el recurso y el ID no cambian.
2. Todos los interruptores del drawer (`NFC`, `Micrófono`, `Cámara`, `Mostrar botones`, `Distribución Nintendo`, `Mostrar FPS`, `Mostrar slider de métricas`, `Mostrar métricas avanzadas`, `Mostrar monitor de orientación`) ocupan el ancho del contenido (`match_parent`), de forma que sus controles quedan alineados en el mismo borde derecho del drawer, como el resto de controles de ancho completo (slider, botones).

Solo cambian un texto y el ancho de las filas de interruptor; IDs, preferencias, comportamiento y persistencia permanecen intactos.

## 3. Motivation

Solicitud del owner: «El texto de Fps solo dice FPS, debe decir Mostrar FPS» y «Los check buttoms deben estar todos alineados como un space external».

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ | No | Rótulo y alineación de UI | None |
| SPEC-002 | Yes | R18 cita el rótulo del interruptor; R30 fija el rótulo y la alineación | Actualizar R18/R30 y versión 1.26.0 |
| ARCH | No | Sin cambio de límites | None |
| DES-002 | Yes | Estructura del drawer | Actualizar a 0.21.0 |
| TEST-061 | Yes | Asertos de rótulo y de ancho de los interruptores | Extender suite existente |
| Code | Yes | Un string y el ancho de nueve vistas de layout | `strings.xml`, `drawer_settings.xml`, TEST-061 |
| Data / migrations | No | Preferencias intactas | None |
| Integrations / contracts | No | Sin cambio de wire | None |

## 5. Options considered

1. Cambiar el string y dar `match_parent` a cada interruptor — alinea los toggles con el borde derecho del contenido y no toca la lógica de los ajustes.
2. Alinear solo el interruptor del HUD — deja el resto desalineado, que es justo lo que el owner reporta.
3. Do nothing — el rótulo sigue siendo «fps» y los toggles quedan escalonados.

## 6. Decision

- **Outcome:** Approved / Applied
- **Rationale:** el owner pidió directamente el texto y la alineación. El ancho completo del drawer es el patrón que ya usan slider y botones; mantiene los IDs que leen `SettingsDrawerController` y las preferencias.
- **Rollout:** mismo cambio de UI, sin migración.

## 7. Execution checklist

- [x] SPEC-002 actualizado a 1.26.0 (R18/R30)
- [x] DES-002 actualizado a 0.21.0
- [x] TEST-061 extendido y fila de trazabilidad actualizada
- [x] Índice de CR actualizado
- [x] Drawer Android actualizado; verificación de compilación reportada al completar

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto, aprobado y aplicado a solicitud del owner |
