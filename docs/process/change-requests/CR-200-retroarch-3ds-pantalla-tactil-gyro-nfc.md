# Change Request (CR) — CR-200 — Twinpad

| | |
|---|---|
| ID | CR-200 |
| Title | RetroArch 3DS: recorte de pantalla y táctil, habilitación de sensores, puente NFC con parche de Azahar y lector NFC Android |
| Type | Behavior change |
| Status | Approved |
| Author | Buffy (agent), a solicitud del Product owner |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Product owner (por chat, 2026-12-15: «No parece haber transmisión de pantalla… no hay táctil, gyro, micrófono ni NFC; implementalos todos») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006, `docs/integrations/compatibility.md`, `integrations/retroarch/twinpad/README.md`, `server/integrations.json` |
| Sections | SPEC-006 §4 (`amiibo_tag`), §7 (host de RetroArch), §9 (errores), §11 R19, §12 (contrato NFC), §16 (verificación) |
| Current version → new version | SPEC-006 1.51.0 → 1.52.0; compatibilidad 0.2.5 → 0.2.6 |

## 2. Requested change

**Current:**

```text
RetroArch anuncia game_id="retroarch" y publica el cuadro completo o un
recorte de layout Twinpad pensado para DS. El táctil usa ese mismo recorte.
El host expone get_sensor_input (CR-197), pero no acepta set_sensor_state si
el driver nativo de sensores no existe. El manifiesto no declara amiibo_tag
para RetroArch. Android solo abre el lector NFC con el juego «cemu»
seleccionado. Un core no puede recibir tags NFC por libretro.
```

**Proposed:**

```text
Con el layout de Twinpad, el recorte de pantalla y el táctil distinguen 3DS
de DS por su relación de aspecto: 3DS apilado (5:6) deja la superior como
mitad de arriba completa y la inferior como 50% inferior centrado al 80%
del ancho (x=0.1, w=0.8); 3DS lado a lado (3:1) deja la superior en 5/9
izquierda y la inferior en 4/9 derecha; DS conserva mitades completas.

Con el plugin Twinpad cargado, set_sensor_state de acelerómetro/giroscopio
(ENABLE/DISABLE) devuelve true aunque el driver nativo no tenga sensores,
para que el core pida los ejes que entrega get_sensor_input.

El manifiesto de RetroArch declara amiibo_tag (gyro y nfc experimentales).
Android abre el lector NFC con «cemu» o «retroarch» seleccionado, sesión
vinculada y el ajuste «Activar envío NFC» activo. El plugin escribe el
volcado NTAG215 de 540 B (primeros 532 B del SDK + 8 B a cero) en un
archivo puente local (TWINPAD_NFC_FILE, si no $XDG_RUNTIME_DIR/twinpad-nfc.bin,
si no temporal) y lo borra con present=false, desconexión o cierre. El core
Azahar parcheado (patches/azahar-nfc.patch) sondea ese archivo en cada
retro_run y llama a LoadAmiibo/RemoveAmiibo sobre nfc:u; sin el parche el
core de fábrica no tiene interfaz NFC y no monta el tag.
```

## 3. Motivation

El owner probó *Super Mario 3D Land* en RetroArch con Twinpad y reportó cinco
funciones ausentes: pantalla, táctil, giro, micrófono y NFC. El diagnóstico en
vivo (2026-12-15) mostró que:

- el RetroArch del repo compilado con Twinpad ya publicaba pantalla
  (`phone frame on (900x1080)`), abría el micrófono (`open rate=48000`,
  `first read=128 samples`) y usaba la interfaz de sensores
  (`sensor interface in use (port 0)`), pero la build anterior no cargaba el
  plugin;
- el recorte de layout trataba el viewport 3DS como DS, por lo que la pantalla
  inferior se estiraba y el táctil se desfasaba;
- Azahar pedía habilitar acelerómetro/giroscopio y la petición fallaba porque
  el driver nativo de sensores no existe en este PC;
- el core Azahar libretro no tiene API NFC de libretro y Android solo
  habilitaba NFC con «cemu»; el manifiesto no declaraba `amiibo_tag` en
  RetroArch.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | no | sigue cubriendo inputs del Plugin | none |
| SPEC-006 | yes | §4/§7/§9/§11 R19/§12/§16 actualizados | bump 1.52.0 |
| Wire | no | mismos mensajes `amiibo_tag`, `touch_*`, `motion`, `mic_*` | none |
| `client-sdk` | no | `take_nfc`, `take_motion`/sensor y micrófono ya existían | none |
| Plugin `integrations/retroarch/twinpad` | yes | geometría 3DS, `TwinpadNfc`, sondeo NFC | this PR |
| Pegamento RetroArch | yes | override de `set_sensor_state` con plugin; recorte 3DS lado a lado | this PR |
| Core Azahar | yes | parche externo para leer el puente y montar/desmontar en `nfc:u` | `patches/azahar-nfc.patch` |
| Servidor | yes | manifiesto RetroArch con `amiibo_tag`, `gyro: experimental`, `nfc: experimental` | `server/integrations.json` y test |
| Android | yes | `nfcGameSelected` admite `cemu` y `retroarch` | código y test |
| Compatibilidad | yes | RetroArch 3DS NFC y gyro en amarillo; notas de prueba 3DS | bump 0.2.6 |
| Tests | yes | TEST-0305 (geometría), TEST-0306 (vivo), TEST-0307 (NFC), TEST-0308 (Android); TEST-0280 extendido | traceability |

## 5. Options considered

1. **Recorte 3DS + override de sensores + puente NFC + parche del core Azahar (propuesta)** — usa el wire existente, deja el lado host probado en vivo y aísla el único cambio de emulador en un parche reproducible.
2. Solo documentar la limitación NFC — dejaría el NFC inutilizable en 3DS pese a que Android y el plugin ya pueden entregar el volcado.
3. Añadir un campo o mensaje nuevo al wire — innecesario: `amiibo_tag` ya lleva el volcado completo y `motion` ya lleva la inercia.

## 6. Decision

- **Outcome:** Approved
- **Rationale:** el owner pidió implementar las cinco funciones. Cuatro se resuelven en el host/plugin (pantalla y táctil con geometría 3DS, giro con `set_sensor_state`, micrófono con la build correcta, NFC con puente local) y la quinta en el core Azahar mediante parche reproducible.
- **Rollout:** same release

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.52.0)
- [x] Dependent documents updated (`compatibility.md`, README de RetroArch, índice de CRs)
- [x] Tests added/updated (TEST-0305/0306/0307/0308; TEST-0280 extendido)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged (en árbol de trabajo, sin commit)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Buffy (agent) | Abierta y aprobada el mismo día por chat |
| 0.2.0 | 2026-12-15 | Buffy (agent) | Aplicada: SPEC-006 1.52.0, compatibilidad 0.2.6, geometría 3DS, override de sensores, puente NFC y parche Azahar, manifiesto, `NfcDemandTest`; tests de plugin/servidor/Android pasan; prueba viva de RetroArch + Azahar registrada. Core Azahar parcheado compilado y cargado; su sondeo NFC detectó y borró el archivo puente creado a mano. Límites: no se observó el teléfono ni se probó un Amiibo físico; el montaje `LoadAmiibo` queda pendiente de comprobar con un juego que busque NFC |
