# Change Request (CR) — CR-227 — Twinpad

| | |
|---|---|
| ID | CR-227 |
| Title | Paquete Windows con instalador de ViGEmBus, licencia y script de detección/instalación |
| Type | `Distribution change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (chat: «Puedo empaquetar o añadir VIGEMBUS como dependencia extra para windows?» y «Si» a agregar la detección y el aviso claro) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `DES-005`, `docs/process/change-requests/_index.md`, `docs/testing/traceability.md` |
| Sections | SPEC-010 §5 W10/W11 y changelog; DES-005 §1 y changelog |
| Current version → new version | SPEC-010 `0.13.0 → 0.14.0`; DES-005 `0.10.0 → 0.11.0` |

## 2. Requested change

**Current:**

```text
El ZIP de Windows solo contiene `twinpad-server.exe`. Si ViGEmBus no está
instalado, el toggle del mando virtual devuelve 500 con el motivo, pero
el paquete no trae instalador ni instrucciones.
```

**Proposed / Applied:**

```text
El job `server-windows` descarga el instalador oficial de ViGEmBus 1.22.0
(x64/x86/ARM64), verifica su SHA-256, y lo incluye en el ZIP junto con:
- install-vigembus.ps1 / install-vigembus.cmd: detectan ViGEmBus por el
  servicio y, si falta, lanzan el instalador con UAC (nunca en silencio);
- LEEME-Windows.txt: pasos y aviso claro de la dependencia;
- ViGEmBus-LICENSE.txt: licencia BSD-3-Clause de Nefarius.
El servidor conserva el fail-soft E9 sin driver.
```

## 3. Motivation

El owner preguntó si ViGEmBus se puede empaquetar como dependencia extra
para Windows y aprobó agregar la detección y el aviso.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 / REQ-006 | No | Sin cambio de contrato | None |
| SPEC-010 | Yes | Paquete Windows incluye ViGEmBus y aviso | Update (0.14.0) |
| DES-005 | Yes | Scripts y workflow de empaquetado Windows | Update (0.11.0) |
| Code / CI | Yes | `.github/workflows/release.yml`, `scripts/windows/install-vigembus.{ps1,cmd}`, `LEEME-Windows.txt`, `ViGEmBus-LICENSE.txt` | Applied |
| Tests | No new ID | Sintaxis PowerShell y `-CheckOnly` verificados en local; ZIP armado en local | Verified |

## 5. Options considered

1. **Instalador oficial en el ZIP con script de detección (elegida).** Mantiene el release simple y no requiere permisos en tiempo de compilación.
2. **Instalador MSI propio.** Más trabajo y requiere configurar reglas de UAC/driver.
3. **Solo documentar el enlace.** No resuelve la instalación desde el paquete.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el driver se instala solo con permiso del usuario y el paquete deja claro cómo hacerlo; la licencia BSD-3-Clause viaja con el binario.
- **Límite declarado:** no se instaló ViGEmBus en el equipo del agente (requiere administrador); solo se verificó la detección sin driver, la sintaxis del script y el contenido del ZIP local.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.14.0; DES-005 0.11.0)
- [x] Tests existing updated / verified locally
- [x] `testing/traceability.md` CR row updated
- [x] Indexes (`_index.md`) updated
- [x] Workflow de release y scripts aplicados

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: paquete Windows con ViGEmBus 1.22.0, licencia, aviso y script de detección/instalación |
