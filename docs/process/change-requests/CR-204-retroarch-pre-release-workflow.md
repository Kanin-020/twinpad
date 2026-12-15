# Change Request (CR) — CR-204 — Twinpad

| | |
|---|---|
| ID | CR-204 |
| Title | RetroArch publica sus paquetes como pre-release de GitHub desde un workflow manual |
| Type | `Infrastructure` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Falta a retroarch un workflo para desplegar como el que tiene cemu llamado prerelease») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | ninguno de producto (solo CI del subrepo `integrations/retroarch`) |
| Sections | — |
| Current version → new version | sin cambio de versión |

## 2. Requested change

**Current (al abrir el CR):**

```text
El workflow `twinpad-package.yml` compila RetroArch, el plugin y los paquetes
AppImage y Flatpak. Sube los dos paquetes como artefactos del run, pero no crea
una release de GitHub. Para publicar una versión hay que descargar los artefactos
a mano y crear la release fuera del workflow.
```

**Proposed / Applied (2026-12-15):**

```text
Se añade `pre-release.yml`, manual, con una versión obligatoria y un ref opcional
del SDK. Valida la versión, llama a `twinpad-package.yml` como workflow
reutilizable, descarga los artefactos `appimage` y `flatpak`, los renombra con la
versión y crea una pre-release de GitHub con el tag `v<versión>`.

`twinpad-package.yml` gana el trigger `workflow_call` con el input
`client_sdk_ref`; sus triggers actuales no cambian.
```

## 3. Motivation

Cemu ya tiene un workflow manual de pre-release. RetroArch no lo tiene y sus
paquetes quedan solo como artefactos temporales del run. El workflow nuevo
publica los dos paquetes en un solo paso y deja la versión en el nombre del
archivo y en el tag.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | Sin cambio de comportamiento ni de contrato | none |
| Subrepo `integrations/retroarch` | yes | Workflow nuevo y `twinpad-package.yml` reutilizable | commit en el subrepo |
| CI de Twinpad | no | `./scripts/test.sh` no cubre el subrepo | none |
| Tests / traceability | no | No hay comportamiento nuevo que probar | none |
| Wire | no | — | none |

## 5. Options considered

1. **Workflow manual que llama al build existente y publica la pre-release
   (elegida).** No duplica el build y deja la publicación bajo demanda.
2. Añadir la publicación al final de `twinpad-package.yml`. Publicaría en cada
   push a `master` y en cada tag, no solo cuando el owner lo pide.
3. Usar el workflow de release del upstream de RetroArch. No conoce el plugin,
   el SDK de Twinpad ni los nombres de los paquetes del fork.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 sigue el patrón de Cemu y mantiene un solo build
  para los paquetes.
- **Rollout:** commit en el subrepo y bump del puntero en la raíz.

## 7. Execution checklist

- [x] Target document(s) updated (ninguno: no hay cambio de contrato)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (no aplica)
- [x] `testing/traceability.md` rows updated (no aplica: sin comportamiento nuevo)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened + applied: workflow de pre-release para RetroArch |
