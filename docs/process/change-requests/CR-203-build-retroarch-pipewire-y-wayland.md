# Change Request (CR) — CR-203 — Twinpad

| | |
|---|---|
| ID | CR-203 |
| Title | Los builds de RetroArch en CI fallan con PipeWire 0.3.48 y sin los protocolos Wayland incluidos |
| Type | `Infrastructure` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Estos errores en el build de retroarch en los workflows») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | ninguno de producto (solo CI y empaquetado del subrepo `integrations/retroarch`) |
| Sections | — |
| Current version → new version | sin cambio de versión |

## 2. Requested change

**Current (al abrir el CR):**

```text
El job AppImage compila en Ubuntu 22.04 con libpipewire-0.3-dev 0.3.48.
audio/drivers/pipewire.c usa pw_buffer.requested, campo que no existe en esas
cabeceras, y el build falla con «struct pw_buffer has no member named requested».

El manifiesto Flatpak copia el árbol del repo con «deps» en la lista skip. El
generador de protocolos Wayland busca en deps/wayland-protocols los XML que no
están en la versión instalada del sistema; al no existir, wayland-scanner falla
con «Could not open input file» y configure aborta con «Failed generating
wayland protocols».
```

**Proposed / Applied (2026-12-15):**

```text
audio/drivers/pipewire.c usa pw_buffer.requested solo cuando las cabeceras son
PipeWire 0.3.50 o posteriores. Con cabeceras anteriores usa el tamaño máximo del
buffer, como ya hacía cuando requested valía cero.

El manifiesto Flatpak deja de excluir deps/, así que el generador encuentra los
XML de Wayland que faltan en el sistema.
```

## 3. Motivation

Los dos jobs del workflow `twinpad-package.yml` fallan antes de producir los
paquetes. El primero por una API de PipeWire posterior a la distribución del
runner; el segundo por una exclusión del manifiesto que deja incompleto el
árbol que necesita configure.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | Sin cambio de comportamiento ni de contrato | none |
| Subrepo `integrations/retroarch` | yes | Guarda de versión en el driver PipeWire y manifiesto Flatpak sin `deps` en `skip` | commit en el subrepo |
| CI de Twinpad | no | `./scripts/test.sh` no cubre el subrepo | none |
| Tests / traceability | no | No hay comportamiento nuevo que probar | none |
| Wire | no | — | none |

## 5. Options considered

1. **Guardar `requested` por versión y copiar `deps/` al Flatpak (elegida).**
   Mantiene la compilación en Ubuntu 22.04 y usa los protocolos que ya trae el
   repo.
2. Subir el runner AppImage a Ubuntu 24.04. Cambia todo el entorno de build para
   resolver una sola API.
3. Añadir un módulo PipeWire nuevo al Flatpak. No hace falta: el problema del
   Flatpak es Wayland, no PipeWire.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 corrige las dos causas sin cambiar el contrato ni
  el entorno de compilación.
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
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened + applied: guarda de PipeWire y protocolos Wayland en el Flatpak |
