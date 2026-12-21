# Change Request (CR) — CR-224 — Twinpad

| | |
|---|---|
| ID | CR-224 |
| Title | Superficies completas del Servidor PC en Windows: autoarranque, mando virtual, métricas y compilación MSVC de RetroArch |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (pidió «Haz el build de cemu y retroarch e intenta correr el server twinpad, debe tener todas las funcionalidades como el mando virtual, arranque al inicio, mandar las métricas de fps y porcentaje de uso etc») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `SPEC-006`, `DES-005`, `docs/engineering/guidelines.md`, `docs/specs/_index.md`, `docs/testing/traceability.md` |
| Sections | SPEC-010 §1, §5 (W5, W10, W11, W12), §6, §7 (E9/E10), §9 (AC-7, AC-8, AC-10), §11 y changelog; SPEC-006 §4 (`host_metrics`) y changelog; ENG §4/§13; DES-005 §1, §8, §12 y changelog |
| Current version → new version | SPEC-010 `0.10.0 → 0.11.0`; SPEC-006 `1.57.0 → 1.58.0`; DES-005 `0.7.0 → 0.8.0`; ENG `0.1.2 → 0.1.3` |

## 2. Requested change

**Current:**

```text
SPEC-010 W11/W12 declara ausentes en Windows el autoarranque (W5) y el
mando virtual (W10), con sus ítems deshabilitados en la bandeja nativa.
SPEC-006 §4 describe host_metrics solo con fuentes Linux (/proc, sysfs,
hwmon, DRM). El build MSVC de RetroArch no activa HAVE_TWINPAD, el
pegamento twinpad_host.c usa el identificador `interface` (macro de
Windows) y el test NFC usa /tmp fijo.
```

**Proposed:**

```text
SPEC-010 W5: en Windows el toggle crea/elimina el valor `TwinpadServer`
  en HKCU\Software\Microsoft\Windows\CurrentVersion\Run, entrecomillado,
  idempotente y por usuario (E5 si falla).
SPEC-010 W10: en Windows el mando virtual publica un DualShock 4 por
  ViGEmBus; si el driver no está instalado, el servidor arranca igual y
  el encendido falla en fail-soft con el motivo (E9).
SPEC-010 W11/W12: el autoarranque y el mando virtual están disponibles
  en Windows y sus ítems de bandeja se habilitan; la bandeja conserva su
  fail-soft (W7).
SPEC-006 §4 host_metrics: en Windows CPU por GetSystemTimes, RAM por
  GlobalMemoryStatusEx y GPU opcional por PDH; temperaturas y VRAM se
  omiten («sin dato»); game_fps sigue viniendo del Plugin.
ENG §4/§13: nuevos módulos FFI declarados `server/src/autostart_windows.rs`
  y las ramas Windows de `server/src/host_metrics.rs` (CR-224).
CR-223/CR-224 de build: RetroArch MSVC define HAVE_TWINPAD en Release|x64,
  twinpad_host.c evita el macro `interface` y el test NFC usa TEMP/TMP.
TEST-0331..0334.
```

## 3. Motivation

El owner pidió compilar Cemu y RetroArch en Windows y ejecutar el Servidor
Twinpad con todas las funcionalidades: mando virtual, arranque al inicio y
métricas de FPS y porcentaje de uso. En Windows las superficies de
autoarranque y mando virtual estaban en fail-soft desde CR-220/CR-221 y las
métricas solo tenían fuentes Linux. El build MSVC de RetroArch además no
compilaba el pegamento Twinpad por el macro `interface` de los headers de
Windows y el test NFC no era portable.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 / REQ-006 | No | Sin cambios de wire ni de contrato de pairing/SDK | None |
| SPEC-010 | Yes | W5/W10/W11/W12/E9/E10/AC-7/AC-8/AC-10 reflejan las superficies Windows | Update (0.11.0) |
| SPEC-006 | Yes | §4 precisa las fuentes Windows de `host_metrics` | Update (1.58.0) |
| DES-005 | Yes | Añade `autostart_windows.rs`, `virtual_pad_windows.rs`, métricas Windows y trazas | Update (0.8.0) |
| ENG §4/§13 | Yes | Declara las nuevas excepciones FFI de Windows | Update (0.1.3) |
| Code | Yes | `server/src/{autostart_windows,virtual_pad_windows,host_metrics,tray_windows,lib}.rs`, `server/Cargo.toml` (`vigem-client`, features de `windows-sys`); `integrations/retroarch/...` (vcxproj, `twinpad_host.c/h`, test y CMake); `client-sdk/CMakeLists.txt`, Cemu CMake | Applied |
| Tests | Yes | TEST-0331 (autoarranque Registro), TEST-0332/0333 (mando virtual DS4/preferencia), TEST-0334 (sampler Windows); test NFC del plugin corregido | Added / Passed |
| Integrations / contracts | Yes | Sin cambio de wire; mando virtual Windows requiere ViGEmBus instalado | Driver en el equipo del owner |

## 5. Options considered

1. **Autoarranque por Registro HKCU y mando virtual DS4 por ViGEmBus (elegida).**
   No exige administrador para el autoarranque, reutiliza el driver de
   mando virtual estándar de Windows y mantiene el fail-soft cuando falta
   el driver.
2. **Autoarranque con Programador de tareas.** Requiere permisos y deja
   artefactos fuera del perfil; el valor `Run` por usuario es más simple e
   idempotente.
3. **Dejar Windows sin autoarranque ni mando virtual.** No cumple la
   petición del owner.
4. **Métricas por WMI/consultas externas.** Más dependencias y latencia;
   se usan APIs nativas (`GetSystemTimes`, `GlobalMemoryStatusEx`) y PDH
   opcional para GPU.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** Windows gana autoarranque por usuario (Registro), mando
  virtual DualShock 4 vía ViGEmBus con preferencia persistida y fail-soft
  E9 sin driver, y métricas nativas CPU/RAM/GPU opcional; las temperaturas
  y VRAM quedan «sin dato» (nunca inventadas). RetroArch MSVC compila el
  pegamento Twinpad con `HAVE_TWINPAD` y el plugin `twinpad.dll` enlaza con
  runtime estático `/MT`.
- **Rollout:** misma iteración.
- **Límite declarado:** el driver ViGEmBus no está instalado en el equipo
  del agente (`sc query ViGEmBus` → ERROR 1060), así que el mando virtual
  real no se validó físicamente; el servidor arranca y avisa en fail-soft.
  Cemu (`Cemu_release.exe`) y RetroArch MSVC (`RetroArch-msvc2022.exe`) y el
  plugin (`twinpad.dll` + test) compilan; no hay ROM ni teléfono para una
  prueba E2E.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.11.0, SPEC-006 1.58.0)
- [x] Dependent documents updated (DES-005 0.8.0, ENG 0.1.3, índices)
- [x] Tests added/updated (TEST-0331..0334)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code applied in the `windows` branch
- [x] Builds locales: Cemu Release, plugin RetroArch y RetroArch MSVC x64
- [ ] Instalar ViGEmBus y validar el mando virtual físico (bloqueado por driver)
- [ ] Prueba E2E con teléfono y ROM

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: autoarranque y mando virtual Windows (ViGEmBus), métricas Windows y compilación MSVC de RetroArch; TEST-0331..0334 |
