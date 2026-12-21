# Change Request (CR) — CR-178 — Twinpad

| | | |
|---|---|---|
| ID | CR-178 |
| Title | Cemu anuncia `input_consumption` en su `game_announce` para que el Servidor no espeje sus inputs en el DualSense virtual |
| Type | `Behavior change` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner (petición directa: «Haz que el adaptador de Cemu anuncie input_consumption para que también deje de duplicar en el mando virtual») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-006` |
| Sections | §7 R12 (regla del host Cemu) |
| Current version → new version | `SPEC-006 1.42.0 → 1.43.0` |

## 2. Requested change

**Current:**

```text
R12 (CR-013/CR-174): al conectar Cemu/Twinpad, crear un VPAD temporal en memoria
para cada jugador Twinpad (1 y 2) solo si no existe uno; reutilizar sin modificar
el VPAD existente; nunca persistir el temporal; retirarlo al desconectar y
preservar cualquier controlador configurado que haya reemplazado ese temporal.
El `input_report` con `player:1` va al VPAD 0 y `player:2` al VPAD 1; jugadores
>2 no se aplican en Cemu.
```

**Proposed:**

```text
R12 (CR-013/CR-174/CR-178): al conectar Cemu/Twinpad, crear un VPAD temporal en
memoria para cada jugador Twinpad (1 y 2) solo si no existe uno; reutilizar sin
modificar el VPAD existente; nunca persistir el temporal; retirarlo al
desconectar y preservar cualquier controlador configurado que haya reemplazado
ese temporal. El `input_report` con `player:1` va al VPAD 0 y `player:2` al
VPAD 1; jugadores >2 no se aplican en Cemu. Cemu se anuncia con
`game_id="cemu"` y `capabilities` [second_screen, audio, input_consumption]:
su adaptador aplica el `input_report` al VPAD, así que el Servidor no lo
espeja además en el DualSense virtual (SPEC-004 §8.4, CR-177).
```

## 3. Motivation

CR-177 dejó la regla de «un solo destino del input»: el Servidor deja de
espejar el `input_report` en el DualSense virtual cuando la integración
seleccionada **anuncia** `input_consumption`. RetroArch, Eden Duo y Dusklight
ya la anuncian; Cemu no, aunque su adaptador aplica el mismo `input_report` al
VPAD de cada jugador (SPEC-006 R12). Con Cemu seleccionado, el Servidor seguía
publicando la pulsación en el mando virtual, de modo que un juego que también
lee ese mando recibe cada botón dos veces —el defecto que el owner reportó como
«presiono a o b y detecta ambos a la vez»—.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | El destino del `input_report` en el juego no cambia | None |
| SPEC-006 | Yes | §7 R12: Cemu anuncia `input_consumption` | Update (1.43.0) |
| SPEC-004 | No | §8.4 ya define la supresión por capability anunciada (CR-177) | None |
| `server/integrations.json` | Yes | La entrada `cemu` declara las mismas capabilities que su anuncio | Add `input_consumption` |
| Code | Yes | `integrations/cemu` (`TwinpadClient::AnnounceLine`) | Small |
| Wire | Yes | Solo el contenido de `game_announce` (capability ya existente en §4) | Compatible |
| Tests | Yes | El anuncio de Cemu declara la capability y sigue siendo una línea NDJSON válida | TEST-0289 |

## 5. Options considered

1. **Anunciar `input_consumption` desde el adaptador (elegida).** Usa el canal
   que SPEC-006 ya define para declarar capacidades; el Servidor no necesita
   casos especiales por `game_id`.
2. Lista fija de hosts que consumen inputs en el Servidor — contradice el
   diseño dirigido por manifiesto/anuncio y obliga a tocar código por integración.
3. No hacer nada — Cemu sigue duplicando los botones en el mando virtual.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el adaptador de Cemu ya aplica el `input_report` al VPAD; su
  anuncio estaba incompleto. Declararlo activa en el Servidor la regla de
  CR-177 sin cambios de wire ni de comportamiento del juego.
- **Rollout:** mismo release; el anuncio es compatible (la capability ya forma
  parte de las permitidas en SPEC-006 §4).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.43.0)
- [x] Dependent documents updated (manifiesto del Servidor)
- [x] Tests added/updated (TEST-0289)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change applied in the worktree (commit pending)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: el anuncio `game_announce` de Cemu declara `capabilities` [second_screen, audio, input_consumption] y el Servidor deja de espejar sus inputs en el DualSense virtual |
