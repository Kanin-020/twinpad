# ADR-012 — SDK de integración con frontera C ABI, enlazado por cada host

| | |
|---|---|
| ID | ADR-012 |
| Title | El wire Servidor↔Plugin vive en una única librería con frontera C ABI |
| Version | 1.0.0 |
| Status | `Accepted` |
| Date | 2026-12-10 |
| Deciders | Owner del proyecto (usuario) |
| Affects | SPEC-006 §11 R18/§12, ARCH §2, `client-sdk/` |

## 1. Context

Cada integración forkea un emulador y arrastraba su propia implementación del
canal Servidor↔Plugin: wire NDJSON, socket, reconexión, H.264 y encuadre. Eden y
Dusklight son el mismo código casi byte a byte (socket: 6 líneas distintas;
encoder: 8), y Cemu mantiene además dos mapeos de input distintos. El resultado
ya se ve en producto: el mismo `button_a` cae en distinta posición según el host
(CR-177) y la verificación depende de qué suite logre compilar cada fork.

RetroArch ya resolvió la mitad del problema con un patrón válido: una biblioteca
con funciones C (`twinpad_*`) que el fork carga y consume con structs planos.

## 2. Problem

¿Cómo se comparte la implementación del wire entre cuatro forks de emuladores
distintos (C++, tres ABIs y sistemas de build distintos), sin acoplar el
producto a ninguno y sin romper el contrato con Android y el Servidor?

## 3. Options considered

### Option A — Librería con frontera C ABI (`client-sdk`) — elegida

- **Pros:** compila igual en Linux y Windows; la ABI C sobrevive a cambios de
  compilador y de STL; cada host solo aporta enganches; el wire se prueba una
  vez en host (`TEST-0291`) sin emulador; el fork deja de contener lógica de
  producto.
- **Cons:** la frontera hay que mantenerla pequeña (sin tipos ricos ni
  callbacks con STL); obliga a versionar el ABI.

### Option B — Cabecera C++ compartida (header-only)

- **Pros:** cero fricción de build.
- **Cons:** obliga a recompilar todo el fork con la misma STL/flags y filtra
  tipos de C++ por la frontera; los cuatro forks no comparten toolchain.

### Option C — Copiar y sincronizar a mano con un test común

- **Pros:** ningún cambio de arquitectura.
- **Cons:** no elimina la deriva; cuatro arreglos por defecto.

## 4. Decision

El wire, el transporte, el H.264 y el encuadre viven en **una librería del repo
Twinpad** (`client-sdk/`, objetivo `twinpad-client`), con **frontera C ABI**
(`include/twinpad_client.h`, `TWINPAD_CLIENT_ABI = 1`). Cada host enlaza la
librería (estática en el fork) y aporta solo sus enganches: de dónde sale el
frame, a dónde va el táctil y, si algún día se conserva, el mapeo del input.

La frontera no expone tipos del emulador ni de la STL: structs planos y punteros
válidos solo durante la llamada. El puerto IPC es configurable por el host
(`ipc_port`, 0 = 8421 de ADR-008).

## 5. Justification

- Elimina las cuatro copias (~10,9k líneas) y con ellas la deriva que produjo
  CR-177.
- Un único test de host cubre wire, encuadre y frontera; los tests por host
  quedan para lo que de verdad es del emulador.
- La ABI C es la misma decisión que ya tomó RetroArch y se puede reutilizar en
  Cemu, Eden Duo y Dusklight sin cambiar sus sistemas de build.

## 6. Consequences

**Positive:**
- Cambiar el wire es un cambio en un sitio, con un test ejecutable sin
  emulador.
- Un host nuevo (por ejemplo Decky) reutiliza la librería.

**Negative / trade-offs accepted:**
- Hay que versionar el ABI y mantener la frontera deliberadamente pobre.
- La migración de cada host es un CR propio: mientras se hace, conviven copias
  y librería.

**Neutral:**
- El wire no cambia: Android, Servidor y `integrations.json` siguen igual.

## 7. Compliance and validation

- Enforcement: TEST-0291 (anuncio con identidad y capabilities, parseo estricto
  de `input_report`, encuadre de CR-179, frontera C).
- Revisit trigger: si un host necesita callbacks con estado propio, o si el ABI
  tiene que crecer con tipos ricos, se reevalúa la frontera en una ADR nueva.

## 8. Related

| Relation | ID |
|---|---|
| Supersedes | - |
| Superseded by | - |
| Relates to | SPEC-006 §11 R18/§12, ADR-006, ADR-008, CR-180 |
| Contextualized in | ARCH §2 |
| Changed by CR | CR-180 |

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.0.0 | 2026-12-10 | Owner + Buffy (agente) | Accepted: SDK de integración en C ABI |
