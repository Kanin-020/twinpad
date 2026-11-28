# Change Request (CR) — CR-155 — Twinpad

| | |
|---|---|
| ID | CR-155 |
| Title | El Servidor declara la versión 0.12.0 y el workflow de release la sella desde el tag |
| Type | `Correction` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | ninguno de `docs/` (la versión de producto no está fijada en un SPEC; este CR es el registro) |
| Sections | — |
| Current version → new version | Cargo workspace `0.1.0 → 0.12.0`; app Android sin cambios (`0.12.0`) |

## 2. Requested change

**Current:**

```text
Cargo.toml ([workspace.package]): version = "0.1.0" — de ahí cuelgan
twinpad-server, twinpad-core, twinpad-sdk, twinpad-capture y
twinpad-config-loader. El workflow de release solo usaba la versión del
tag para nombrar el AppImage, el APK y compatibility.json; el binario
compilado seguía declarando 0.1.0. La app Android ya declaraba 0.12.0.
```

**Proposed:**

```text
Cargo.toml ([workspace.package]): version = "0.12.0", con Cargo.lock
actualizado para que `cargo build --locked` siga funcionando.
scripts/stamp-version.py X.Y.Z sella la misma versión en Cargo.toml,
Cargo.lock (las cinco entradas del workspace) y en versionName/versionCode
de la app Android (major*10000+minor*100+patch → 1200). Es idempotente y
no toca nada si la versión ya coincide.
El workflow de release lo invoca con la versión del tag o del input
`version` antes de compilar, en los jobs `server` y `android`: una release
v0.12.0 produce un Servidor y un APK que declaran 0.12.0 aunque el repo no
se haya bumpeado a mano.
```

## 3. Motivation

El owner va a desplegar la 0.12.0 y detectó que el Servidor seguía en 0.1.0: la versión de producto viaja en los manifiestos, no en el nombre del artefacto, así que un AppImage nombrado `0.12.0` declaraba por dentro 0.1.0. Además, el workflow no actualizaba esa versión, de modo que el desfase se repetiría en cada release.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| SPEC-010 / REQ-001 | no | la versión no forma parte del contrato de la página ni del wire | none |
| DES-005 | no | no describe versiones | none |
| `Cargo.toml` / `Cargo.lock` | yes | versión del workspace y de las cinco entradas propias | update |
| `scripts/stamp-version.py` | new | sellado idempotente de Cargo y Android | add |
| `.github/workflows/release.yml` | yes | paso «Stamp release version» en `server` y `android` | update |
| App Android | no | ya declaraba 0.12.0 / 1200 | none |
| `compatibility.json` | no | ya se generaba con la versión del release | none |
| Tests | no | ningún test fija la versión 0.1.0; `cargo check --locked` verificado | none |

## 5. Options considered

1. **Sellado desde el workflow con un script** — el tag manda y el desfase no puede repetirse; `--locked` sigue válido porque el lock se sella también.
2. Bumpear a mano en cada release — es lo que produjo el desfase actual.
3. Inyectar la versión por variable de entorno/build script en el binario — más piezas móviles para el mismo resultado observable.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el número de versión debe decir la verdad dentro del binario y del APK, y la fuente de verdad en una release es el tag. El script mantiene Cargo.toml, Cargo.lock y Gradle en el mismo valor, así que `cargo build --locked` no se rompe y la app no queda desalineada.
- **Rollout:** misma release 0.12.0; sin migración ni cambios de contrato.

## 7. Execution checklist

- [x] Manifiestos alineados (`Cargo.toml`, `Cargo.lock`, Gradle ya en 0.12.0)
- [x] Workflow actualizado (paso de sellado en `server` y `android`)
- [x] Script idempotente y probado (0.12.0 sin cambios; 9.8.7 y vuelta)
- [x] `cargo check --locked -p twinpad-server` en verde
- [x] `testing/traceability.md` e `_index.md` actualizados

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto y aplicado por petición del owner: Servidor en 0.12.0 y sellado de versión desde el workflow de release |
