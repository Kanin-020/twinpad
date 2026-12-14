# SPEC-008 — Superficie de controles táctiles configurables

| | |
|---|---|
| ID | SPEC-008 |
| Title | Controles táctiles configurables en la app (REQ-008) |
| Version | 0.5.0 |
| Status | `Draft` |
| Owner | Eng lead |
| Implements | REQ-008 (AC-1, AC-2, AC-3) |
| Realized by | DES-002 (CR-157) |
| Verified by | TEST-023, TEST-090, TEST-0264, TEST-0266 |
| Last updated | 2026-11-29 |

## 1. Purpose

Fija el comportamiento observable de la superficie táctil Android: mover/redimensionar controles en un perfil nombrado, guardar y elegir perfiles globales y por juego, cargar automáticamente con precedencia juego → global → distribución predeterminada y advertir conflictos (REQ-008 AC-1..AC-3). La distribución predeterminada del layout de desarrollador es una plantilla seleccionable e inmutable; la edición no emite inputs. Los inputs de uso viajan por la Signature HID (SPEC-004).

## 2. Definitions

- **Control táctil**: elemento interactivo de la superficie: `button`, `stick` (joystick virtual) o `dpad`.
- **Asignación**: el Elemento HID de SPEC-004 §2 al que un control envía.
- **Perfil táctil**: conjunto nombrado de controles, posiciones y asignaciones guardado en el dispositivo; tiene alcance global o de un juego.
- **Distribución predeterminada**: plantilla de solo lectura extraída de `res/layout/profile_map.xml`; seleccionable y copiable al crear un perfil, nunca editable directamente.
- Ver CTX §8: Input táctil.

> **Nota (CR-077 v2, update pendiente — 2026-11-05):** el render de los
> controles táctiles usa los tokens de `docs/design/DESIGN.md`
> (Featurebase dark): plato/base Charcoal Panel con hairline Slate Edge de
> 1 dp (`bg_control.xml`), caras de botón/flechas del D-pad y pulgar del
> stick en blanco 92 % (`touch_button.xml`/`stick_thumb.xml`, token
> `design_white_92`, presionado Cloud White), etiquetas y chevrons en
> Charcoal Panel con la familia Inter. El estilo NO altera geometrías,
> hit-areas ni comportamiento (CR-071/CR-072 intactos).
>
> **Nota (CR-112, 2026-11-24):** las etiquetas usan Inter Medium (peso 500),
> el peso que DESIGN.md asigna a etiquetas; Home (`button_extra_1`), Select
> (`button_select`) y Start (`button_start`) se dibujan con icono Charcoal
> Panel centrado en la cara en lugar de texto, porque en un mando físico
> esos tres botones no llevan etiqueta. Sigue sin alterar geometrías,
> hit-areas ni comportamiento.

## 3. Preconditions

- La **edición** puede hacerse sin sesión (offline, en el dispositivo).
- El **uso** requiere sesión operativa (SPEC-001) y canal HID (SPEC-004).

## 4. Inputs

| Field | Type | Constraints | Required |
|---|---|---|---|
| Acción de editor | evento de usuario | seleccionar, mover o redimensionar un control del perfil nombrado activo; guardar o salir | edición |
| Perfil a crear | nombre + alcance | nombre no vacío; alcance global o juego actual; copia de plantilla elegida | crear perfil |
| Perfil a aplicar | identificador del juego + elección del usuario | juego detectado/elegido o selección manual; precedencia juego → global → predeterminado | uso |
| Interacción táctil | evento de pantalla | toque/arrastre sobre un control | uso |

Restricciones del perfil: ≤ 24 controles (capacidad de SPEC-004); cada control con exactamente una asignación o ninguna; posiciones en coordenadas normalizadas 0…1 de la superficie.

## 5. Outputs

| Result | Value / shape | Condition |
|---|---|---|
| Superficie operativa | controles del perfil visibles y capturando | perfil activo con sesión (AC-1) |
| Perfil guardado | persistente en el dispositivo, nombrado y con alcance global o de juego | acción de guardar |
| Selección/carga automática | perfil de juego elegido; si falta, global activo; si falta, distribución predeterminada | inicio/cambio de juego o selección manual (AC-2) |
| Advertencia de conflicto | aviso visible; el control sin asignar se muestra atenuado y no envía | control sin asignar (AC-3) |

## 6. States

- `S0 Editing`: editor explícitamente activado sobre un perfil guardado y editable; no se emiten inputs táctiles.
- `S1 InSession`: modo normal; la superficie aplica el perfil elegido y los controles capturan/envían.
- La distribución predeterminada es un origen de solo lectura, nunca estado editable ni destino de guardado.

| From | Event | To | Side effects |
|---|---|---|---|
| `S1` | entrar en edición de perfil guardado | `S0` | cancela gestos activos y no emite reportes táctiles de edición |
| `S0` | mover/redimensionar control | `S0` | cambia solo la copia en edición |
| `S0` | guardar perfil | `S0` | persiste el perfil nombrado; la selección activa lo usa |
| `S0` | salir de edición | `S1` | aplica el perfil guardado; sin guardar mantiene el último perfil persistido |
| `S1` | seleccionar perfil para juego | `S1` | queda como selección de ese juego |
| `S1` | seleccionar perfil global | `S1` | pasa a ser global activo y fallback |
| `S1` | no hay selección para juego ni global | `S1` | usa la distribución predeterminada |

Invariant: solo `S1` envía; todo control operativo tiene asignación válida (SPEC-004 R4), y los sin asignar no envían.

## 7. Main flow

1. El usuario selecciona la distribución predeterminada o un perfil y crea una copia nombrada global o para el juego actual.
2. Entra a editar esa copia y mueve/redimensiona controles existentes; la edición no emite inputs.
3. Guarda la copia; la plantilla predeterminada permanece inmutable.
4. Elige qué perfil aplicar. Para cada juego, la precedencia es: selección para ese juego → perfil global activo → distribución predeterminada (AC-2).
5. En modo normal, los toques generan inputs por la Signature HID (SPEC-004 §7).

## 8. Alternative flows

### 8.1 Control sin asignar (AC-3)

- **Trigger:** un control del perfil activo no tiene asignación.
- **Flow:** al activar el perfil, la app advierte el conflicto y lo muestra atenuado.
- **Result:** el control no envía inputs hasta que el usuario lo asigne.

### 8.2 Import de configuración

- **Trigger:** el usuario importa un perfil de otro dispositivo o de la comunidad.
- **Flow:** el perfil se valida con las mismas restricciones (≤ 24, asignaciones válidas de SPEC-004 §2); inválido → rechazo con detalle, sin modificar el perfil vigente.
- **Result:** perfil importado disponible; requiere activación del usuario.

## 9. Errors

| Condition | Observable behavior | Error code / message |
|---|---|---|
| Intentar editar/guardar directamente la distribución predeterminada | la acción no está disponible; se debe crear una copia nombrada | — |
| Perfil con > 24 controles al guardar/importar | rechazo indicando el límite | mensaje |
| Corrupción del perfil persistido | se descarta el perfil corrupto; se aplica el default; aviso al usuario | aviso |
| Import inválido | rechazo con detalle; perfil vigente intacto | mensaje |

## 10. Edge cases

| Case | Expected behavior |
|---|---|
| Dos controles superpuestos | permitido; el superior (orden de capa) captura el toque |
| Control fuera de los límites de pantalla al importar | se clampea a coordenadas válidas |
| Varios perfiles de juego | el usuario elige el activo de ese juego; tiene prioridad sobre el global |
| Varios perfiles globales | el usuario elige uno como global activo; es fallback para cualquier juego sin selección propia |
| No existe perfil elegido para juego ni global | se usa la distribución predeterminada inmutable |
| Cambio de orientación en `S1` | la superficie re-posiciona según coordenadas normalizadas; sin perder estado de pulsación |
| Juego sin selección propia y sin global activo | se aplica la distribución predeterminada (plantilla de solo lectura) |

## 11. Business rules

- **R1:** todo control operativo mapea a exactamente un Elemento HID de SPEC-004 §2; sin asignación no envía (AC-3, SPEC-004 R4).
- **R2:** se activa la selección del juego si existe; en su defecto el perfil global activo; en su defecto la distribución predeterminada.
- **R3:** solo se puede editar una copia nombrada global o de juego. El preset `profile_map.xml` es seleccionable/plantilla de solo lectura y no se sobrescribe.
- **R4:** durante `S0` no se envía ningún input táctil; los eventos de edición solo actualizan la copia seleccionada y nunca llegan al controlador HID (NFR-002).
- **R5 (CR-196, sustituye el texto de CR-032):** la distribución elegida en el drawer (SPEC-002 R19) es una vista del perfil: el JSON persistido no se reescribe y cada elección se aplica sobre el perfil resuelto, no sobre la vista anterior. Las vistas son: **Twinpad** (el perfil tal como está guardado; de fábrica cruceta arriba a la izquierda, los dos sticks a la misma altura, A abajo, B derecha, X izquierda, Y arriba), **XBOX** (como Twinpad, pero la cruceta y el stick izquierdo intercambian su posición: stick izquierdo arriba y cruceta abajo, así que los sticks dejan de estar a la misma altura; cada control conserva su tamaño y el lado izquierdo entero sube un 2 % de la altura, sin cambiar la separación entre cruceta y stick), **PlayStation** (como Twinpad, con las etiquetas de los cuatro botones de cara en △ arriba, □ izquierda, ○ derecha y ✕ abajo) y **Nintendo** (igual que XBOX, con el mismo lado izquierdo subido, y los cuatro botones de cara en A derecha, B abajo, X arriba e Y izquierda). Los ids, etiquetas y asignaciones viajan con su control. El mando físico aplica el intercambio A↔B/X↔Y solo con Nintendo; la Signature de SPEC-004 es invariante.
- **R6:** los perfiles guardados son portables con validación idéntica a la local.
- **R7 (CR-157):** crear un perfil copia la distribución actualmente elegida; guardado y selección distinguen alcance global y por juego; perfiles legacy JSON se eliminan una sola vez al actualizar a este formato y no se migran.
- **R8 (CR-159):** el usuario puede eliminar cualquier perfil guardado, nunca la plantilla predeterminada. La app pide confirmación; al confirmar, elimina el perfil y sus selecciones globales o por juego que lo referencian, y aplica de nuevo la precedencia juego → global → distribución predeterminada.

## 12. Contracts

| Contract | Canonical source | Notes |
|---|---|---|
| Elementos HID asignables | SPEC-004 §2 | referenciado |
| Formato de Config externa que genera perfiles | SPEC-007 §4 | v1 |
| Autenticación y sesión | SPEC-001/002 | referenciados |

## 13. Examples (Given / When / Then)

```gherkin
Scenario: Editar una copia guardada sin enviar inputs
  Given una copia nombrada de la distribución predeterminada está en edición
  When el usuario mueve y redimensiona un control y guarda
  Then la copia se persiste con las nuevas bounds
  And no se emiten inputs táctiles durante la edición
  And la distribución predeterminada permanece sin cambios

Scenario: Carga automática (REQ-008 AC-2)
  Given una selección de perfil para "pacdemo" y un perfil global activo
  When "pacdemo" se detecta en una nueva sesión
  Then se aplica el perfil de "pacdemo"
  Given no hay selección de perfil para "pacdemo" y sí hay perfil global activo
  When "pacdemo" se detecta
  Then se aplica el perfil global
  Given no hay perfil específico ni global
  Then se aplica la distribución predeterminada

Scenario: Control sin asignar (REQ-008 AC-3)
  Given un perfil con un button sin asignación
  When el usuario activa el perfil
  Then la app advierte el conflicto, el control se ve atenuado y no envía inputs
```

## 14. Invariants

- Ningún control sin asignación envía inputs en ningún estado.
- La distribución predeterminada no puede modificarse por las operaciones de edición o guardado.
- Solo los gestos de `S1` pueden emitir inputs táctiles; ningún gesto de `S0` llega a la ruta HID.
- En `S1`, la selección específica del juego prevalece sobre la global; la global sobre el preset.

## 15. What "complies" means

Cumple este SPEC quien honre §3, produzca §5, reproduzca §9, cumpla §10, mantenga §14 y pase §16. Lo no definido no es requerido.

## 16. Verification

| Aspect | Verified by |
|---|---|
| Edición de bounds, copia de solo lectura, perfiles nombrados globales/por juego, precedencia, compatibilidad de datos y no emisión de inputs (CR-157) | TEST-0264 |
| Eliminación confirmada de un perfil guardado, limpieza de selecciones y fallback según precedencia (CR-159) | TEST-0266 |
| Carga automática y conflicto (AC-1..AC-3) | TEST-023 |

| Distribución Nintendo de los botones de cara del perfil táctil y swap A↔B/X↔Y del mando físico (CR-032) | TEST-090 |
| Vistas de distribución del mando: Twinpad, XBOX, PlayStation y Nintendo (CR-196) | TEST-0301 |

## 17. Open questions

- ¿Formato de export (mismo JSON de SPEC-007 u otro)? — owner: Eng lead — 2026-10-07 — abierta

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-10-07 | Eng lead + agent | Draft inicial: superficie táctil configurable y perfiles |
| 0.2.0 | 2026-10-28 | Product owner (CR-032) | R5: vista de distribución Nintendo de los botones de cara; el JSON persistido no se reescribe; TEST-090 |
| 0.5.0 | 2026-12-14 | Owner (CR-196) | R5: cinco vistas de distribución (Twinpad, XBOX, PlayStation, Nintendo y DS), aplicadas sobre el perfil resuelto; TEST-0301 |
| 0.6.0 | 2026-12-14 | Owner (CR-196) | R5: Nintendo pasa a ser XBOX cambiando solo los botones de cara, el lado izquierdo de XBOX y Nintendo sube un 2 % y se retira DS; TEST-0301 |
| 0.3.0 | 2026-11-29 | Product owner + Buffy (CR-157) | Editor de movimiento/tamaño en perfiles nombrados, globales y por juego; precedencia juego → global → preset inmutable; JSON legacy eliminado una sola vez; TEST-0264 |
| 0.4.0 | 2026-11-29 | Product owner + Buffy (CR-159) | Eliminar perfiles guardados con confirmación y aplicar el fallback por precedencia; TEST-0266 |
