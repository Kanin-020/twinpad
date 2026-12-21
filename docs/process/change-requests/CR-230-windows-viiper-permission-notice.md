# Change Request (CR) — CR-230 — Twinpad

| | | |
|---|---|---|
| ID | CR-230 |
| Title | Aviso de permisos con editor Kanin y elevación mediante `twinpad-server.exe` en Windows |
| Type | `New behavior / Distribution change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (chat: «Cuando twinpad pida permisos Salga que Kanin es el editor o publisher y que el anuncio explpique claramente a que se accede y por que y para que requiere esos permisos») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `DES-005`, `docs/process/change-requests/_index.md`, `docs/specs/_index.md`, `docs/testing/traceability.md` |
| Sections | SPEC-010 §1, §5 W10/W11, §11; DES-005 §1, §8, §12 |
| Current version → new version | SPEC-010 `0.16.0 → 0.17.0`; DES-005 `0.13.0 → 0.14.0` |

## 2. Requested change

**Current:** `install-viiper.ps1` eleva `powershell.exe` con UAC; el aviso de
Windows muestra Windows PowerShell y no explica qué se instala, a qué accede
ni por qué hacen falta permisos de administrador. El publicador verificado del
UAC es el del ejecutable elevado.

**Proposed:** antes de UAC, `install-viiper.ps1` muestra un aviso de Twinpad con
«Editor / publisher: Kanin (Twinpad)» que explica: qué se instala (VIIPER y
`usbip-win2`), a qué accede (driver USB/IP, servicio local y loopback
`127.0.0.1:3242`; descarga de `usbip-win2` si falta) y por qué requiere
permisos de administrador. Si el usuario acepta, el script eleva
`twinpad-server.exe --install-viiper <instalador> <script>` en lugar de
`powershell.exe`. El ejecutable ya lleva icono y `CompanyName=Kanin` (CR-229);
el publisher verificado «Kanin» en el UAC requiere además firma Authenticode
con un certificado de código confiable a nombre de Kanin. El workflow de
release firma `twinpad-server.exe` cuando existen los secretos
`WINDOWS_CERTIFICATE_BASE64` y `WINDOWS_CERTIFICATE_PASSWORD`. El subcomando
elevado interpreta los argumentos, ejecuta `install-viiper.ps1` con
`-FromElevatedServer` y devuelve el código de salida.

## 3. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| SPEC-010 | Yes | W10/W11: aviso previo con editor Kanin, elevación con `twinpad-server.exe` y firma opcional | Update (0.17.0) |
| DES-005 | Yes | `server/src/elevation_windows.rs`, `server/src/main.rs`, `scripts/windows/install-viiper.ps1`, `LEEME-Windows.txt`, `release.yml` | Update (0.14.0) |
| Code / build | Yes | Subcomando `--install-viiper`, test TEST-0337 y firma opcional en CI | Applied |
| Runtime | Yes | El aviso previo y el UAC cambian solo en la instalación de VIIPER | Applied |

## 4. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el texto del UAC de Windows no se puede personalizar; elevar
  el ejecutable de Twinpad muestra su icono, nombre y editor (si está firmado).
  El aviso previo de Twinpad garantiza que el usuario vea siempre el editor
  «Kanin», qué se instala y qué permisos se piden, incluso en compilaciones
  sin firma.
- **Verification:** sintaxis de `install-viiper.ps1` validada con el parser de
  PowerShell; `cargo test -p twinpad-server --lib install_request_parses_flag_and_paths`
  pasa (TEST-0337); el workflow conserva la firma como opcional cuando no hay
  secretos.
- **Límite:** en este equipo no hay certificado de firma de código; el UAC
  muestra «Editor desconocido» hasta que el `.exe` se firme con un certificado
  confiable a nombre de Kanin (el aviso previo sí muestra «Editor: Kanin»).

## 5. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references CR-230)
- [x] Dependent documents updated (DES-005, traceability)
- [x] Tests added/updated (TEST-0337)
- [x] `testing/traceability.md` rows updated (including CR history)
- [x] Indexes (`_index.md`, `docs/specs/_index.md`) updated
- [x] Code change applied

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: aviso con editor Kanin, elevación con `twinpad-server.exe` y firma opcional en release |
