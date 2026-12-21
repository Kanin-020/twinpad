# Change Request (CR) — CR-194 — Twinpad

| | |
|---|---|
| ID | CR-194 |
| Title | La CI del fork de RetroArch compila solo Linux: el resto de plataformas queda desactivado |
| Type | `Infrastructure` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Owner (chat: «El workflow para retroarch adaptalo solo para linux (comenta las otras plataformas)») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | ninguno de producto (solo CI del subrepo `integrations/retroarch`) |
| Sections | — |
| Current version → new version | sin cambio de versión |

## 2. Requested change

**Current (al abrir el CR):**

```text
El subrepo de RetroArch trae 109 workflows de GitHub Actions: build del binario
para cada plataforma (Windows, macOS, iOS, Android, consolas, DOS, Emscripten,
FreeBSD, webOS), muestras, checks estáticos y traducciones. El fork de Twinpad
solo compila y prueba en Linux, así que el resto de plataformas gasta minutos de
CI y falla por toolchains que nadie usa aquí.
```

**Proposed / Applied (2026-12-12):**

```text
Los 42 workflows que construyen para otra plataforma (o que tienen una pata en
Windows/macOS: `mdns.yml` y `procbarrier-tiers.yml`) quedan desactivados: el
bloque `on:` original va comentado y el workflow se queda con
`on: workflow_dispatch`, así que solo se lanza a mano. Cada archivo dice en la
cabecera cómo reactivarlo.

Se mantienen tal cual los 51 `Linux*.yml`, el build del binario (`retroarch.yml`)
y los 16 workflows de checks estáticos, muestras, traducciones y mantenimiento
que ya corren en ubuntu y no construyen para otra plataforma.

Los 109 archivos siguen siendo YAML válido con `on:` y `jobs:`.
```

## 3. Motivation

El owner solo usa Linux. Mantener el resto de plataformas activas en el fork
añade ruido y fallos que no se van a arreglar. Desactivar por trigger (no borrar)
conserva la referencia y deja la reactivación en un descomentado.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | Sin cambio de comportamiento ni de contrato | none |
| Subrepo `integrations/retroarch` | yes | 42 workflows a `workflow_dispatch` con su `on:` comentado | commit en el subrepo |
| CI de Twinpad | no | `./scripts/test.sh` no cubre el subrepo | none |
| Tests / traceability | no | No hay comportamiento nuevo que probar | none |
| Wire | no | — | none |

## 5. Options considered

1. **Comentar el `on:` de cada workflow de plataforma y dejar `workflow_dispatch`
   (elegida).** Reversible, visible y sin archivos inválidos.
2. Borrar los workflows. Pierde la referencia y complica el rebase con upstream.
3. Renombrar a `.disabled`. GitHub los ignora, pero se pierde el diff legible y
   el `tools/ci_paths.py` del upstream deja de reconocerlos.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 cumple «solo Linux» y mantiene el fork actualizable
  contra upstream.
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
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: CI del fork de RetroArch limitada a Linux |
