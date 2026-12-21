# Change Request (CR) — CR-221 — Twinpad

| | |
|---|---|
| ID | CR-221 |
| Title | Bandeja nativa de Windows del Servidor PC (`tray-icon`), con la excepción FFI del bucle de mensajes declarada en ENG §4 |
| Type | `New behavior` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-12-03 |
| Decided | 2026-12-03 |
| Decided by | Owner (pidió «añade la bandeja nativa de Windows al Servidor PC con su CR») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-010`, `ENG` |
| Sections | SPEC-010 §1, §5 (W1, W7, W11, W12 nueva), §6, §7 (E10), §9 (AC-10 nueva), §11, changelog; ENG §4, §13 (regla 7) y changelog |
| Current version → new version | SPEC-010 `0.8.0 → 0.9.0`; ENG `0.1.0 → 0.1.1` |

## 2. Requested change

**Current:**

```text
SPEC-010 §5 W11 (0.8.0) dice que en Windows «la bandeja (W1), el
autoarranque (W5) y el mando virtual (W10) NO están disponibles y fallan
en fail-soft (E4/E5/E9)». E10 los nombra a los tres como superficies
ausentes en Windows. §5 no define ninguna bandeja propia de Windows y §9 no
tiene criterio de aceptación para ella.

ENG §4 dice «`#![deny(unsafe_code)]` fuera de los módulos FFI» y §13
regla 7 «No `unsafe` fuera de los módulos FFI declarados; cualquier
excepción requiere nota en el PR y justificación en DES». Ningún módulo FFI
declarado cubre el bucle de mensajes Win32 que `tray-icon` exige en el hilo
del icono.
```

**Proposed:**

```text
SPEC-010 §1 (ámbito Windows): «En Windows el Servidor arranca, sirve la
página y muestra la bandeja nativa del sistema (W12); las superficies que
solo existen en Linux (autoarranque XDG y mando virtual) quedan ausentes en
fail-soft (W11/W12, CR-220/CR-221).»

SPEC-010 §5 W1 pasa a decir que la bandeja es un StatusNotifierItem en
Linux y el icono nativo de la bandeja del sistema en Windows (W12).

SPEC-010 §5 gana W12:

- **W12 — Bandeja nativa de Windows (CR-221):** mientras el Servidor PC
  corre, existe un icono en la bandeja del sistema de Windows, creado con el
  icono de marca de la app (el mismo de W1) y con el mismo repertorio de
  menú de W1: «Abrir interfaz de gestión» (sin icono), «Iniciar al
  arrancar el equipo», «Mando virtual (DualSense)» y «Detener servidor».
  «Abrir interfaz de gestión» abre la página en el navegador
  predeterminado del PC (último escalón de la cascada de W3, CR-220);
  «Detener servidor» activa el mismo flag de parada que W4. Como en
  Windows no existen el autoarranque XDG (W5) ni `/dev/uhid` (W10), sus dos
  ítems se muestran DESHABILITADOS (visibles, no ocultos) y su error queda
  en fail-soft (E5/E9/E10) sin afectar al pairing. El icono vive en un hilo
  propio con el bucle de mensajes Win32 que la plataforma exige (ENG §4,
  excepción FFI declarada); si el icono no se puede crear, el servidor
  sigue por stdout y la página HTTP (W7/E4).

SPEC-010 §7 E10 pasa a «Superficie ausente en Windows (W11/W12):
autoarranque XDG y mando virtual ausentes; el fallo se informa (E5/E9), el
estado del servidor no cambia y la página sigue operativa». La bandeja ya
no es una superficie ausente: tiene su propia regla (W12) y su fail-soft
(W7).

SPEC-010 §9 gana AC-10: «dado Windows, el proceso del Servidor PC arranca
y crea el icono de bandeja nativo con el menú de W1; «Abrir interfaz de
gestión» abre la página y «Detener servidor» termina el proceso;
«Iniciar al arrancar el equipo» y «Mando virtual (DualSense)» aparecen
deshabilitados; sin icono el arranque continúa (W7/W12, E10).
TEST-0327».

ENG §4 añade el módulo FFI declarado: «el bucle de mensajes Win32 de la
bandeja de Windows (`server/src/tray_windows.rs`, CR-221) es un módulo FFI
declarado: `tray-icon` documenta que en Windows el icono requiere un bucle
de mensajes en el hilo que lo crea». ENG §13 regla 7 se alinea con esa
declaración.
```

## 3. Motivation

El owner pidió «añade la bandeja nativa de Windows al Servidor PC con su
CR». CR-220 declaró la bandeja ausente en Windows porque `ksni` es un
StatusNotifierItem de D-Bus y no existe allí; el resultado es un servidor
sin icono ni parada desde la bandeja. En banco (Windows, 2026-12-03) el
crate `tray-icon` 0.27 crea el icono sobre `Shell_NotifyIcon` y su menú
sobre `muda`; `cargo check`, `cargo clippy … -D warnings` y
`cargo test -p twinpad-server` pasan, y el binario arranca registrando
«Twinpad: bandeja de Windows activa (CR-221, SPEC-010 W12)» y «Twinpad:
interfaz local abierta en http://127.0.0.1:8430/ (W3)». `tray-icon`
documenta que en Windows el icono necesita un bucle de mensajes en el hilo
que lo crea; ese bucle es FFI Win32 y por eso ENG §4 lo declara.

La verificación visual del icono en el área de notificación y los clics de
sus ítems quedan para el banco del owner (TEST-0327); en el banco del
agente no hay escritorio observable.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 | No | El Servidor PC sigue siendo el mismo; la bandeja cae dentro de su superficie local | None |
| SPEC-001 | No | Wire y QR intactos | None |
| SPEC-010 | Yes | W12 nueva; W1/W7/W11/E10/AC-10 y §1 precisados | Update (0.9.0) |
| ENG | Yes | §4/§13 declaran el módulo FFI del bucle de mensajes Win32 | Update (0.1.1) |
| ARCH | No | La bandeja sigue siendo un adaptador de plataforma del Servidor PC | None |
| DES-005 | Yes | Nota de realización: `tray_windows.rs` comparte rasterizador con `brand_icon` | Update when regenerated |
| TEST-0327 | Yes | Verificación manual en Windows (icono, menú, apertura y parada) | Add row |
| TEST-0328 | Yes | Test Rust del rasterizador compartido del icono | Add row |
| Code | Yes | `server/src/brand_icon.rs` (nuevo), `server/src/tray_windows.rs` (nuevo), `server/src/tray.rs`, `server/src/lib.rs`, `server/Cargo.toml` | Applied |
| Data / migrations | No | Sin datos nuevos | None |
| Integrations / contracts | No | Sin cambio de wire | None |

## 5. Options considered

1. **`tray-icon` + bucle de mensajes Win32 en un módulo FFI declarado (elegida).**
   Icono y menú nativos con el crate mantenido de tauri-apps; el bucle es
   FFI mínimo y queda declarado en ENG §4, como exige el propio repo para
   las fronteras de plataforma.
2. **`winit` como bucle de mensajes (sin `unsafe` propio).** Evita la
   excepción FFI, pero mete una pila GUI completa (decenas de crates) solo
   para bombear mensajes; desproporcionado para una bandeja.
3. **Dejar Windows sin bandeja (estado de CR-220).** El owner pide la
   bandeja nativa; además la parada desde el menú no existe en Windows.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la bandeja nativa de Windows es una superficie del
  Servidor PC, no un cambio de comportamiento de sesión: se implementa con
  `tray-icon`/`muda` y el mismo repertorio de menú de W1, los ítems sin
  backend se muestran deshabilitados y el bucle de mensajes se declara como
  módulo FFI en ENG §4. El rasterizador del icono se comparte con la
  bandeja Linux para que ambas muestren el mismo icono.
- **Rollout:** misma iteración.
- **Límite declarado:** en el banco del agente no hay escritorio
  observable: el icono se creó sin error y el log lo confirma, pero la
  apariencia en el área de notificación y los clics de los ítems
  («Abrir interfaz», «Detener servidor») quedan para TEST-0327 en el banco
  del owner.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-010 0.9.0, ENG 0.1.1)
- [x] Dependent documents updated (índice de specs, índice de CRs)
- [x] Tests added/updated (TEST-0327 manual, TEST-0328 Rust)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial)
- [x] Indexes (`_index.md`) updated
- [x] Code applied in the `windows` branch
- [ ] En un escritorio Windows observable, confirmar la apariencia del icono en el área de notificación
- [ ] Probar los clics «Abrir interfaz de gestión» y «Detener servidor» (TEST-0327)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-03 | Buffy (agente) | Abierto y aplicado: bandeja nativa de Windows (W12), excepción FFI declarada en ENG §4 y rasterizador del icono compartido con Linux |
