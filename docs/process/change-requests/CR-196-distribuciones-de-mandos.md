# Change Request (CR) — CR-196 — Twinpad

| | |
|---|---|
| ID | CR-196 |
| Title | Lista de distribuciones de fábrica (Twinpad, XBOX, PlayStation, Nintendo) en lugar del switch «Distribución Nintendo» |
| Type | Behavior change |
| Status | Approved |
| Author | Buffy (agent), a solicitud del Product owner |
| Created | 2026-12-14 |
| Decided | 2026-12-14 |
| Decided by | Product owner (por chat, 2026-12-14: lista de distribuciones por defecto; Xbox con el stick izquierdo arriba y la cruceta abajo; PlayStation con △○✕□ y sticks simétricos; luego DS fuera, Nintendo igual que XBOX cambiando solo los botones y el lado izquierdo de XBOX y Nintendo un poco más arriba) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-002, SPEC-008 |
| Sections | SPEC-002 §11 (regla R19); SPEC-008 §11 (regla R5) |
| Current version → new version | SPEC-002 1.30.0 → 1.32.0; SPEC-008 0.4.0 → 0.6.0 |

## 2. Requested change

**Current:**

```text
SPEC-002 R19 (CR-032): el drawer de ajustes incluye el interruptor
«Distribución Nintendo»: preferencia local persistente, apagada por
defecto. Activado, los cuatro botones de cara se muestran y se envían en
distribución Nintendo (A derecha, B abajo, X arriba, Y izquierda);
se aplica en caliente y también al mando físico.
SPEC-008 R5 (CR-032): con la preferencia activada, el perfil aplicado
presenta los cuatro botones de cara en distribución Nintendo; ids,
etiquetas y asignaciones viajan con su control, el resto queda intacto y
el JSON persistido no se reescribe.
```

**Proposed:**

```text
SPEC-002 R19 (CR-196, sustituye el texto de CR-032): el drawer de ajustes
incluye la sección «Distribución» con una lista de una sola elección de
las distribuciones de fábrica: Twinpad (por defecto), XBOX, PlayStation y
Nintendo. La elección es una preferencia local persistente; una
preferencia guardada por CR-032 (interruptor Nintendo encendido) se lee
como Nintendo, y sin elección se aplica Twinpad. Elegir una distribución
se aplica en caliente a la superficie táctil y al mando físico conectado
al teléfono (CR-028). La Signature HID de SPEC-004 §4 no cambia.

SPEC-008 R5 (CR-196): la distribución elegida es una vista del perfil; el
JSON persistido no se reescribe y cada elección se aplica sobre el perfil
resuelto, no sobre la vista anterior.
  - Twinpad: el perfil tal como está guardado (de fábrica: cruceta
    arriba a la izquierda, stick izquierdo y stick derecho a la misma
    altura, A abajo, B derecha, X izquierda, Y arriba).
  - XBOX: como Twinpad, pero la cruceta y el stick izquierdo intercambian
    su posición (stick izquierdo arriba, cruceta abajo), así que los dos
    sticks dejan de estar a la misma altura; el lado izquierdo entero sube
    un poco (2 % de la altura), sin cambiar la separación entre cruceta y
    stick.
  - PlayStation: como Twinpad, con las etiquetas de los cuatro botones de
    cara en △ (arriba), □ (izquierda), ○ (derecha) y ✕ (abajo).
  - Nintendo: igual que XBOX (mismo lado izquierdo, también subido) y los
    cuatro botones de cara en A derecha, B abajo, X arriba e Y izquierda.

El mando físico aplica el intercambio A↔B/X↔Y solo con Nintendo.
```

## 3. Motivation

El Product owner pidió por chat (2026-12-14) cambiar el interruptor de dos
estados por una lista de distribuciones de fábrica, porque el interruptor
solo cubría la disposición de los botones de cara y no el resto del mando
(posición de los sticks, etiquetas de PlayStation).
Las distribuciones describen el mando que el jugador tiene en la mano.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-008 | no | sigue cubriendo controles táctiles configurables | none |
| SPEC-002 | yes | R19 pasa de interruptor a lista de distribuciones | bump 1.32.0 |
| SPEC-004 | no | Signature sin cambios | none |
| SPEC-008 | yes | R5 describe las cuatro vistas del perfil | bump 0.6.0 |
| ARCH | no | sin cambios de boundaries | none |
| TEST-089 | yes | el store gana `distribution` con migración del interruptor | update |
| TEST-090 | yes | `applyFaceDistribution` sigue; las vistas nuevas van a TEST-0301 | update |
| TEST-0301 | yes | nueva prueba JVM de las cuatro distribuciones | add row |
| Code | yes | modelo `ControlDistribution`, `AndroidSettings(Store)`, drawer, `ProfileSurface`, host de `PairingActivity` | this PR |
| Data / migrations | yes | clave `nintendo_distribution` se migra a `distribution = NINTENDO`; sin pérdida del ajuste | read-side migration |
| Integrations / contracts | no | wire sin cambios | none |

## 5. Options considered

1. **Lista de distribuciones de fábrica aplicada como vista del perfil (propuesta)** — cubre el mando completo, es reversible y no toca el JSON del usuario.
2. Mantener el interruptor y añadir más interruptores — combinaciones sin sentido y un drawer que crece.
3. Reescribir las posiciones guardadas de cada perfil — destructivo con los perfiles del usuario y frágil ante import/export (SPEC-007).
4. Do nothing — el usuario seguiría sin poder elegir su mando.

## 6. Decision

- **Outcome:** Approved
- **Rationale:** el owner eligió por chat el alcance de las distribuciones y su comportamiento (Xbox con stick izquierdo arriba, PlayStation con glifos y sticks simétricos, Nintendo igual que XBOX cambiando solo los botones). Tres ajustes posteriores del mismo día: el lado izquierdo de XBOX y Nintendo sube un poco, Nintendo copia el lado izquierdo de XBOX y DS se retira de la lista. La preferencia es local y no toca el wire.
- **Rollout:** same release

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.32.0, SPEC-008 0.6.0)
- [x] Dependent documents updated (índice de CRs, traceability)
- [x] Tests added/updated (TEST-0301; TEST-089/090)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (this PR)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-14 | Buffy (agent) | Opened; aprobado por el owner el mismo día por chat |
| 0.2.0 | 2026-12-14 | Buffy (agent) | Applied: SPEC-002 1.31.0, SPEC-008 0.5.0, TEST-0301; verificado en el teléfono (Android 16) la lista del drawer y las cinco vistas de la superficie |
| 0.3.0 | 2026-12-14 | Buffy (agent) | Owner (chat): Nintendo es XBOX cambiando solo los botones, el lado izquierdo de XBOX y Nintendo sube un poco (2 %) y se retira DS. SPEC-002 1.32.0, SPEC-008 0.6.0, TEST-0301 actualizada |
