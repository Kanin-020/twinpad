# Change Request (CR) — CR-187 — Twinpad

| | | |
|---|---|---|
| ID | CR-187 |
| Title | Cemu: la inyección directa de Twinpad se limita a los VPAD mapeados con Twinpad y el DualSense virtual deja de quedar inerte |
| Type | `Behavior change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-11 |
| Decided | 2026-12-11 |
| Decided by | Owner (chat: «en input settings reconoce Twinpad 1 como un control en vez del DualSense, está un poco revuelto no sé cómo manejarlo correctamente») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-006`, `DES-004`, manifiesto del Servidor, traceability |
| Sections | SPEC-006 §4/§7 R12; DES-004 §1/§3/§6; `server/integrations.json` |
| Current version → new version | SPEC-006 `1.48.0 → 1.49.0`; DES-004 `1.24.0 → 1.25.0` |

## 2. Requested change

**Current:**

```text
Cemu anuncia [second_screen, audio, input_consumption] (CR-178). El Servidor
deja el DualSense virtual en neutro mientras Cemu está seleccionado.
VPADController::VPADRead sustituye CUALQUIER VPAD de los jugadores 1/2 por el
snapshot Twinpad mientras el cliente esté conectado, aunque ese VPAD esté
configurado con el DualSense virtual u otro mando.
Input Settings ofrece «Twinpad 1» y «DualSense» a la vez, pero solo el primero
recibe algo; el segundo aparece reconocido y no responde.
```

**Proposed:**

```text
Cemu NO anuncia input_consumption: el Servidor sigue espejando el input_report
en el DualSense virtual (SPEC-004 §8.4, CR-177 deja de aplicar a Cemu).

VPADController::VPADRead solo inyecta el snapshot Twinpad cuando el VPAD está
mapeado con Twinpad (o no tiene ningún controlador). Un VPAD configurado solo
con DualSense/SDL conserva la ruta normal de controladores, de modo que el
mando virtual vuelve a responder. Si un VPAD tiene Twinpad entre sus
controladores, la inyección directa conserva táctil, giro y el mapeo A/B del
GamePad y sustituye a los demás controladores de ese VPAD.

Regla de uso resultante, sin opciones nuevas:
- «Twinpad 1/2»: ruta directa completa (táctil, giro, dos jugadores). Es la
  opción por defecto del perfil automático.
- «DualSense»: mando virtual estándar del Servidor, útil para mandos locales o
  para quien prefiera la ruta SDL. No recibe el táctil Wii U del teléfono.
```

## 3. Motivation

El owner reporta que Input Settings muestra «Twinpad 1» en lugar del DualSense y
que el mando virtual ya no responde. La causa es la combinación de CR-178 (el
Servidor deja el DualSense en neutro) con una inyección directa que no distingue
el VPAD mapeado con Twinpad de uno configurado con otro mando. El resultado son
dos dispositivos visibles y una sola ruta funcional, sin forma de elegir la otra.

CR-186 retiró una preferencia de encoder porque no debía ser una decisión del
usuario; aquí ocurre lo contrario: el usuario sí elige el mando en Input
Settings y esa elección debe respetarse. No se añade un toggle: se corrige el
alcance de cada ruta.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | AC de input siguen cumpliéndose por la ruta directa o el mando virtual | none |
| SPEC-006 | yes | §4/§7 R12: Cemu anuncia solo [second_screen, audio] y la inyección directa se acota al VPAD Twinpad | update to 1.49.0 |
| SPEC-004 | no | §8.4 ya define el espejo cuando la integración no declara `input_consumption` | none |
| DES-004 | yes | §1/§3/§6 describen la regla de selección de mando | update to 1.25.0 |
| `server/integrations.json` | yes | `cemu.capabilities` pierde `input_consumption` | applied |
| Code | yes | `TwinpadClient` (anuncio/config), `VPADController` (alcance), manifiesto | applied |
| Tests | yes | TEST-0289 (anuncio sin capability); TEST-0293 (alcance del VPAD) | updated/new |
| Wire | no | `game_announce` usa una capability ya existente; no cambia el formato | compatible |
| Data / migrations | no | Sin estado persistido | none |

## 5. Options considered

1. **Solo mando virtual (quitar la ruta directa).** Es la ruta estándar de Cemu,
   pero pierde el táctil Wii U, el giro afinado y el jugador 2 del teléfono; el
   mando virtual del Servidor es Linux-only y solo refleja al dueño de inputs.
2. **Solo ruta directa (estado actual).** Conserva todas las funciones, pero
   ignora cualquier VPAD configurado con DualSense/SDL y hace inútil el mando
   virtual, que además el Servidor deja en neutro. Es la confusión reportada.
3. **Ruta directa solo para VPAD Twinpad + espejo del DualSense siempre
   (elegida).** Respeta la elección de Input Settings: Twinpad conserva todas
   sus funciones y el DualSense vuelve a ser un mando virtual funcional. Sin
   duplicar botones, porque cada VPAD usa una sola ruta.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** el usuario elige el mando en Input Settings; la integración no
  debe sustituirlo por debajo. La ruta directa sigue siendo la recomendada para
  la experiencia GamePad completa, y el mando virtual recupera su función
  estándar. CR-178 queda revertido solo para Cemu; RetroArch, Eden Duo y
  Dusklight conservan `input_consumption`.
- **Rollout:** misma release; sin migración. Si el usuario tenía un perfil con
  DualSense, ahora recibe input; si tenía Twinpad, nada cambia en su VPAD.

## 7. Execution checklist

- [x] Código aplicado: alcance de `VPADRead` y anuncio/config de Cemu
- [x] Manifiesto del Servidor actualizado
- [x] SPEC-006 actualizado y versión 1.49.0
- [x] DES-004 actualizado y versión 1.25.0
- [x] TEST-0289 actualizado y TEST-0293 añadido
- [x] `testing/traceability.md` actualizado
- [x] Índice de CRs actualizado
- [x] Build de Cemu y gate en verde

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-11 | Owner + Buffy (agente) | Abierto y aplicado tras revisar el estado de Input Settings: Twinpad directo solo en su VPAD y DualSense virtual funcional de nuevo |
