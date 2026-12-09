# Change Request (CR) — CR-173 — Twinpad

| | |
|---|---|
| ID | CR-173 |
| Title | Eden Duo: el táctil del teléfono llega también al juego y sobrevive a reabrir la app |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-01 |
| Decided | 2026-12-01 |
| Decided by | Owner («falta el tactil» / «el tactil maneja el cursor … revisa el comportamiento cemu») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §7 (párrafo del host Eden Duo), §11 (R15) |
| Current version → new version | SPEC-006 `1.39.0 → 1.40.0` |

## 2. Requested change

**Current (R15, CR-170):**

```text
**Consume el táctil del `input_report`** (`touch_x`/`touch_y`/`touch_pressed`,
SPEC-004 §4) traduciéndolo a los gestos down/move/up de la capa táctil de la
Segunda pantalla, con las coordenadas normalizadas a la imagen publicada …
El táctil nativo del panel sigue operativo y gana el último que escriba.
```

**Proposed:** añadir, sin tocar el wire:

```text
… de la capa táctil de la Segunda pantalla … y, mientras el juego corre con la
Segunda pantalla presente (`SecondScreenPresent`), el mismo dedo alimenta
también el panel táctil de la consola (lo que en Cemu es `tpData` del GamePad):
un toque del teléfono no es solo la página del mod cuando el juego compatible
puede leerlo. Sin Segunda pantalla el dedo no toca la consola y el táctil del
juego lo sigue dando el ratón.

**Orden de los `input_report`:** `seq` es estrictamente creciente dentro de una
sesión (SPEC-004 R2), y una sesión nueva —la app reabierta, el canal del gamepad
reiniciado— vuelve a 0 aunque el canal primario Server↔host siga abierto. El
adaptador reconoce ese 0 como serie nueva y aplica sus reportes; si no, el
teléfono queda mudo (botones, sticks, inercia y táctil) hasta reconectar.
```

## 3. Motivation

El owner reporta que «falta el táctil» y que, cuando toca el teléfono, el dedo
«maneja el cursor … lo detecta como el táctil del mando virtual», y pide comparar
con Cemu. La reproducción en vivo (Eden + Servidor + teléfono por adb) muestra:

1. **El toque sí llega a la integración.** Con el build actual el log de Eden
   registra el borde de contacto con sus coordenadas del panel
   (`Twinpad: toque del teléfono en la Segunda pantalla (801, 481)`), así que la
   mitad de CR-170 funciona: el runtime del mod recibe el dedo sobre su lienzo y
   la página responde (fila de personaje resaltada en la captura del teléfono).
2. **Pero el juego no lo ve.** En Cemu el toque del teléfono acaba en
   `apply_twinpad_input` → `status.tpData` (`integrations/cemu/.../VPADController.cpp`),
   es decir, en el **panel táctil del GamePad que lee el juego**. En Eden el
   `input_report` solo alimentaba la capa táctil de la Segunda pantalla; el panel
   de la consola (`InputCommon::TouchScreen`) seguía recibiendo únicamente el
   ratón del PC (`bootmanager.cpp`). Eso es lo que el owner describe como
   «el táctil maneja el cursor»: el dedo mueve la interfaz de la página, no el
   táctil que el juego compatible consume.
3. **El `seq` del teléfono se reinicia y el host lo tiraba.** El canal primario
   Server↔host sobrevive a reabrir la app, y `TwinpadClient` descartaba todo
   reporte con `seq <= mLastSeq`; al volver la app a `seq = 0` el teléfono
   quedaba mudo mientras el socket siguiera vivo (ni pad, ni inercia, ni táctil).

R15 ya prometía consumir el táctil del `input_report`; lo que faltaba era que el
juego compatible pudiera leerlo, y que la serie reiniciada de la app no se
confundiera con un reporte viejo.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | Misma Segunda pantalla; sin campos nuevos | None |
| SPEC-004 | No | El wire no cambia: `seq` y `touch_*` ya están definidos | None |
| SPEC-006 | Yes | §7 y R15 (texto del host Eden Duo) | Update (1.40.0) |
| Wire / Servidor | No | Ni campos ni mensajes nuevos; el Servidor no cambia | None |
| Code | Yes | `integrations/eden-duo`: `Core/TwinpadProtocol.h` (`InputSequenceGate`), `Client/TwinpadClient.{h,cpp}` y `yuzu/main_window.cpp` (`PumpTwinpadTouch`) | ~60 líneas |
| Tests | Yes | TEST-0279 (host) | Add |

## 5. Options considered

1. **Táctil a la página + al panel de la consola con Segunda pantalla presente
   (elegida).** El dedo hace lo que en Cemu: la página del mod sigue recibiendo
   el gesto (es su superficie) y además el juego compatible lee el contacto en su
   panel táctil, con las mismas coordenadas normalizadas 0..1 que usa el ratón.
2. Solo panel de la consola, retirando el gesto de la página: rompe CR-170, donde
   la página es la superficie táctil cuando el teléfono es la única salida.
3. Un mensaje o capability nuevos para distinguir «toque de página» de «toque de
   juego»: cambia el wire y el contrato de SPEC-004, fuera de alcance.
4. Dejar el `seq` como estaba: la app reabierta deja el teléfono mudo hasta
   reconectar el host, sin ningún aviso.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** se cumple la paridad con Cemu (`tpData`) sin tocar el wire ni el
  Servidor, y se corrige el descarte de la serie nueva del `seq`. El ratón del PC
  sigue alimentando el táctil cuando no hay Segunda pantalla.
- **Rollout:** mismo release del adaptador; sin migración.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.40.0, changelog con CR-173)
- [x] Tests added/updated (TEST-0279)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (submódulo `integrations/eden-duo`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-01 | Owner + Buffy (agente) | Abierto y aplicado: el táctil del teléfono alimenta también el panel de la consola con Segunda pantalla presente, y la serie nueva de `seq` se acepta |
