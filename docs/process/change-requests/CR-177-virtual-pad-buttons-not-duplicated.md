# Change Request (CR) — CR-177 — Twinpad

| | | |
|---|---|---|
| ID | CR-177 |
| Title | Con una integración seleccionada que consume inputs el Servidor no espeja botones ni sticks en el DualSense virtual (A/B dejan de duplicarse) |
| Type | `Behavior change` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner (petición directa: «cuando presiono a o b parece detectar ambos a la vez, revisa que pasa» y «1. Haz el CR») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-004` |
| Sections | §8.4 (mando virtual del Servidor) |
| Current version → new version | `SPEC-004 1.25.0 → 1.26.0` |

## 2. Requested change

**Current:**

```text
Por cada `input_report` aceptado del dueño de inputs de la sesión el Servidor
actualiza un DualSense virtual (report id `0x01`, 64 bytes, repetido a 100 Hz)
con sticks, D-pad, los 12 botones —`Home` → `PS`, `extra_2` → click del
touchpad—, triggers y muestras inerciales. Con cualquier integración
seleccionada no publica el touchpad: ni el punto de contacto ni el click de
`extra_2`. (…)
```

**Proposed:**

```text
Por cada `input_report` aceptado del dueño de inputs de la sesión el Servidor
actualiza un DualSense virtual (report id `0x01`, 64 bytes, repetido a 100 Hz)
con sticks, D-pad, los 12 botones —`Home` → `PS`, `extra_2` → click del
touchpad—, triggers y muestras inerciales. Con cualquier integración
seleccionada no publica el touchpad: ni el punto de contacto ni el click de
`extra_2`. (…)

**Un solo destino del input (CR-177):** si la integración seleccionada anuncia
la capability `input_consumption`, su Plugin ya aplica el `input_report` al
juego y el Servidor NO espeja ese reporte en el DualSense virtual: el mando
queda en neutro (sin botones, sticks, triggers, inercia ni touchpad). Si la
integración seleccionada no anuncia la capability (Cemu, por ejemplo) o no hay
integración seleccionada, el mando virtual sigue reflejando el reporte como
hasta ahora —en el primer caso, sin touchpad por CR-176—.
```

## 3. Motivation

El owner reporta que al pulsar **A** o **B** en el teléfono el juego «detecta los
dos a la vez». Medido en el banco (RetroArch de este repo + Servidor + core
melonDS DS, 2026-12-10):

- El wire y el Plugin no duplican nada: `button_a` es el bit 0 y `button_b` el
  bit 1 en `core/src/input.rs`, `TwinpadProtocol.h`, `TwinpadPad::mapInput` y
  `ProtocolConstants.kt`; `twinpad_host_input` devuelve un único `RETRO_DEVICE_ID_JOYPAD_*`
  por bit.
- El Servidor sí entrega la misma pulsación dos veces: por el Plugin al core y,
  a la vez, al DualSense virtual (`server/src/main.rs`, `virtual_pad_ref.update`
  /`update_without_touch`), que el SO y RetroArch leen como gamepad.
- El log del banco lo confirma: `[Input] Device 1, "Twinpad DualSense"
  (054c:0ce6, udev): new, in slot 0` y RetroArch mantiene abierto
  `/dev/input/event23` (nodo del mando virtual), con lo que el puerto 0 suma el
  Plugin y el mando virtual.
- Las dos rutas no coinciden en el criterio: el Plugin mapea por **etiqueta**
  (`button_a` → RetroPad A) y el DualSense virtual por **posición** (`button_a`
  → Cross, abajo), y RetroArch vuelve a mapear el mando por posición (Cross →
  RetroPad B). Resultado: pulsar A entrega A por el Plugin y B por el mando;
  pulsar B entrega B y A.

Es el mismo patrón que CR-176 resolvió para el touchpad: con un Plugin
seleccionado el input ya tiene destino en el juego y no debe duplicarse en el
mando virtual del SO. La señal es la capability que el host anuncia en su
`game_announce` (SPEC-006 §4): RetroArch anuncia `[second_screen,
input_consumption]`; Cemu anuncia solo `[second_screen, audio]`, así que
conserva el espejo mientras su adaptador no declare la capability (fuera del
alcance de este CR).

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 | No | La Signature, el wire y el mando virtual del SO siguen existiendo | None |
| SPEC-004 | Yes | §8.4: con integración que consume inputs el mando virtual no refleja el reporte | Update (1.26.0) |
| SPEC-006 | No | `input_consumption` ya forma parte de `CAPABILITIES` y del manifiesto | None |
| ARCH / DES | No | No cambia el reparto de responsabilidades ni el protocolo | None |
| `server/integrations.json` | No | La regla usa la capability **anunciada** por el Plugin vivo, no el manifiesto | None |
| Code | Yes | `server/src/games.rs` (consulta de capability) y `server/src/main.rs` (espejo condicionado) | Small |
| Tests | Yes | La integración que consume inputs suprime el espejo; `generic` y sin selección lo conservan | TEST-0288 |

## 5. Options considered

1. **No espejar el reporte cuando la integración consume inputs (elegida).**
   Una sola regla para todas las integraciones, con el dato que ya publica el
   manifiesto; no toca wire, app ni Plugin.
2. Cambiar el mapeo del Plugin a posiciones (A del wire → RetroPad B) para que
   coincida con el mando virtual — rompe la expectativa de etiqueta del owner y
   la paridad con Cemu, que aplica A→A.
3. Ignorar en RetroArch el dispositivo «Twinpad DualSense» al fusionar inputs —
   arreglo solo para un host; Cemu/Eden/Dusklight seguirían duplicando si leen
   el mando virtual.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el `input_report` ya llega al juego por el Plugin cuando la
  integración declara `input_consumption`; espejarlo en el DualSense virtual
  duplica cada botón en el SO y las dos rutas discrepan de criterio
  (etiqueta frente a posición). El mando virtual conserva su función de gamepad
  del sistema cuando no hay integración que consuma inputs.
- **Rollout:** mismo release; sin migración ni cambio de wire.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.26.0)
- [x] Dependent documents updated (compatibilidad)
- [x] Tests added/updated (TEST-0288)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change applied in the worktree (commit pending)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: con una integración seleccionada que declara `input_consumption` el Servidor deja el DualSense virtual en neutro en vez de espejar el `input_report`; `generic` y sin selección conservan el espejo |
