# Change Request (CR) — CR-153 — Twinpad

| | |
|---|---|
| ID | CR-153 |
| Title | Botón de teclado en la vista de sesión: abre el IME y envía `keyboard_input` por el transporte elegido |
| Type | `New behavior` |
| Status | `Applied` |
| Author | Buffy (agente) |
| Created | 2026-11-28 |
| Decided | 2026-11-28 |
| Decided by | Owner del proyecto (usuario, chat de sesión) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-002` |
| Sections | §5 (Outputs), §11 (nueva R27), §16 (Verification) |
| Current version → new version | SPEC-002 `1.20.0 → 1.21.0` |

## 2. Requested change

> 💡 Exact before/after. For behavior changes: a redline diff of the affected SPEC sections.

**Current:**

```text
SPEC-002 §11 R1–R26: la vista de sesión muestra el video, la superficie
táctil, el HUD, el slider de métricas y el botón de ajustes. El teclado del
teléfono (overlay `keyboard_input`, CR-044) solo aparece cuando el juego lo
pide con `keyboard_request on=true` y «cemu» está seleccionado; no hay
ninguna acción del usuario para abrirlo.
```

**Proposed:**

```text
SPEC-002 §5 + §11 R27: la vista de sesión incluye un botón de teclado
justo debajo del botón de ajustes, con icono de teclado. Al pulsarlo se
abre el teclado del teléfono (IME) y el campo de la sesión SIN esperar
`keyboard_request`, y lo escrito se envía como `keyboard_input`
(SPEC-006 §4, CR-044) por la sesión viva: el medio es el de la sesión
—LAN o canal SPP de Bluetooth— según la sección «Transporte» (R25), sin
transporte propio ni mensajes nuevos. Con el overlay ya abierto el botón
lo cierra enviando `cancel`. Si el juego cierra su teclado (`on=false`) o
la sesión termina, el overlay se cierra.
```

## 3. Motivation

Petición del owner (2026-11-28): «quiero que agregues un botón que abra el teclado android, justo debajo del botón de config, con el icono de un teclado, y pasar las inputs del teclado ya sea por auto lan o bt dependiendo de lo elegido». Hoy el IME solo aparece cuando Cemu abre un `swkbd`; si el juego no lo pide (o el pedido se pierde) no hay forma de escribir desde el teléfono.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | el contrato del Plugin (`keyboard_request`/`keyboard_input`) no cambia | none |
| SPEC-002 | yes | §5, R27 y §16: botón de teclado en la sesión | update (1.21.0) |
| SPEC-006 | no | el wire sigue siendo el de CR-044; no hay mensaje nuevo | none |
| ARCH | no | mismas fronteras (Activity → ViewModel → sesión) | none |
| DES-002 | no | la vista de sesión y sus controladores ya están descritos; el botón no cambia la frontera | none |
| TEST-0109 | no | sigue cubriendo el codec `keyboard_input` | none |
| TEST-0263 | new | regla de visibilidad del overlay (demanda vs apertura manual) | add row |
| Code | yes | `fragment_session.xml`, `ic_keyboard.xml`, `KeyboardOverlayController`, `strings.xml` | ~80 líneas |
| Data / migrations | no | sin preferencias nuevas | none |
| Integrations / contracts | no | Cemu ya valida `keyboard_input` (CR-044) | none |

## 5. Options considered

1. **Botón que reutiliza el overlay de CR-044** — pedido del owner; el texto ya viaja por la sesión, que es LAN o SPP según «Transporte», así que no hace falta wire ni ruta nuevos.
2. Mensaje nuevo de teclas físicas (key down/up) inyectadas en Cemu — exige contrato nuevo en SPEC-006 y una vía de inyección que el Plugin no tiene; fuera de este CR.
3. Dejar solo la apertura gobernada por `keyboard_request` — es el estado actual, y deja al usuario sin teclado cuando el juego no lo pide.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** el botón resuelve la petición con el contrato vigente: `keyboard_input` ya existe y la sesión ya elige LAN o SPP con la preferencia de transporte de R25, de modo que «auto / LAN / BT» se cumple sin inventar mensajes ni rutas. Una apertura manual no se cierra por falta de demanda (solo al perder el juego o al mandar el juego `on=false`), y el fin de sesión la cierra.
- **Rollout:** misma release; sin migración. Verificación en teléfono (IME real y salida hacia Cemu) pendiente de banco.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-002 1.21.0, R27)
- [x] Dependent documents updated (ninguno: wire y DES sin cambios)
- [x] Tests added/updated (TEST-0263)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | Buffy (agente) | Abierto y aplicado por petición directa del owner: botón de teclado bajo ajustes que abre el IME y envía `keyboard_input` por la sesión (LAN/SPP según transporte) |
