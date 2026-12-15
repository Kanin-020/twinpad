# Change Request (CR) — CR-206 — Twinpad

| | |
|---|---|
| ID | CR-206 |
| Title | El Flatpak de RetroArch usa el app-id original `com.libretro.RetroArch` |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | `2026-12-15` |
| Decided | `2026-12-15` |
| Decided by | Owner (chat: «corrección en el nombre del flatpak de retroarch, debe llamarms igual que el orginal sin el twinpad») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | ninguno de producto (empaquetado del subrepo `integrations/retroarch`) |
| Sections | — |
| Current version → new version | sin cambio de versión |

## 2. Requested change

**Current:**

```text
El manifiesto packaging/flatpak/com.libretro.RetroArch.Twinpad.json declara
"app-id": "com.libretro.RetroArch.Twinpad" y el workflow construye el bundle con
ese mismo app-id.
```

**Proposed / Applied:**

```text
El manifiesto pasa a packaging/flatpak/com.libretro.RetroArch.json y declara
"app-id": "com.libretro.RetroArch", el mismo del RetroArch original sin Twinpad.
El workflow usa ese manifiesto y construye el bundle con el app-id original.
```

## 3. Motivation

El owner pide que el Flatpak del fork tenga el nombre original de RetroArch sin el sufijo de Twinpad.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | Sin cambio de comportamiento ni de contrato | none |
| Subrepo `integrations/retroarch` | yes | Nombre del manifiesto, `app-id` y referencias del workflow | commit en el subrepo |
| Nombres de los artefactos descargables | no | Se conserva `Twinpad-RetroArch-x86_64.flatpak` como archivo de la release | none |
| Tests / traceability | no | No hay comportamiento nuevo que probar | none |
| Wire | no | — | none |

## 5. Options considered

1. **Usar `com.libretro.RetroArch` (elegida).** Es el app-id original de RetroArch sin el sufijo de Twinpad.
2. Dejar `com.libretro.RetroArch.Twinpad`. Mantiene el nombre que el owner corrige.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** petición directa del owner.
- **Rollout:** commit en el subrepo y bump del puntero en la raíz.

## 7. Execution checklist

- [x] Target document(s) updated (ninguno: no hay cambio de contrato)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (no aplica)
- [x] `testing/traceability.md` rows updated (no aplica: sin comportamiento nuevo)
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (pendiente de commit del owner)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened + applied: app-id original para el Flatpak de RetroArch |
