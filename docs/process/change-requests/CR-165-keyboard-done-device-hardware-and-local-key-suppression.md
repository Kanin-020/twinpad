# Change Request (CR) — CR-165 — Twinpad

| | |
|---|---|
| ID | CR-165 |
| Title | Android: «Listo» del teclado solo oculta el IME, aviso de hardware ausente en NFC/micrófono/cámara y supresión de la ruta de teclado físico de Cemu |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-11-29 |
| Decided | 2026-11-29 |
| Decided by | Owner (preguntas de sesión respondidas: «Solo ocultar teclado» y «Toast y apagar») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, SPEC-006 |
| Sections | SPEC-002 §5, §11 (R27 revisada, R31 nueva), §16; SPEC-006 §4 (`keyboard_request`/`keyboard_input`) y §16 |
| Current version → new version | SPEC-002 `1.26.0 → 1.27.0`; SPEC-006 `1.33.0 → 1.34.0` |

## 2. Requested change

**Current:**

```text
1. En el teclado del teléfono, la acción Done del IME («Listo») ejecuta
   keyboard_input confirm: Cemu cierra el form y el overlay desaparece sin
   que el usuario pueda volver al texto; si el overlay se abrió a mano
   (CR-153) el confirm no tiene form que cerrar y el panel sigue abierto.
2. Activar NFC, Micrófono o Cámara cuando el teléfono no tiene el hardware
   deja la preferencia encendida y no se informa de nada: la captura
   simplemente nunca arranca.
3. CR-044 dice que, con Twinpad conectado, el teclado físico del PC deja de
   alimentar el swkbd; sin embargo MainWindow::OnChar y
   PadViewFrame::OnChar siguen llamando a swkbd_keyInput con el form activo,
   así que lo tecleado en el PC y el texto completo que llega del teléfono
   (`keyboard_input update`) compiten sobre el mismo formString.
```

**Proposed:**

```text
1. La acción Done del IME («Listo») oculta SOLO el teclado del teléfono: no
   envía keyboard_input, el panel y el texto siguen abiertos y editables, y
   tocar el campo vuelve a mostrar el teclado. `confirm` queda reservado al
   botón «Aceptar» y `cancel` a «Cancelar» (SPEC-006 §4, SPEC-002 R27).
2. Activar un interruptor de envío sin el hardware correspondiente muestra
   un toast («Este teléfono no tiene NFC / micrófono / cámara») y devuelve el
   interruptor a apagado sin persistir el encendido: no hay demanda, no se
   pide permiso y no se captura (SPEC-002 R31).
3. Con Twinpad conectado, el teclado físico del PC no alimenta el form del
   swkbd (`swkbd_localKeyboardInputAllowed`): el único editor es el IME del
   teléfono, de modo que el texto viaja al PC por `keyboard_input` una sola
   vez y no se duplica (SPEC-006 §4).
```

## 3. Motivation

Tres reportes del owner en la misma sesión: «Cuando en el teclado (android, no el de twinpad), se le da listo no se minimiza o cierra»; «Cuando se activa NFC, micro, cámara y no hay físicamente en el dispositivo android debe salir un toast que diga que no hay en el teléfono»; «Cuando se escriba en el teclado se debe pasar la entrada del teclado al pc, y ver que no choque con la entrada de cemu para evitar que escriba doble».

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-002 / REQ-006 | No | Sin capacidad nueva; el wire no cambia | None |
| SPEC-002 | Yes | R27 (Done) y R31 (hardware ausente) | Update (1.27.0) |
| SPEC-006 | Yes | §4: disparadores de `keyboard_input` y supresión de la ruta local del swkbd con Twinpad conectado | Update (1.34.0) |
| ARCH | No | Mismas fronteras (Activity → ViewModel → sesión; adaptador Cemu) | None |
| DES-002 | Yes | Controladores del overlay y del drawer | Update (0.24.0) |
| DES-004 | Yes | §7.3: ruta local del swkbd suprimida | Update (1.22.0) |
| Code | Yes | `ui/KeyboardOverlayController`, nuevo `ui/DeviceSendGate`, `ui/SettingsDrawerController`, `strings.xml`; Cemu `swkbd`, `MainWindow`, `PadViewFrame` | ~120 líneas |
| Data / migrations | No | Sin claves nuevas; el encendido rechazado no se persiste | None |
| Integrations / contracts | No | `keyboard_input` conserva formato y valores; solo cambia qué acción del IME lo emite | None |

## 5. Options considered

1. **Done = ocultar IME sin enviar (elegida por el owner)**, `confirm` solo con «Aceptar» — el usuario puede corregir el texto antes de aceptar; el panel sigue visible. Un «Listo» que confirma cerraba el form sin vuelta atrás (opción «Confirmar y cerrar») y otro que confirmaba dejando el panel abierto quedaba incoherente («Confirmar y mantener panel»).
2. Toast informativo dejando el interruptor encendido — la preferencia prometía un envío que nunca ocurre; el owner eligió avisar y apagar.
3. No tocar la ruta local del swkbd — el doble texto persiste con el teclado físico del PC.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** las tres conductas se resuelven con los contratos vigentes: `keyboard_input` conserva su forma estricta y solo cambia el disparador; el hardware se consulta con `PackageManager` (sin permisos nuevos ni dependencias); la supresión de la ruta local ya estaba declarada en CR-044 y aquí se aplica de verdad.
- **Rollout:** misma release; sin migración. La supresión en Cemu y el teclado en el teléfono quedan pendientes de verificación física (no hay banco ni dispositivo en este entorno).

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.27.0, SPEC-006 1.34.0)
- [x] Dependent documents updated (DES-002 0.24.0, DES-004 1.22.0)
- [x] Tests added/updated (TEST-0267, TEST-0268)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-29 | Buffy (agente) | Abierto y aplicado por petición directa del owner: Done solo oculta el IME, aviso y apagado con hardware ausente, y supresión de la ruta de teclado físico de Cemu con Twinpad conectado |
