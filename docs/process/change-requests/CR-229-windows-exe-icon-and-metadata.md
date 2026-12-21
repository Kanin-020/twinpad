# Change Request (CR) — CR-229 — Twinpad

| | |
|---|---|
| ID | CR-229 |
| Title | Icono de marca y metadatos de autor en el ejecutable Windows |
| Type | `Distribution / UI change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-21 |
| Decided | 2026-12-21 |
| Decided by | Owner (chat: «El icono del exe que sale en el build no tiene el icono de twinpad») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `DES-005`, `docs/process/change-requests/_index.md`, `docs/specs/_index.md`, `docs/testing/traceability.md` |
| Sections | SPEC-010 §5 W11 y §11; DES-005 §1 y §12 |
| Current version → new version | SPEC-010 `0.15.0 → 0.16.0`; DES-005 `0.12.0 → 0.13.0` |

## 2. Requested change

El ejecutable `twinpad-server.exe` de Windows no lleva el icono de marca; en
Explorador, accesos directos y la barra de tareas se ve el icono genérico de
aplicación. Se añade como recurso PE el `.ico` generado desde el mismo
rasterizador de marca que usan las bandejas (`server/src/brand_icon.rs`), junto
con los metadatos de versión y compañía (`ProductName`: Twinpad,
`FileDescription`: Twinpad Servidor PC, `CompanyName`: Kanin).

## 3. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| SPEC-010 | Yes | W11: el `.exe` de Windows incluye icono de marca y metadatos | Update (0.16.0) |
| DES-005 | Yes | `server/build.rs`, `server/assets/twinpad.ico` y `winresource` | Update (0.13.0) |
| Code / build | Yes | `server/Cargo.toml`, `Cargo.lock`, `server/build.rs`, `server/assets/twinpad.ico` | Applied |
| Runtime | No | Bandejas y página no cambian | None |

## 4. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** `winresource` (MIT) incrusta el recurso en el `.exe` de Windows durante `cargo build`; el `.ico` se genera una sola vez desde `brand_icon::rgba()` para no duplicar el dibujo de marca.
- **Verification:** `cargo build --release -p twinpad-server`; el recurso extraído con `Icon.ExtractAssociatedIcon` es 32×32 con el glifo violeta de Twinpad, y `VersionInfo` muestra `ProductName=Twinpad`, `FileDescription=Twinpad Servidor PC`, `CompanyName=Kanin`, `FileVersion=0.16.0`.
- **Límite:** el icono de Windows no se incrusta al compilar para otros sistemas; `build.rs` solo ejecuta `winresource` bajo `cfg(windows)`.

## 5. Execution checklist

- [x] Target document(s) updated
- [x] `server/build.rs` y `server/assets/twinpad.ico` añadidos
- [x] `docs/testing/traceability.md` CR-229 row updated
- [x] Indexes (`_index.md`, `docs/specs/_index.md`) updated

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-21 | Owner + Buffy (agente) | Abierto y aplicado: el `.exe` de Windows incrusta el icono de marca y metadatos de Kanin |
