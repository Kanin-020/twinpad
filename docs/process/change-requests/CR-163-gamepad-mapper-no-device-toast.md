# Change Request (CR) — CR-163 — Twinpad

| | |
|---|---|
| ID | CR-163 |
| Title | Android: «Remapear botones físicos» avisa cuando no hay mando físico en lugar de quedar deshabilitado |
| Type | Behavior change |
| Status | Applied |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (solicitud explícita) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-011, DES-002 |
| Sections | SPEC-011 §4, §6, §7.2, §9, §11; DES-002 §12 |
| Current version → new version | SPEC-011 0.2.6 → 0.2.7; DES-002 0.21.0 → 0.22.0 |

## 2. Requested change

**Current:** §7.2 de SPEC-011: «El drawer ofrece «Mando físico» con el modelo conectado y el perfil activo; sin mando conectado la acción está deshabilitada» (la implementación deja `btn_gamepad_mapper.isEnabled = false`, así que el clic no hace nada).

**Proposed:**

```text
§7.2  …; sin mando conectado la acción permanece disponible y al pulsarla
      la app avisa «No se detectó ningún mando físico» sin abrir el mapeador.
```

1. El botón «Remapear botones físicos» queda siempre habilitado.
2. Sin mando físico detectado, pulsarlo muestra el aviso «No se detectó ningún mando físico» y no abre el mapeador.
3. Con mando detectado, el comportamiento no cambia (abre el mapeador con el perfil activo).

## 3. Motivation

Solicitud del owner: «Remapear botones fisicos, si no hay y se le hace click al botón debe salir un toast que diga, "No se detecto ningun mando fisico"». Hoy el botón está deshabilitado y el usuario no recibe ninguna explicación.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | No | Misma capacidad de ajuste de controles físicos | None |
| SPEC-011 | Yes | §4, §6, §7.2, §9 AC-10 y §11 cambian para la acción sin mando | Actualizar a 0.2.7 |
| ARCH | No | Sin cambio de límites ni componentes | None |
| DES-002 | Yes | La fila del drawer documenta el aviso | Actualizar a 0.22.0 |
| TEST-061 | Yes | Comprueba que la acción sigue disponible sin mando | Extender suite existente |
| Code | Yes | Un string nuevo y el manejador del clic | `ui/PhysicalGamepadController`, `strings.xml` |
| Data / migrations | No | Sin preferencias nuevas | None |
| Integrations / contracts | No | Sin cambio de wire | None |

## 5. Options considered

1. Mantener el botón habilitado y avisar con un toast — el usuario entiende por qué no se abre el mapeador y puede conectar el mando sin adivinar.
2. Do nothing — el botón deshabilitado no explica la causa y el owner lo reporta como confuso.

## 6. Decision

- **Outcome:** Approved / Applied
- **Rationale:** el owner pidió explícitamente el aviso; el estado del botón deja de ser la única señal y el mapeador sigue sin abrirse sin mando (AC-7 intacto).
- **Rollout:** mismo cambio de UI, sin migración.

## 7. Execution checklist

- [x] SPEC-011 actualizado a 0.2.7 (§4, §6, §7.2, AC-10, §11)
- [x] DES-002 actualizado a 0.22.0
- [x] TEST-061 extendido y fila de trazabilidad actualizada
- [x] Índice de CR actualizado
- [x] Código Android actualizado; verificación de compilación reportada al completar

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto, aprobado y aplicado a solicitud del owner |
