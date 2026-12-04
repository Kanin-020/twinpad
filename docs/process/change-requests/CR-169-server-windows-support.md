# Change Request (CR) — CR-169 — Twinpad

| | |
|---|---|
| ID | CR-169 |
| Title | Servidor PC en Windows: compilación, arranque y superficies Linux-only en fail-soft; CI Windows del adaptador Cemu reactivado |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-12-03 |
| Decided | 2026-12-03 |
| Decided by | Owner (pidió «soporte completo al proyecto para Windows, empieza con twinpad servidor y cemu») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-010; workflows de `integrations/cemu` |
| Sections | SPEC-010 §1, §5 (W11 nueva), §7 (E10 nueva), §9 (AC-8 nueva), §11 |
| Current version → new version | SPEC-010 `0.7.0 → 0.8.0` |

## 2. Requested change

**Current:**

```text
SPEC-010 describe una única plataforma: tray StatusNotifierItem (W1/W7),
apertura por WebKitGTK/xdg-open/flatpak-spawn (W3), autoarranque por desktop
entry XDG (W5) y mando virtual DualSense por `/dev/uhid` (W10, E9). La carpeta
de datos es `$XDG_DATA_HOME/twinpad` (fallback `~/.local/share/twinpad`).
Ninguna sección dice qué ocurre en Windows, y `cargo check` falla allí
(BlueZ/Unix sockets en `bt_channel.rs`, `ksni` en `tray.rs`, `/dev/uhid` en
`virtual_pad.rs`). El job `build-windows` de
`integrations/cemu/.github/workflows/build.yml` está comentado con la nota
«Twinpad solo es compatible con Linux x86_64» (commit 00300dbf), aunque
SPEC-006 declara el host «Cemu (Windows/Linux)» y el adaptador ya tiene ramas
`BOOST_OS_WINDOWS` (Winsock/`closesocket`, candidatos `h264_nvenc`/`h264_qsv`/
`h264_amf`, MSVC+SSSE3).
```

**Proposed:**

```text
SPEC-010 §5 gana W11:

- **W11 — Plataforma Windows (CR-169):** en Windows no existen XDG,
  StatusNotifierItem, `/dev/uhid` ni BlueZ. El Servidor PC arranca igual y
  sirve la página (W2) y la apertura en el navegador del sistema (W3,
  último escalón); la bandeja (W1), el autoarranque (W5) y el mando virtual
  (W10) NO están disponibles y fallan en fail-soft (E4/E5/E9) sin afectar al
  pairing. El QR de SPEC-001 omite `b` (SPEC-012 BT-1) y la sesión sigue por
  TCP en la LAN (SPEC-001). La carpeta de datos es
  `%LOCALAPPDATA%\twinpad` (fallback `%APPDATA%\twinpad`).

SPEC-010 §7 gana E10: «Superficie Linux-only en Windows → ausencia
fail-soft, sin cambio de estado». §9 gana AC-8: «dado Windows, el proceso
arranca y `GET /` responde 200 con el URI vigente (W2/W11); sin bandeja,
autoarranque ni mando virtual el pairing sigue». §11 añade CR-169.

El job `build-windows` de Cemu se reactiva con el contenido vigente de
upstream (que el fork quedó atrás: falta
`-DCMAKE_EXE_LINKER_FLAGS_RELEASE` y el renombrado del PDB), y macOS sigue
deshabilitado por alcance (los hosts PC de Twinpad son Windows y Linux).
```

## 3. Motivation

El owner pidió «soporte completo al proyecto para Windows, empieza con twinpad
servidor y cemu». En banco (Windows, 2026-12-03): `cargo check --workspace
--all-targets` fallaba en `server/src/bt_channel.rs` (`std::os::unix::net`,
`zbus::zvariant::OwnedFd`) y el módulo `virtual_pad` dejaba código UHID
inalcanzable; tras aislar las superficies Linux, `cargo check`, `cargo clippy
… -D warnings` y `cargo test` pasan y el binario arranca en Windows: QR en
stdout (`twinpad://v1#…`, sin `b`), página `GET /` 200 (59 233 bytes),
apertura en el navegador del sistema y `%LOCALAPPDATA%\twinpad\server-path`
publicado. Cemu no se pudo construir en banco (sin vcpkg/MSVC en PATH), pero su
código Twinpad ya usa Winsock y el CI de Windows está apagado con una premisa
que el propio SPEC-006 contradice.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 | No | El Servidor sigue siendo el mismo; §11 (mecanismo de autoarranque) sigue abierto en Windows | None |
| SPEC-001 | No | Wire y QR intactos; en Windows se omite `b` por SPEC-012 BT-1 | None |
| SPEC-006 | No | El host ya se declara «Cemu (Windows/Linux)»; el CI Windows lo alinea | None |
| SPEC-010 | Yes | Plataforma Windows (W11), E10 y AC-8 | Update (0.8.0) |
| ARCH | No | «almacenamiento local en la PC» ya cubre `%LOCALAPPDATA%` | None |
| DES-005 | Yes | Stubs no-Linux (`bt_channel_other`, `tray_other`, `virtual_pad_other`) y `data_dir` Windows | Update doc note when regenerated |
| TEST-0275 | Yes | Verificación manual en Windows (arranque, `GET /`, QR sin `b`, fail-soft) | Add row |
| Code | Yes | `server/src/lib.rs`, `bt_channel_other.rs`, `tray_other.rs`, `virtual_pad_other.rs`, `virtual_pad.rs`, `data_dir.rs`, `host_metrics.rs`; `integrations/cemu/.github/workflows/build.yml` | Hecho |
| Data / migrations | Yes | Carpeta de datos pasa a `%LOCALAPPDATA%\twinpad` en Windows (sin datos previos que migrar) | None |
| Integrations / contracts | Yes | CI Windows de Cemu reactivado; sin cambio de wire | Ejecución CI pendiente; build local de Cemu y prueba orquestada con ROM pendientes |

## 5. Options considered

1. **Portabilidad con superficies Linux-only fail-soft (elegida).** El
   Servidor compila y arranca en Windows sin inventar bandeja/autoarranque/
   mando virtual nativos; la página local y el pairing funcionan.
2. Dejar el Servidor solo en Linux y no tocar nada — el owner pide Windows y
   el código ni compila allí.
3. Implementar bandeja Win32, autoarranque por tarea/registro, mando virtual
   ViGEm y captura DXGI en esta misma iteración — exige decisiones y
   dependencias nuevas (CR propios, minimización/descarga de binarios, driver
   de terceros); fuera del alcance acordado («empieza con servidor y cemu»).

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la plataforma Windows del Servidor queda definida como
  «compila, arranca y sirve la página; bandeja/autoarranque/mando virtual
  ausentes en fail-soft», sin inventar comportamiento nuevo. El CI Windows de
  Cemu vuelve a existir para validar el adaptador que ya tiene ramas Windows.
- **Rollout:** misma iteración; el CI de Cemu debe ejecutarse en GitHub para
  confirmar el build (en banco no hay vcpkg/MSVC en PATH).
- **Límite declarado:** Cemu no se construyó en este banco: la instalación
  de Visual Studio Build Tools falló con `winget` (código 1602) y no hay
  `cl`, `clang-cl` ni Ninja disponibles. La verificación del adaptador queda
  pendiente del job CI reactivado; también quedan pendientes la prueba
  orquestada Cemu + ROM y su comprobación funcional. El workspace Rust sí
  tiene un job Windows añadido, cuya ejecución también queda pendiente.
  `server/capture` ya tiene backend DXGI por CR-171; su repetición actual no
  entregó frames y TEST-0278 permanece *Partial*. La verificación visual y
  los clics de la bandeja siguen pendientes en banco del owner (CR-170).
  Autoarranque, mando virtual, BT SPP y métricas del host en Windows quedan
  como decisiones abiertas.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.8.0)
- [x] Dependent documents updated (índice de SPECs y `_index.md` de CRs)
- [x] Tests added/updated (TEST-0275, verificación manual en Windows)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial)
- [x] Indexes (`_index.md`) updated
- [x] Código aplicado en la rama `windows`
- [ ] CI Windows del workspace y de Cemu ejecutado y verde
- [ ] Cemu compilado y flujo Cemu + ROM comprobado de extremo a extremo

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-03 | Buffy (agente) | Abierto y aplicado: Servidor PC compila/arranca en Windows con superficies Linux-only fail-soft; CI Windows de Cemu reactivado |
