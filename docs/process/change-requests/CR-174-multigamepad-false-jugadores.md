# Change Request (CR) — CR-174 — Twinpad

> **What this is:** a controlled, reviewable change to an approved artifact (REQ, SPEC, ARCH, DES, guidelines, strategy). It records what, why, impact and decision.
> **What it is NOT:** a bug report (use the issue tracker) or a discussion thread — keep it decidable.

| | |
|---|---|
| ID | CR-174 |
| Title | Modo `multigamepad:false`: medios y táctil compartidos, inputs de un jugador distinto por teléfono |
| Type | `New behavior` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-09 |
| Decided | 2026-12-09 |
| Decided by | Owner (petición directa) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-006`, implementación del Servidor y de los adaptadores host |
| Sections | SPEC-006 §4, §7, §11 (R8/R12/R14/R15 y R16 nueva), §12, §16 y changelog |
| Current version → new version | `1.40.0 → 1.41.0` |

## 2. Requested change

**Current:**

```text
El Servidor retiene un último input_report por sesión y lo reenvía al Plugin
seleccionado sin campo de jugador; el Plugin lo aplica siempre al Jugador 1
(R12/R14/R15). El `input_owner` global deja que solo la primera sesión envíe
inputs. El audio, el rumble y las demandas (cámara, micrófono, teclado,
telemetría) se consumen de colas únicas: dos sesiones del mismo juego compiten
por cada elemento. El táctil se aplica siempre al panel del Jugador 1.
```

**Proposed:**

```text
`multigamepad:false`: todos los teléfonos de la misma sesión de juego comparten
vídeo, audio, táctil y estado del juego, pero cada uno aporta los inputs de un
jugador distinto. El Servidor asigna a cada sesión un jugador estable por
`game_id` (1..10; el primero libre de menor número, reutilizando huecos) al
seleccionar el juego o al reanudar; el jugador se libera al terminar la sesión o
al cambiar de juego.

Wire Servidor→Plugin: `input_report` gana `player` opcional, entero 1..10,
presente solo en la copia que el Servidor envía al Plugin. Android→Servidor no
lo envía y el Servidor lo sobrescribe siempre; un `player` recibido desde una
sesión Android se rechaza como mensaje inválido (E4 de SPEC-001). El Plugin
filtra `seq` por jugador, porque cada teléfono mantiene su propia serie.

El vídeo ya es compartido (`latest_frame` por juego). El audio PCM se difunde a
todas las sesiones seleccionadas: cada una recibe su propio `audio_start` y los
mismos chunks posteriores, con su propio `seq` de audio. Los patrones de rumble
también se difunden. Las demandas del juego (`camera_request`, `mic_request`,
`keyboard_request`) y la telemetría `video_stage_stats` se publican a todas las
sesiones del juego seleccionado. Los datos del dispositivo (`camera_frame`,
`mic_chunk`, `amiibo_tag`, `keyboard_input`) siguen siendo del Jugador 1: el
Servidor descarta los de sesiones con `player` distinto de 1.

El táctil compartido es el del Jugador 1; los `touch_*` de jugadores >1 no
alimentan el panel táctil del host. El volumen local del audio sigue siendo una
decisión de cada teléfono y no viaja en el wire.

`multigamepad:true` conserva el comportamiento histórico (una sola sesión dueña
de inputs, sin reparto de jugadores) y no se activa en ninguna integración en
este CR; la pantalla independiente por teléfono sigue fuera de alcance.

Mapeo por adaptador (los parsers aceptan el wire 1..10; cada adaptador ignora
los jugadores fuera de su rango):
- Cemu: `player` 1→VPAD 0 y 2→VPAD 1; jugadores >2 no se aplican.
- Eden Duo: `player` 1..10→Npad 0..9; táctil e inercia se aplican al Npad del
  jugador que las envía, salvo el táctil de jugadores >1, que se ignora.
- Dusklight: `player` 1..4→puerto configurado + (player−1), sin desalojar
  puertos ocupados; los jugadores cuyo puerto no está libre no se aplican.
- RetroArch: `player` 1..8→puerto player−1; el táctil solo se aplica al
  Jugador 1.
```

## 3. Motivation

El owner pidió implementar el modo `multigamepad:false` con medios compartidos e
inputs por jugador. El manifiesto ya declara el campo en `false` para todas las
integraciones, pero el Servidor no asigna jugadores y los adaptadores aplican
todo al Jugador 1; además, las colas destructivas hacen que dos teléfonos del
mismo juego se repartan el audio y las demandas en vez de compartirlos. La
semántica queda fijada por el owner: `true` = cada Twinpad muestra una pantalla
diferente; `false` = todos ven lo mismo y cada uno juega como un jugador.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | AC-1..AC-7 no cambian; el reparto de jugadores es una forma de cumplir el relay de inputs | none |
| SPEC-006 | yes | Nuevo campo `player`, R16, reparto de medios y reglas de táctil/dispositivo | update to 1.41.0 |
| ARCH | no | El Servidor sigue coordinando sesiones y relays; no cambia un límite de componente | none |
| DES-004 | no | El adaptador Cemu implementa el mapeo; se documenta en el README del adaptador | none (fuera de este CR) |
| TEST-0282 | yes | Reparto estable de jugadores y wire `player` en el Servidor | new |
| TEST-0283 | yes | Dos sesiones comparten audio/demandas y reciben inputs con jugadores distintos | new |
| TEST-0284 | yes | Parsers de host aceptan `player` y filtran `seq` por jugador | new (host) |
| Code | yes | `core/src/input.rs`, `server/src/main.rs`, `server/src/games.rs`, roster nuevo y adaptadores Cemu/Eden/Dusklight/RetroArch | medium |
| Data / migrations | no | Sin estado persistido; el roster vive en memoria | none |
| Integrations / contracts | yes | `input_report` Servidor→Plugin gana un campo opcional; Android→Servidor no cambia | version bump of SPEC-006 |

## 5. Options considered

1. Reparto de jugador por sesión con `player` en el wire Servidor→Plugin y
   difusión de medios — mantiene el wire Android intacto y permite que cada
   adaptador mapee al mando correcto.
2. Repartir jugadores solo por orden de conexión — se rompe al reanudar o al
   cambiar de juego y no permite reutilizar huecos.
3. Do nothing — dos teléfonos seguirían compitiendo por audio y demandas, y
   todos los inputs se aplicarían al Jugador 1.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el owner fijó la semántica y pidió implementarla; la opción 1
  conserva el contrato Android y hace explícito el jugador en el único tramo
  donde hace falta.
- **Rollout:** misma release; sin migración de datos.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST IDs)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-09 | Owner + Buffy (agente) | Opened and approved |
