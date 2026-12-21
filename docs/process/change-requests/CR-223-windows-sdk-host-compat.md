# Change Request (CR) — CR-223 — Twinpad

| | |
|---|---|
| ID | CR-223 |
| Title | Compatibilidad Windows del SDK de integración y de los adaptadores Cemu, Dusklight, Eden Duo y RetroArch |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-20 |
| Decided | 2026-12-20 |
| Decided by | Owner (pidió «obtengas todos los cambios de la rama main en windows y añadas compatibilidad completa a cemu dusklight eden-duo y retroarch para windows para que todos funcionen con twinpad correctamente») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-006`, `docs/integrations/compatibility.md` |
| Sections | SPEC-006 §4 (`keyboard_input`), §11 (R21 nueva), §16 y changelog |
| Current version → new version | SPEC-006 `1.56.0 → 1.57.0`; compatibilidad `0.2.14 → 0.2.15` |

## 2. Requested change

**Current:**

```text
SPEC-006 declara el host Cemu «Windows/Linux», pero el SDK de integración
(client-sdk) exige pkg-config y no encuentra OpenH264/FFmpeg en Windows; los
adaptadores Cemu, Dusklight, Eden Duo y RetroArch no documentan ni configuran
su build de Windows (el pegamento del plugin RetroArch no está activo en los
Makefiles de Windows y el puente NFC usa std::rename, que no reemplaza un
archivo existente allí). El workspace Rust del Servidor no compila en Windows
por dependencias Linux declaradas sin target y el stub de teclado de la PC no
cubre la ruta de Windows.
```

**Proposed:**

```text
SPEC-006 §4, fila `keyboard_input`: ...; en Windows no existe `/dev/uinput`:
el texto se descarta y la sesión sigue (CR-223).

SPEC-006 §11 gana R21:

- **R21 (CR-223):** el SDK de integración y los adaptadores que lo enlazan
  (Cemu, Dusklight, Eden Duo y RetroArch) compilan en Windows con la misma
  ABI C y sin cambios de wire. El SDK descubre OpenH264/FFmpeg por pkg-config
  cuando existe y, si no, por `OPENH264_ROOT`/`FFMPEG_ROOT` (o vcpkg) o por
  los targets FFmpeg del host (`FFmpeg::FFmpeg`/`FFmpeg::avcodec`); en Windows
  el plugin de RetroArch se llama `twinpad.dll`, el puente NFC reemplaza el
  archivo con `MoveFileExA` y el pegamento se activa con `HAVE_TWINPAD=1`.
  El teclado de la PC sin demanda (CR-199) no tiene `uinput` en Windows:
  descarta el texto y la sesión sigue. Ver TEST-0330.

docs/integrations/compatibility.md gana la nota de compilación Windows con
el estado del SDK, los cuatro adaptadores y la verificación pendiente de CI.
```

## 3. Motivation

El owner pidió integrar todos los cambios de `main` en la rama `windows` y
completar la compatibilidad Windows de Cemu, Dusklight, Eden Duo y RetroArch
para que todos funcionen con Twinpad. El SDK compartido y los adaptadores ya
tenían ramas Windows parciales (Winsock, `BOOST_OS_WINDOWS`, `LoadLibraryA` en
el pegamento de RetroArch), pero el configure fallaba sin pkg-config y faltaban
los nombres, dependencias y documentación específicos de Windows. El entorno
del agente no tiene MSVC, vcpkg, CMake generator ni ninja: la parte C++/CMake
se verificó por inspección y workflows de CI; el workspace Rust se verifica con
`cargo check --workspace --all-targets` y `cargo test -p twinpad-server`.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | El contrato de Plugin/SDK y el wire no cambian | None |
| SPEC-006 | Yes | §4 precisa el fail-soft del teclado en Windows; §11 R21 declara la compilación Windows del SDK y adaptadores | Update (1.57.0) |
| ARCH | No | Siguen siendo adaptadores de plataforma del PC Host | None |
| DES-004 | No | El diseño del adaptador Cemu no cambia; los cuatro adaptadores enlazan el mismo SDK | None |
| TEST-0330 | Yes | Test Rust del stub de teclado de la PC en Windows | Add row |
| Code | Yes | `client-sdk/CMakeLists.txt`, `TwinpadH264Hw.cpp`; Cemu (CMake/workflow), Dusklight (workflow/docs), Eden Duo (CMake/docs), RetroArch (CMake/NFC/Makefiles/README); `server/Cargo.toml`, `pc_keyboard.rs`, `virtual_pad_other.rs` | Applied |
| Data / migrations | No | Sin datos nuevos | None |
| Integrations / contracts | Yes | Sin cambio de wire ni de ABI; builds Windows de los adaptadores actualizados | CI Windows pendiente |

## 5. Options considered

1. **SDK portable con descubrimiento vcpkg/`ROOT` y targets del host (elegida).**
   Evita exigir pkg-config en Windows, conserva pkg-config en Linux y reutiliza
   el FFmpeg prebuilt de Eden Duo sin duplicar el encoder.
2. **Mantener pkg-config obligatorio y añadir un vcpkg wrapper externo.** No
   cubre Eden Duo ni permite compilar el plugin RetroArch con CMake en Windows
   sin toolchains adicionales.
3. **No tocar los adaptadores.** Deja el SDK y los hosts sin configuración
   Windows completa y con el pegamento de RetroArch desactivado.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el SDK descubre OpenH264/FFmpeg con pkg-config o con
  vcpkg/`OPENH264_ROOT`/`FFMPEG_ROOT`/targets del host y los adaptadores
  aportan solo su configuración Windows (workflow, CMake/Makefile y docs). El
  plugin RetroArch produce `twinpad.dll` y su puente NFC reemplaza el archivo
  con `MoveFileExA`; el pegamento se activa con `HAVE_TWINPAD=1`. La ruta de
  teclado sin `uinput` en Windows se mantiene fail-soft y se prueba en Rust.
- **Rollout:** misma iteración.
- **Límite declarado:** en el banco del agente no hay compilador C++, MSVC,
  vcpkg, pkg-config ni ninja. La compilación C++/CMake de Cemu, Dusklight,
  Eden Duo, RetroArch y la prueba funcional de cada host en Windows quedan
  pendientes de CI/banco del owner. El workspace Rust sí se verifica con
  `cargo check --workspace --all-targets` y `cargo test -p twinpad-server`.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.57.0)
- [x] Dependent documents updated (`compatibility.md`, índices de CR y specs)
- [x] Tests added/updated (TEST-0330)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial)
- [x] Indexes (`_index.md`) updated
- [x] Code applied in the `windows` branch
- [ ] CI Windows del workspace y de los cuatro adaptadores ejecutado y verde
- [ ] Prueba funcional de Cemu, Dusklight, Eden Duo y RetroArch en Windows

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-20 | Owner + Buffy (agente) | Abierto y aplicado: compatibilidad Windows del SDK y de los adaptadores Cemu/Dusklight/Eden Duo/RetroArch; teclado de la PC fail-soft en Windows (TEST-0330) |
