# Change Request (CR) — CR-171 — Twinpad

| | |
|---|---|
| ID | CR-171 |
| Title | Captura de escritorio Windows por DXGI en el crate de demo `twinpad-capture` |
| Type | `New behavior` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-12-03 |
| Decided | 2026-12-03 |
| Decided by | Owner (pidió «Implementa la captura de pantalla para Windows (DXGI) en server/capture») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `ENG` |
| Sections | ENG §2 (reglas de estructura), §11 (dependencias) y changelog |
| Current version → new version | ENG `0.1.1 → 0.1.2` |

## 2. Requested change

**Current:**

```text
ENG §2 solo dice: «Los crates Rust no dependen de Android ni de Windows
salvo los módulos de plataforma (`capture/`, `hid/`).» No declara qué
dependencias son por target dentro de `capture/` ni cómo captura la demo
en Windows. `server/capture/Cargo.toml` declara `xcap`, `pipewire`,
`zbus`, `async-io`, `futures-lite` y `serde` para todas las plataformas;
`wayland_pipewire` se compila también en Windows y `DesktopGrabber` solo
sabe capturar por portal (Linux) o por screenshot de `xcap` (GDI en
Windows). En Windows `cargo check --workspace` falla en `libspa-sys`
(PipeWire/Wayland) y no existe captura continua.
```

**Proposed:**

```text
ENG §2 añade: «Las dependencias de plataforma del crate de demo `capture/`
son por target: Linux declara `pipewire`, `zbus`, `async-io`, `futures-lite`
y `serde` para el portal ScreenCast; `xcap` se declara en todas las
plataformas (X11/macOS y Windows). El crate no se publica ni lo usa el
Servidor PC.»

ENG §11 añade: «`capture/` es la única excepción de dependencias por
target: `pipewire`/`zbus`/`async-io`/`futures-lite`/`serde` solo existen en
Linux y `wayland_pipewire` solo se compila allí; `xcap` es común. Windows
usa `xcap::VideoRecorder` (DXGI Desktop Duplication) y macOS el screenshot
de `xcap`.»

Comportamiento de la demo en Windows (sin cambio de REQ/SPEC/ARCH: el
Servidor PC sigue sin capturar y este crate no es el Servidor):

- `DesktopGrabber::new()` abre el primer monitor de `xcap` y crea
  `xcap::VideoRecorder`; en Windows ese backend es DXGI Desktop Duplication
  (Windows 8.1+), no el screenshot GDI de `capture_image`.
- `DesktopGrabber::frame()` entrega frames `RGBA` de tamaño nativo del
  monitor (`ChannelLayout::Rgba`) y devuelve el último frame cacheado
  cuando DXGI no publica uno nuevo en 500 ms (escritorio estático); sin
  frame previo devuelve `GrabError::Backend`.
- Sin monitor o sin grabber disponible devuelve `GrabError::NoMonitor` /
  `GrabError::Backend`; el ejemplo `probe_grabber` informa y sale.
- `GrabMode` gana `Dxgi`; `PipeWire` queda en Linux, `PortalScreenshot`
  en Linux sin portal y macOS, y `Dxgi` en Windows.
- No se añade `unsafe` ni un módulo FFI nuevo: `xcap` encapsula DXGI en su
  crate. `wayland_pipewire` deja de compilarse fuera de Linux.

Verificación manual (Windows, banco del agente): una ejecución anterior de
`cargo run -p twinpad-capture --example probe_grabber` obtuvo 10 frames
1280×720 `RGBA` (~88–194 ms/frame, debug). En la repetición más reciente
indicó `modo: Dxgi`, pero no entregó frames: los 10 intentos terminaron en
`ERR Backend` tras ~500 ms cada uno. TEST-0278 queda *Partial* hasta repetir
con un escritorio observable y obtener frames.
```

## 3. Motivation

El owner pidió implementar la captura de pantalla de Windows por DXGI en
`server/capture`. CR-169 dejó constancia de que `server/capture` seguía
siendo Linux (PipeWire/Wayland) y bloqueaba `cargo check --workspace` en
Windows, «queda para un CR de captura Windows». El crate ya depende de
`xcap`, cuyo `video_recorder` usa DXGI Desktop Duplication en Windows; no
hace falta una integración FFI propia ni un driver externo. En una ejecución inicial del
banco del agente se obtuvieron 10 frames RGBA, pero la repetición más reciente
en el mismo entorno no produjo ningún frame (10 intentos `ERR Backend`,
~500 ms cada uno). Por eso TEST-0278 queda *Partial* hasta repetirlo con
un escritorio Windows observable; véase el límite declarado en §6.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 | No | El Servidor PC sigue sin capturar escritorio | None |
| REQ-004 | No | La Segunda pantalla sigue viniendo del Plugin; `capture/` es demo | None |
| SPEC-003 | No | Wire, relay y contrato H.264 intactos | None |
| ARCH | No | `capture/` ya es un módulo de plataforma | None |
| ENG | Yes | §2/§11 documentan las dependencias por target y el backend DXGI de la demo | Update (0.1.2) |
| DES | No | No cambia la realización de ninguna SPEC | None |
| TEST-0278 | Yes | Humo manual del grabber DXGI en Windows | Add row |
| Code | Yes | `server/capture/Cargo.toml`, `server/capture/src/lib.rs`, `server/capture/src/xcap_grabber.rs` (nuevo), `server/capture/src/windows_dxgi.rs` (nuevo), `server/capture/src/wayland_pipewire.rs` (cfg Linux) | Applied |
| Data / migrations | No | Sin datos nuevos | None |
| Integrations / contracts | No | Sin cambio de wire ni de SDK | None |

## 5. Options considered

1. **`xcap::VideoRecorder` por target y `wayland_pipewire` solo Linux
   (elegida).** Es el backend DXGI que ya resuelve el crate mantenido;
   elimina el bloqueo de `libspa-sys` en Windows sin `unsafe` nuevo y
   conserva el portal PipeWire en Linux.
2. **DXGI directo con `windows` y `unsafe` en un módulo FFI declarado.**
   Da control total de frames BGRA, pero añade ~150 líneas de `unsafe`,
   exige una excepción ENG/DES nueva y más superficie de error para una
   utilidad de demo.
3. **Dejar Windows sin captura (estado de CR-169).** Mantiene el
   workspace bloqueado en Windows y no cumple la petición del owner.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la captura Windows del crate de demo usa DXGI Desktop
  Duplication a través de `xcap::VideoRecorder`; es un módulo de plataforma
  sin `unsafe` propio ni cambio de contrato. Las dependencias Linux del
  portal quedan aisladas por target para que el workspace compile en
  Windows. El Servidor PC no captura: el crate es una herramienta de demo.
- **Rollout:** misma iteración.
- **Límite declarado:** la verificación es un humo de demo (primer monitor,
  hasta 10 frames, build debug); no mide latencia ni fps del stream real. La
  ejecución inicial entregó 10 frames, pero una repetición posterior en el
  mismo banco reconoció `Dxgi` y agotó los diez timeouts (~500 ms) sin frame
  observable; TEST-0278 queda *Partial* hasta repetirlo con escritorio
  observable. La ruta Linux no se compiló en este banco por falta de
  sysroot/pkg-config; la valida el CI Ubuntu.

## 7. Execution checklist

- [x] Target document(s) updated (ENG 0.1.2)
- [x] Dependent documents updated (índices de CR y trazabilidad)
- [x] Tests added/updated (TEST-0278 manual en Windows)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial)
- [x] Indexes (`_index.md`) updated
- [x] Code applied in the `windows` branch
- [ ] Repetir TEST-0278 en un escritorio Windows observable y obtener frames DXGI
- [ ] Ejecutar/confirmar CI Ubuntu para la ruta Linux PipeWire

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-03 | Buffy (agente) | Abierto y aplicado: captura Windows por DXGI (`xcap::VideoRecorder`), dependencias del portal aisladas en Linux y `wayland_pipewire` solo Linux |
