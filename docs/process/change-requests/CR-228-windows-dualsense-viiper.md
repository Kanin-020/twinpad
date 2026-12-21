# Change Request (CR) — CR-228 — Twinpad

| | |
|---|---|
| ID | CR-228 |
| Title | Windows: mando virtual DualSense por VIIPER en lugar de ViGEmBus; DualSense en Windows y Linux |
| Type | `Behavior / distribution change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (chat: «Revisa si podemos usar viiper en vez de vigembus https://github.com/Alia5/VIIPER Y da soporte al dualsense para que tanto windows como linux usen dualsense») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `DES-005`, `docs/process/change-requests/_index.md`, `docs/specs/_index.md`, `docs/testing/traceability.md` |
| Sections | SPEC-010 §1, §2, §4, §5 W10/W11/W12, §7 E9/E10, §9 AC-7/AC-8/AC-10, §11 y changelog; DES-005 §1, §8, §12 y changelog |
| Current version → new version | SPEC-010 `0.14.0 → 0.15.0`; DES-005 `0.11.0 → 0.12.0` |

## 2. Requested change

**Current:**

```text
En Windows el mando virtual es un DualShock 4 (VID 054C:05C4) sobre ViGEmBus;
Linux ya expone un DualSense (VID 054C:0CE6) por /dev/uhid. El paquete
Windows incluye el instalador de ViGEmBus 1.22.0 (CR-227).
```

**Proposed / Applied:**

```text
En Windows el mando virtual pasa a ser un DualSense (VID 054C:0CE6) emulado
por VIIPER (Alia5/VIIPER, v0.10.1) sobre USBIP con el cliente Rust
`viiper-client` (MIT). Linux conserva su DualSense por /dev/uhid: ambas
plataformas exponen el mismo tipo de mando.
- VIIPER se usa como servidor standalone (TCP local 127.0.0.1:3242), no como
  libVIIPER, para no ligar Twinpad a GPL-3.0; el binario se distribuye sin
  modificar como programa separado.
- Twinpad conecta con VIIPER y, si la API no responde, intenta iniciar
  `viiper.exe server` desde su carpeta o %LOCALAPPDATA%\VIIPER\viiper.exe.
- VIIPER requiere USBIP: `usbip-win2` en Windows. El paquete incluye
  `viiper.exe`, `install-viiper.ps1/.cmd`, `VIIPER-LICENSE.txt` (GPL-3.0),
  `VIIPER-CLIENT-LICENSE.txt` (MIT) y el aviso en LEEME-Windows.txt; el
  script instala VIIPER y usbip-win2 con UAC.
- El estado enviado cubre sticks, D-pad (hat → bits), botones, gatillos,
  touchpad, IMU y rumble de salida.
- Las etiquetas de página y bandeja de Windows pasan a «Mando virtual
  (DualSense)».
```

## 3. Motivation

El owner pidió evaluar VIIPER como reemplazo de ViGEmBus y que Windows y Linux
usen DualSense. VIIPER ya emula DualSense por USBIP, con salida de rumble e
instalador que resuelve `usbip-win2`; se conserva Linux por `/dev/uhid` porque
funciona sin root y ya expone DualSense.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 / REQ-006 | No | Sin cambio de contrato | None |
| SPEC-010 | Yes | W10/W11/W12/E9/E10/AC-7/AC-8/AC-10: DualSense por VIIPER en Windows; etiqueta DualSense en ambas plataformas | Update (0.15.0) |
| DES-005 | Yes | `virtual_pad_windows.rs`, paquete/scripts de Windows, nota de página y trazabilidad | Update (0.12.0) |
| Code / CI | Yes | `server/Cargo.toml` (`viiper-client` en lugar de `vigem-client`), `server/src/virtual_pad_windows.rs`, `server/src/tray_windows.rs`, `server/src/webui.rs`, `server/src/lib.rs`, `.github/workflows/release.yml`, `scripts/windows/install-viiper.{ps1,cmd}`, licencias y LEEME | Applied |
| Tests | Yes | TEST-0336 (mapeo DualSense/VIIPER); TEST-0332 queda sustituido; TEST-0333 sigue vigente | Updated / verified |

## 5. Options considered

1. **Servidor VIIPER standalone + `viiper-client` (elegida).** Mantiene Twinpad sin obligación GPL (cliente MIT), usa la API TCP local y permite el binario portable o instalado. Requiere `usbip-win2`.
2. **libVIIPER enlazada dentro de Twinpad.** Evita el proceso servidor, pero exige que Twinpad sea GPL-3.0; descartada.
3. **Pasar también Linux a VIIPER.** Duplicaría la dependencia de USBIP y el auto-attach en Linux exige root/sudo; se conserva `/dev/uhid`, que ya expone DualSense.
4. **Mantener ViGEmBus.** No da DualSense y deja Windows/Linux con mandos distintos; descartada.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** VIIPER ofrece DualSense por USBIP con salida de rumble y su instalador gestiona `usbip-win2`; el cliente Rust es MIT y el servidor viaja como ejecutable separado con su licencia y enlace al código fuente de la versión fijada (`v0.10.1`).
- **Límite declarado:** el equipo del agente no es administrador, así que no se instaló `usbip-win2` ni se validó la enumeración física del DualSense. Se verificó el mapeo y el contrato de preferencia con `cargo test`, la sintaxis y `-CheckOnly` del script, la API de VIIPER y el fail-soft E9 cuando falta `usbip`; la prueba con el driver instalado queda en banco.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.15.0; DES-005 0.12.0)
- [x] Tests existing updated / verified locally (`cargo test -p twinpad-server --lib virtual_pad`)
- [x] `testing/traceability.md` CR row and TEST-0336 updated
- [x] Indexes (`_index.md`, `docs/specs/_index.md`) updated
- [x] Workflow de release y scripts de Windows reemplazados

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: Windows usa DualSense por VIIPER en lugar de ViGEmBus; Linux conserva DualSense por `/dev/uhid` |
