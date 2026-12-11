# Change Request (CR) — CR-181 — Twinpad

| | |
|---|---|
| ID | CR-181 |
| Title | El SDK cubre lo que los adaptadores usaban de su copia y RetroArch, Dusklight y Eden Duo se migran a él |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner («Commit del sdk y luego migra todas las integraciones al SDK») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §11 (R18.1), §16 |
| Current version → new version | SPEC-006 `1.44.0 → 1.45.0` |

## 2. Requested change

**Current (R18, CR-180):** el SDK implementa anuncio, `game_frame`,
`input_report`, `video_config`, el encuadre y el `ipc_port`; cada adaptador
enlaza la librería y aporta solo sus enganches.

**Proposed:** añadir, sin tocar el wire ni el Servidor, la superficie que los
adaptadores todavía sacaban de su copia:

```text
**R18.1 (CR-181):** el contrato C cubre todo lo que los adaptadores usaban de su
copia, sin obligarles a repartir el wire:
  - Snapshot de `input_report` por jugador: `player`, `seq`, botones con nombre
    (`TWINPAD_BUTTON_*`), d-pad con neutro explícito (`TWINPAD_DPAD_NEUTRAL`),
    sticks, gatillos, táctil y, cuando el teléfono manda `motion`, `has_motion`
    con `motion_timestamp_us`, `accel[3]` y `gyro[3]` (SPEC-004 §4).
  - Micrófono (SPEC-005 R7): `set_mic_demand` publica `mic_request` con la
    demanda vigente al conectar y en cada cambio; `read_mic` entrega PCM s16 LE
    resampleado a la tasa pedida desde la cola drop-old de 1 s, y sin demanda no
    entrega muestras.
  - Telemetría del pipeline (`frames_sent`, publicados/codificados, bytes y
    duración del último encode) para el diagnóstico del adaptador.
  - La librería se compila posición-independiente: sirve en un ejecutable y en un
    plugin cargado con `dlopen()`.
```

Y migrar en este mismo CR los tres hosts ya cubiertos por la superficie:

| Host | Se borra | Se queda |
|---|---|---|
| Dusklight | `src/dusk/twinpad/{Core,Client,Video}` (~1.792 líneas) | `TwinpadHooks.cpp`, `Channels/{TwinpadPadMap,TwinpadTouch}` |
| RetroArch | `twinpad/src/{Core,Client,Video}` (~2.294 líneas) | `TwinpadModule.cpp`, `Channels/{TwinpadPad,TwinpadScreen}` |
| Eden Duo | `src/twinpad/{Core,Client,Video}` (~2.009 líneas) | `TwinpadHooks.{h,cpp}`, `Channels/{TwinpadPadMap,TwinpadTouch}` |

Cemu queda fuera de este CR: su adaptador usa la superficie ampliada del wire que
el SDK aún no tiene (canal media binario 8426, encoder por hardware, ABR y
métricas por etapa) y su migración necesita su propio CR (CR-182).

## 3. Motivation

1. **El SDK no cubría lo que los adaptadores usaban.** RetroArch leía el
   micrófono por libretro (CR-175), Eden usaba `motion` (CR-171), el táctil por
   `seq` (CR-170/CR-173) y su diagnóstico de fps; sin esas piezas la migración
   habría borrado funcionalidad. Ampliar el contrato C es lo que permite borrar
   las copias sin perder nada.
2. **Los tests de wire ya viven en el SDK.** TEST-0291 cubre anuncio, parseo
   estricto, encuadre, micrófono y frontera C (30 comprobaciones); mantener
   además las suites de cada fork duplicaba la verificación de lo mismo con
   distinta cobertura, como ya pasó antes de CR-180.
3. **Un plugin `dlopen` no podía enlazar la librería.** El primer intento de
   RetroArch falló en el enlace (`R_X86_64_32 … recompile with -fPIC`): el
   código de la librería debe ser posición-independiente para hosts que la meten
   en una `.so`.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 / REQ-006 | No | Mismo modelo B y mismo wire | None |
| SPEC-004 | No | `motion`, `seq`, `player` y táctil ya están definidos | None |
| SPEC-005 | No | La demanda y la cola del micrófono ya están definidas (R7) | None |
| SPEC-006 | Yes | Nueva R18.1 y filas de verificación | Update (1.45.0) |
| Wire / Servidor | No | Ni mensajes ni campos nuevos; el Servidor no cambia | None |
| Code | Yes | `client-sdk` (C ABI 1: `seq`, `motion`, botones con nombre, mic, telemetría, `POSITION_INDEPENDENT_CODE`) y tres submodules migrados | ~10,1k líneas borradas |
| Tests | Yes | TEST-0291 pasa a 30 comprobaciones; los tres tests de host se quedan solo con sus enganches | Update (sin TEST nuevos) |
| Data / migrations | No | Sin cambios de datos | None |

## 5. Options considered

1. **Ampliar el contrato C y migrar los tres hosts cubiertos (elegida).** Las
   copias desaparecen y cada host aporta solo lo que de verdad es suyo.
2. Migrar los hosts tal cual, sin ampliar el SDK: se pierden el micrófono de
   RetroArch, la inercia y el táctil por `seq` de Eden, y sus tests se quedan sin
   verificar el wire.
3. Dejar que cada host siga leyendo el socket por su cuenta «solo para lo
   extra»: vuelve a haber dos implementaciones del canal, que es el defecto que
   CR-180 corrige.
4. Migrar Cemu en este mismo CR: su adaptador usa el canal media binario, el
   encoder por hardware, ABR y métricas por etapa, que no están en el SDK;
   mezclarlo aquí oculta una pérdida de capacidad en un cambio de 10k líneas.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la superficie nueva es la que los hosts ya usaban (no inventa
  comportamiento) y permite borrar tres copias del wire verificándolo una vez.
- **Rollout:** `client-sdk` en este CR; Cemu en CR-182 con su propia decisión
  sobre media/HW/ABR.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.45.0, changelog con CR-181)
- [x] Dependent documents updated (ARCH/ADR-012 sin cambios: misma frontera C)
- [x] Tests added/updated (TEST-0291 a 30 comprobaciones; tests de host reducidos)
- [x] `testing/traceability.md` rows updated (incluida la tabla de historial de CR)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (`client-sdk` + submodules `integrations/{dusklight,retroarch,eden-duo}`)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: el SDK cubre snapshot completo, micrófono y telemetría; RetroArch, Dusklight y Eden Duo migrados y sin copia propia |
