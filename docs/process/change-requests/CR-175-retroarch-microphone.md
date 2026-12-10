# Change Request (CR) — CR-175 — Twinpad

| | |
|---|---|
| ID | CR-175 |
| Title | Micrófono del teléfono en RetroArch y captura Android para cualquier Plugin con demanda |
| Type | `New behavior` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-09 |
| Decided | 2026-12-09 |
| Decided by | Owner (petición directa: «Añade soporte para el microfono») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-006`, `SPEC-005`, `server/integrations.json`, `docs/integrations/compatibility.md` |
| Sections | SPEC-006 §4 (`mic_chunk`/`mic_request`), §7 (host RetroArch), §11 (R17 nueva), §16; SPEC-005 §11 R7 |
| Current version → new version | `SPEC-006 1.41.0 → 1.42.0`; `SPEC-005 1.5.0 → 1.5.1` |

## 2. Requested change

**Current:**

```text
El micrófono del teléfono solo tiene ruta hacia Cemu (CR-035): `mic_request` lo
emite el HLE `mic` de Cemu y `mic_chunk` solo se reenvía al Plugin Cemu. Android
captura únicamente con `selectedGameId == "cemu"`. RetroArch declara
`microphone: not_implemented` y no admite `mic_request`/`mic_chunk`.
```

**Proposed:**

```text
El mismo wire de CR-035 sirve a cualquier Plugin que lo pida. En RetroArch, el
plugin expone `retro_microphone_interface_t` a los cores: `open_mic`/`close_mic`
y `set_mic_state` publican `mic_request on/off`, y `read_mic` entrega PCM s16le
mono de la cola alimentada por `mic_chunk`. La cola es drop-old de 1 s (32000
muestras a 32 kHz), se resamplea linealmente a la tasa que pida el core y solo
consume con la demanda vigente. Android captura con cualquier Plugin
seleccionado (no solo «cemu») y la misma demanda/interruptor de CR-090; el resto
del gate no cambia. El manifiesto del Servidor habilita `mic_chunk` y
`mic_request` para `retroarch` con `microphone: experimental` hasta la prueba
física. No hay mensajes, campos ni capabilities nuevas.
```

## 3. Motivation

El owner pidió soporte de micrófono y el adaptador de RetroArch ya publica la
Segunda pantalla y consume inputs, pero no expone la interfaz de micrófono de
libretro ni entiende `mic_chunk`. El wire, el Servidor y la captura Android ya
existen desde CR-035; el hueco es del adaptador y del gate Android, que sigue
atado a Cemu. Los cores de DS/3DS usan `RETRO_ENVIRONMENT_GET_MICROPHONE_INTERFACE`
para el micrófono del juego, así que la vía natural es esa interfaz y no un
mensaje nuevo.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-006 | No | Misma capacidad de Plugin SDK; sin campos nuevos | None |
| SPEC-005 | Yes | R7 decía «hacia Cemu»; el PCM del micrófono va al Plugin seleccionado | Update (1.5.1) |
| SPEC-006 | Yes | §4 describe el relay genérico, §7 añade RetroArch, R17 fija su comportamiento y §16 lista el test | Update (1.42.0) |
| Wire / Servidor | Yes | Manifiesto de `retroarch`: `microphone: experimental` y rutas `mic_chunk`/`mic_request` | Update JSON + test |
| Code | Yes | Plugin RetroArch (protocolo, cliente, API, host, `runloop.c`) y gate Android | Implemented |
| Tests | Yes | Host del plugin y gate Android | TEST-0285, TEST-0286 |

## 5. Options considered

1. **Interfaz libretro de micrófono alimentada por el wire existente (elegida).**
   Es la API que usan los cores y reutiliza `mic_request`/`mic_chunk` sin
   cambiar el contrato del Servidor.
2. Implementar un driver de micrófono de RetroArch — obliga a que el usuario
   seleccione el driver y duplica el resampling que ya hace RetroArch para sus
   drivers; el plugin no puede activarlo solo.
3. Do nothing — el micrófono del teléfono sigue siendo exclusivo de Cemu.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la interfaz de libretro es el punto de entrada correcto para
  los cores; el PCM del teléfono conserva el formato de CR-035 y el plugin
  resamplea a la tasa solicitada. El gate Android pasa de «cemu» a «Plugin
  seleccionado» para que la misma demanda funcione en cualquier host.
- **Rollout:** mismo release; sin migración. La compatibilidad de RetroArch
  queda en experimental hasta probar micrófono real en un core.
- **Corrección de implementación (2026-12-10):** `twinpad_host_init()` pasa a
  ejecutarse antes de `CMD_EVENT_CORE_INIT`. El core consulta
  `RETRO_ENVIRONMENT_GET_MICROPHONE_INTERFACE` desde `retro_set_environment()`
  durante la inicialización; con el plugin cargado después, la consulta recibía
  el driver nativo (o fallaba) y el micrófono del teléfono nunca llegaba al
  core. También se registra en el log si la interfaz se expone o por qué no.
- **Limitación del core (2026-12-10):** la interfaz solo la consume un core que
  llame a `GET_MICROPHONE_INTERFACE`. melonDS DS la implementa; DeSmuME y
  DeSmuME 2015 no leen un micrófono físico (solo ruido interno/aleatorio) y no
  la piden, así que no pueden recibir el PCM del teléfono por esta vía.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.42.0, SPEC-005 1.5.1)
- [x] Dependent documents updated (compatibilidad, índices)
- [x] Tests added/updated (TEST-0285, TEST-0286)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [ ] Code change merged

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-09 | Owner + Buffy (agente) | Abierto y aplicado: micrófono del teléfono en RetroArch por la interfaz de libretro y captura Android para cualquier Plugin seleccionado |
