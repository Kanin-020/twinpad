# Change Request (CR) — CR-190 — Twinpad

| | |
|---|---|
| ID | CR-190 |
| Title | El frame del host llega al encoder sin esperas añadidas: recogida del SDK y cadencia de captura de Dusklight |
| Type | `Optimization` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Owner (chat: «revisa el resto de las integraciones y el client-sdk») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | ninguno (timing interno; ningún contrato ni versión cambia) |
| Sections | SPEC-003 §4.1 ya exige «publicar cada AU en cuanto captura+encoder lo permiten» |
| Current version → new version | — |

## 2. Requested change

**Current (al abrir el CR):**

```text
1. SDK (client-sdk, Client::workerMain): el hilo de red espera en `select` hasta
   15 ms cuando el teléfono no manda nada (kIdleWaitMs). `publishFrame` avisa a
   `mWake`, pero el bucle solo espera en `mWake` en la rama de reconexión, así
   que un frame publicado espera al siguiente timeout del `select` antes de
   codificarse: hasta 15 ms añadidos, y le pasa a TODOS los hosts (Cemu,
   Dusklight, Eden Duo, RetroArch).

2. Dusklight (twinpad::tick): se alterna un tick que pide la captura
   (`request_capture`) con otro que la recoge (`take_capture`) y la publica. Al
   publicar se marca `sCaptureArmed = false` y la siguiente captura se pide en
   el tick siguiente: solo se captura un frame de cada dos, así que la imagen
   publicada es, de media, más vieja de lo que la API permite.
```

**Proposed / Applied (2026-12-12):**

```text
1. SDK: `kIdleWaitMs` pasa de 15 a 3 ms. La recogida de un frame publicado queda
   acotada en 3 ms y el coste en reposo (unas 333 vueltas por segundo) no se
   nota. No cambia el contrato ni el reparto de hilos: el encode sigue en el
   hilo de red, nunca en el de juego.

2. Dusklight: al recoger una captura se pide la siguiente en el mismo tick, así
   que siempre hay una en vuelo (sigue habiendo una sola, igual que antes) y no
   se pierde un frame entre capturas.
```

## 3. Motivation

Tras CR-188 (receptor Android) y CR-189 (Cemu), la revisión del resto del camino
imagen encontró dos esperas que no dependen del juego ni de la red:

- el SDK espera hasta 15 ms antes de codificar un frame ya publicado, en los
  cuatro hosts;
- Dusklight captura un frame de cada dos, de modo que el teléfono ve imágenes
  más antiguas que las que su API de captura permite.

Eden Duo (`PollPresentCapture` recoge cada frame en cuanto la GPU termina) y
RetroArch (publica el cuadro en el mismo bucle tras `retro_run`) no añaden
esperas en el adaptador: se revisaron y no se tocan.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 | no | La latencia objetivo (NFR-001) no cambia; la realizada baja | none |
| SPEC-003 | no | §4.1 se cumple mejor; sin campos ni wire nuevos | none |
| SPEC-006 | no | Anuncio, detección y SDK iguales | none |
| ARCH / ADR-012 | no | Mismos hilos y misma frontera (encode en el hilo de red) | none |
| DES-004 | no | Solo adapta Cemu | none |
| SDK tests | no | `twinpad_client_test` sigue pasando | none |
| Code | yes | `client-sdk/.../Client/TwinpadClient.cpp` (constante y comentario); `integrations/dusklight/.../TwinpadHooks.cpp` (orden de captura) | 2 archivos |
| Wire / Android / Servidor | no | Sin cambios | none |

## 5. Options considered

1. **Bajar el timeout del `select` del SDK y renovar la captura en el mismo tick
   en Dusklight** — cambios pequeños, sin hilos nuevos ni contrato nuevo.
2. Despertar el `select` del SDK con un pipe/eventfd — en Windows `select` solo
   atiende sockets, así que exigía una rama por plataforma; no compensa 3 ms.
3. Codificar en `publishFrame` — bloquearía el hilo de juego con el encoder.
4. No hacer nada — quedan 15 ms fijos por frame en todos los hosts y la mitad de
   la cadencia en Dusklight.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 quita las dos esperas sin tocar contrato, hilos ni
  dependencias, y deja el código portable.
- **Rollout:** misma entrega. La medición física con cada host queda pendiente
  (no hay dispositivo ni ROM en este entorno).

## 7. Execution checklist

- [x] Target document(s) updated (ninguno: no cambia contrato ni versión)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (sin test nuevo: cambio de constante y de orden)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: `kIdleWaitMs` 15 → 3 ms en el SDK y captura de Dusklight renovada en el mismo tick |
