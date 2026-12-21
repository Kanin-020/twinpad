# Change Request (CR) — CR-226 — Twinpad

| | |
|---|---|
| ID | CR-226 |
| Title | Etiquetas del mando virtual según la plataforma (DualShock 4 en Windows, DualSense en Linux) y workflows solo en main |
| Type | `UI / CI change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (pidió ajustar las etiquetas de la interfaz al mando virtual real y dejar los workflows contemplando solo la rama `main`) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `DES-005`, `docs/testing/traceability.md`, `docs/process/change-requests/_index.md` |
| Sections | SPEC-010 §4, §5 W1/W10/W12, AC-10 y changelog; DES-005 §1 y changelog |
| Current version → new version | SPEC-010 `0.12.0 → 0.13.0`; DES-005 `0.9.0 → 0.10.0` |

## 2. Requested change

**Current:**

```text
La página y la bandeja de Windows muestran «Mando virtual (DualSense)»,
pero el backend de Windows publica un DualShock 4 por ViGEmBus.
Los workflows de CI y de Cemu todavía incluyen la rama `windows`.
```

**Proposed:**

```text
SPEC-010: en Linux la etiqueta y la nota siguen siendo DualSense
  (VID 054C:0CE6, /dev/uhid); en Windows pasan a «Mando virtual
  (DualShock 4)» con VID 054C:05C4 y ViGEmBus. Mismo cambio en la
  bandeja nativa de Windows; el panel de Decky (Linux) no cambia.
Workflows: `ci.yml` corre en `main`; el ref por defecto del client-sdk
  de Cemu y `build_check.yml` apuntan solo a `main`.
Sin cambios de wire ni de preferencia.
```

## 3. Motivation

El owner preguntó qué mando virtualiza el servidor y señaló que las
etiquetas no coinciden con el DualShock 4 de Windows. También avisó que
la rama `windows` se fusiona en `main`, así que los workflows no deben
seguir nombrándola.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 / REQ-006 | No | Sin cambios de contrato | None |
| SPEC-010 | Yes | Etiquetas y nota del mando virtual según plataforma | Update (0.13.0) |
| DES-005 | Yes | `webui.rs`, `index.html` y `tray_windows.rs` con etiquetas por plataforma | Update (0.10.0) |
| Code | Yes | `server/src/webui.rs`, `server/ui/index.html`, `server/src/tray_windows.rs`, `.github/workflows/ci.yml`, `integrations/cemu/.github/workflows/{build,build_check}.yml` | Applied |
| Tests | No new ID | TEST-0204 comprueba la etiqueta según la plataforma | Updated |
| Integrations / contracts | Yes | CI de Cemu apunta a `main` | Applied |

## 5. Options considered

1. **Etiqueta por plataforma (elegida).** Refleja el mando real sin cambiar el backend.
2. **Cambiar Windows a DualSense.** ViGEmBus solo expone DualShock 4; exige otro backend.
3. **Quitar el modelo de la etiqueta.** Menos informativo para el usuario.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la interfaz nombra el mando que el sistema realmente ve en cada plataforma y los workflows quedan listos para la rama única `main`.
- **Límite declarado:** no se validó visualmente la página ni la bandeja en Windows tras el cambio; el test de render de `webui` pasa.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.13.0)
- [x] Dependent documents updated (DES-005 0.10.0, índices)
- [x] Tests existing updated (TEST-0204)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code applied in the `windows` branch
- [x] Workflows actualizados a `main`

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: etiquetas DualShock 4 en Windows y DualSense en Linux; workflows solo en `main` |
