# Change Request (CR) — CR-195 — Twinpad

| | |
|---|---|
| ID | CR-195 |
| Title | Interfaz del Servidor PC y de la app Android en español e inglés |
| Type | `New behavior` |
| Status | `Open` |
| Author | Buffy (agente), a petición del owner |
| Created | 2026-12-13 |
| Decided | `-` |
| Decided by | `-` |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-010, SPEC-002, DES-005 |
| Sections | SPEC-010 §4 (fila del menú del tray), §5 W2/W10; SPEC-002 §9, R4 |
| Current version → new version | SPEC-010 `0.7.0 → 0.8.0`, SPEC-002 `1.30.0 → 1.31.0`, DES-005 `0.6.0 → 0.7.0` |

## 2. Requested change

**Current (SPEC-010 §4, fila del menú del tray):**

```text
| Menú del tray | usuario local | {Abrir interfaz de gestión (sin icono), Iniciar al arrancar el equipo, Mando virtual (DualSense), Detener servidor} | §5 W1–W4, W10 |
```

**Proposed:**

```text
| Menú del tray | usuario local | {Abrir interfaz de gestión (sin icono), Iniciar al arrancar el equipo, Mando virtual (DualSense), Detener servidor}, en español o inglés según el entorno del usuario (`TWINPAD_LANG` → `LC_ALL` → `LC_MESSAGES` → `LANG`; sin preferencia legible, inglés) | §5 W1–W4, W10 |
```

**Current (SPEC-010 §5 W2/W10: la página):**

```text
la página muestra «Mando virtual (DualSense): Activado/Desactivado»
```

**Proposed:**

```text
la página sale servida en español (texto canónico, el que leen los tests y el panel
de Decky) y, con JavaScript, se muestra en el idioma del navegador: español si su
idioma empieza por «es», inglés en el resto. Un selector en el encabezado fija el
idioma a mano; la elección se guarda en el navegador y gana sobre el idioma del
navegador. Sin JavaScript la página queda en español.
```

**Current (SPEC-002 §9):**

```text
Texto canónico de las cadenas de la app, en `res/values/strings.xml`.
```

**Proposed:**

```text
Texto canónico de las cadenas de la app, en `res/values/strings.xml` (español). El
inglés vive en `res/values-en/strings.xml` con las mismas claves y marcadores; las
etiquetas de las entradas del mando físico («Stick izquierdo», «Gatillo LT»,
«Cruceta ↑»…) pasan de constante de código a recurso (R4). Sin elección del
usuario manda el idioma del teléfono. En el cajón de ajustes, «Cambiar idioma»
abre un popup con español e inglés; la elección se guarda en la app y se aplica
con la configuración del contexto en `attachBaseContext` (`App` y
`TwinpadActivity`), y la actividad se recrea al elegir. Se evita
`setApplicationLocales` porque Android 16 lo ignora sin `localeConfig`. El popup sigue DESIGN.md (`res/layout/dialog_language.xml`):
Floating Product Panel en Charcoal Panel con radio 16 y borde Slate Edge, etiqueta
en Signal Violet, título Inter 22/500 Cloud White, filas de opción con radio 16
y borde violeta en la elegida, y Cancelar como Outlined Dark Button. El panel
siempre mide 16:9: `sizeWindow` toma el 62 % del ancho (máximo 80 % del alto)
para alto, y las dos opciones van en una fila.
```

## 3. Motivation

Petición directa del owner (2026-12-13): el proyecto se publica en inglés y en
español, y la app Android queda en español para cualquier teléfono en inglés
porque el default de `values/` es español. SPEC-002 R4 ya exige cadenas en
recursos «i18n-ready», pero no dice qué idioma es el default ni dónde va el otro;
SPEC-010 fija los rótulos del tray y de la página en español literal.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-001 | no | — | none |
| REQ-002 | no | — | none |
| SPEC-010 | yes | §4 y §5 W2/W10 describen los textos en un solo idioma | update (0.8.0) |
| SPEC-002 | yes | §9 fija el español como único texto; R4 no nombra el idioma secundario | update (1.31.0) |
| ARCH | no | — | none |
| DES-005 | yes | §1 lista los rótulos del tray; añadir el módulo `server/src/i18n.rs` | update (0.7.0) |
| TEST-0135 | no | ancla `<textarea readonly`, «Sesiones activas: N», QR SVG y `/stop`; el HTML servido sigue en español | none |
| TEST-0146/0147/0148 | no | endpoints y tokens sin cambios | none |
| TEST-0299 | yes | nuevo: idioma del entorno y rótulos del tray (`server/src/i18n.rs`) | row en `testing/traceability.md` |
| TEST-0300 | yes | nuevo: idioma guardado a mano en la app (`LanguagePreference`) | row en `testing/traceability.md` |
| Code | yes | `server/src/i18n.rs` (nuevo), `server/src/tray.rs`, `server/ui/index.html` (diccionario `I18N` y selector de idioma), `server/ui/styles.css` (estilo del selector), `res/values-en/strings.xml` (nuevo), `ui/MappedControlLabels.kt` (nuevo), `ui/GamepadMapperDialog.kt`, `ui/LanguagePreference.kt` (nuevo), `App.kt` (nuevo `Application`), `ui/TwinpadActivity.kt` (nuevo, base de la actividad), `ui/PairingActivity.kt`, `ui/SettingsDrawerController.kt`, `res/layout/drawer_settings.xml`, `res/layout/dialog_language.xml` (nuevo), `res/drawable/bg_language_option.xml` (nuevo), `res/color/language_option_text.xml` y `res/color/language_option_button.xml` (nuevos), `res/values/themes.xml` (estilo del popup) | ~1 día, ya aplicado en el árbol de trabajo |
| Data / migrations | no | — | none |
| Integrations / contracts | no | el panel Decky sigue leyendo `GET /` y su ancla «Sesiones activas: N» en español | none |

## 5. Options considered

1. Traducir el servidor del lado del cliente (HTML español + diccionario en el script) y Android con `values-en` — el HTML servido no cambia, así que ni los tests ni el scraping de Decky se ven afectados, y el tray elige idioma al arrancar.
2. Servir el HTML ya traducido según el locale del servidor — rompe TEST-0135 y las anclas del panel Decky, y la página dejaría de seguir al navegador.
3. Do nothing — la app queda en español para todos y el tray y la página no ofrecen inglés.

## 6. Decision

- **Outcome:** `-`
- **Rationale:** `-`
- **Rollout:** `-`

## 7. Execution checklist

- [ ] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [ ] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST-0299)
- [x] `testing/traceability.md` rows updated
- [ ] Indexes (`_index.md`) updated
- [x] Code change merged (if any) — en el árbol de trabajo, sin commit

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-13 | Buffy (agente) | Opened |
| 0.2.0 | 2026-12-14 | Buffy (agente) | A petición del owner: la página local lleva un selector de idioma manual (guardado en el navegador) además del idioma del navegador |
| 0.3.0 | 2026-12-14 | Buffy (agente) | A petición del owner: la app Android gana «Cambiar idioma» en el cajón de ajustes; la elección se guarda y se aplica al arrancar (TEST-0300) |
| 0.4.0 | 2026-12-14 | Buffy (agente) | A petición del owner: el popup de idioma usa las reglas de DESIGN.md (panel flotante, filas de opción y Outlined Dark Button) en vez del diálogo del sistema; TEST-0300 suma el caso del popup |
| 0.5.0 | 2026-12-14 | Buffy (agente) | A petición del owner: el popup mantiene una relación de aspecto 16:9 (ventana medida 1708×960 px en el teléfono), con las opciones en una fila y Cancelar abajo |
