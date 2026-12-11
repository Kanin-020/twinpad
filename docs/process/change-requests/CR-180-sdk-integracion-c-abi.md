# CR-180 — SDK de integración en C ABI como única implementación del wire

| | |
|---|---|
| ID | CR-180 |
| Title | Un SDK de integración (`client-sdk`, C ABI) compartido por todos los hosts, en lugar de una copia del protocolo por integración |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner del proyecto (usuario) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 (§11 R18, §12, §16), ARCH §2 |
| Sections | §11, §12, §16 |
| Current version → new version | `1.43.0 → 1.44.0` |

## 2. Requested change

**Current:** cada integración mantiene su propia copia del wire, del transporte y
del encoder dentro del fork del emulador, y se anuncia como quiera:

```text
integrations/retroarch/twinpad/src/{Core,Client,Video}   ~2.294 líneas
integrations/eden-duo/src/twinpad/{Core,Client,Video}    ~2.009 líneas
integrations/dusklight/src/dusk/twinpad/{Core,Client,Video} ~1.792 líneas
integrations/cemu/src/Cafe/Twinpad/{Core,Client,Video}   ~4.777 líneas
```

**Proposed:** una sola implementación del wire en el repo Twinpad, con frontera
C, que todos los hosts enlazan. El adaptador aporta solo sus enganches.

```text
client-sdk/
  include/twinpad_client.h     contrato C (ABI 1)
  src/twinpad_client.cpp       fachada C sobre el cliente C++
  src/twinpad/sdk/Core         wire NDJSON, base64url, socket
  src/twinpad/sdk/Client       anuncio, reconexión, hilo de red, snapshots
  src/twinpad/sdk/Video        H.264 + encuadre de relación de aspecto
  test/client_sdk_test.cpp     TEST-0291
```

Nuevas reglas:

- **R18 (CR-180):** el producto mantiene un **SDK de integración** en C ABI
  (`client-sdk/`, librería `twinpad-client`) como única implementación del canal
  Servidor↔Plugin: anuncio, `game_frame`, `input_report`, `video_config` y el
  encuadre del cuadro. Cada adaptador enlaza esa librería y aporta solo sus
  enganches (de dónde sale el frame, a dónde va el táctil, qué hace con el
  input). Ningún adaptador mantiene copia propia del protocolo, del socket ni
  del encoder. El wire **no cambia** para Android ni para el Servidor.

## 3. Motivation

Evidencia medida en este repositorio:

1. **Duplicación casi literal.** Eden y Dusklight son el mismo código:
   `Core/TwinpadSocket.cpp` 228 vs 228 líneas (6 distintas),
   `Video/TwinpadH264.cpp` 330 vs 330 (8 distintas),
   `Core/TwinpadProtocol.cpp` 681 vs 589 (108 distintas). Cuatro copias suman
   ~10,9k líneas de protocolo/transporte/encoder.
2. **La divergencia ya causó defectos de producto.** El mismo `button_a` cae en
   distinta posición física según el host (RetroArch mapea al RetroPad y veía B;
   CR-177, SPEC-004 §8.4). Es el síntoma de que cada host interpreta el contrato
   a su manera.
3. **Verificación desigual.** La suite de host de Dusklight no se puede
   compilar en este equipo (falta gtest) y los tests de Cemu exigen un build
   completo; un cambio del wire hoy se valida cuatro veces, o ninguna.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | El SDK sigue sirviendo el modelo B | none |
| SPEC-006 | yes | Nueva R18 y fila de contrato; el wire no cambia | update (§11, §12, §16) |
| ARCH | yes | Nuevo componente «SDK de integración» | update (§2 + changelog) |
| ADR-012 | yes | Frontera C ABI y forma de entrega | new |
| DES-004 | no | Sigue describiendo el adaptador Cemu; el SDK no cambia su comportamiento | none |
| TEST-0291 | yes | Nuevo test de host del SDK | add |
| Code | yes | `client-sdk/` (esqueleto completo y compilando) + migración por host | `client-sdk` en este CR; cada host en su CR |
| Data / migrations | no | Sin cambios de datos | none |
| Integrations / contracts | yes | Los forks pasan a enlazar la librería en vez de copiar | pin por host, uno por CR |

## 5. Options considered

1. **SDK compartido con frontera C ABI** — elegida: una sola implementación,
   testeable en host, y los adaptadores quedan reducidos a enganches.
2. **Mantener las copias y añadir solo un test de conformidad** — no elimina la
   duplicación ni la deriva; cada arreglo se escribe cuatro veces.
3. **Mover todo al Servidor y servir un sidecar por host** — añade un proceso y
   latencia sin resolver nada del adaptador.
4. **Do nothing** — la duplicación crece con cada host nuevo (decky incluido) y
   los defectos de posición de botones seguirán apareciendo uno a uno.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el coste de mantener cuatro copias del mismo protocolo ya se
  está pagando en defectos de producto y en verificación desigual; una librería
  con frontera C compila en los cuatro hosts (y en Windows) y concentra el wire
  en un sitio con su test.
- **Rollout:** el SDK entra en este CR con su test; la migración de cada host va
  en su propio CR (RetroArch, Cemu, Eden Duo, Dusklight) reutilizando el pin.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.44.0, changelog con CR-180)
- [x] Dependent documents updated (ARCH §2, ADR-012, índices)
- [x] Tests added/updated (TEST-0291)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (`client-sdk/`, compilando y en verde)
- [ ] Migración de los hosts (CR-181 y siguientes)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: SDK de integración en C ABI con TEST-0291 |
