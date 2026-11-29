# Change Request (CR) — CR-161 — Twinpad

| | |
|---|---|
| ID | CR-161 |
| Title | Android: fijar el orden y los nombres visibles del drawer de ajustes |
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
| Sections | SPEC-002 §11 R30; DES-002 §12 |
| Current version → new version | SPEC-002 1.24.0 → 1.25.0; DES-002 0.19.0 → 0.20.0 |

## 2. Requested change

**Current:** Controles táctiles está bajo el rótulo «Controles táctiles»; la distribución y el mapeador físico están en Gamepad; NFC aparece después de cámara; micrófono y cámara conservan el texto descriptivo actual.

**Proposed:** mantener «Ajustes de transmisión» en el orden Resolución → Transporte → Escalado. Después mostrar:

1. **Gamepad:** Volumen, NFC, Micrófono, Cámara.
2. **Controles:** Mostrar botones, Distribución, Controles táctiles → «Remapear botones táctiles», Controles físicos → «Remapear botones físicos».
3. **HUD:** fps, Mostrar slider de métricas.
4. **Debug:** mantener como está.

Solo cambia el orden y los rótulos visibles; IDs, ajustes, comportamiento y persistencia permanecen intactos.

## 3. Motivation

Solicitud del owner: «Deja el menú en este orden» con el orden y rótulos enumerados en el pedido. «como esta están bien» se interpreta como mantener sin cambios el contenido/comportamiento de Debug.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ | No | Organización y rótulos de UI | None |
| SPEC-002 | Yes | Precisa orden y etiquetas | Añadir R30, versión 1.25.0 |
| ARCH | No | Sin cambio de límites | None |
| DES-002 | Yes | Documenta estructura y rótulos del drawer | Actualizar a 0.20.0 |
| TEST-061 | Yes | Verifica secciones, subtítulos y orden de controles | Extender suite existente |
| Code | Yes | Reordenar y etiquetar vistas existentes; conservar IDs | Layout, strings y TEST-061 |
| Data / migrations | No | Preferencias intactas | None |
| Integrations / contracts | No | Sin cambio de wire o integración | None |

## 5. Options considered

1. Reordenar las vistas existentes y ajustar sus recursos de texto — coincide con la lista explícita y conserva el comportamiento.
2. Do nothing — deja el menú distinto del orden solicitado.

## 6. Decision

- **Outcome:** Approved / Applied
- **Rationale:** el owner especificó directamente la secuencia, las agrupaciones y los rótulos. Se conservan IDs y controladores; Debug no cambia.
- **Rollout:** mismo cambio de UI, sin migración.

## 7. Execution checklist

- [x] SPEC-002 actualizado a 1.25.0 con R30
- [x] DES-002 actualizado a 0.20.0
- [x] TEST-061 extendido y matriz de trazabilidad registrada
- [x] Índice de CR actualizado
- [x] Drawer Android actualizado; verificación de compilación reportada al completar

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto, aprobado y aplicado a solicitud del owner |
