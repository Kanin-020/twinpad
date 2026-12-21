# Change Request (CR) — CR-182 — Twinpad

| | |
|---|---|
| ID | CR-182 |
| Title | El SDK cubre los canales de Cemu y Cemu se migra a él como adaptador fino |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner («Portar todo al SDK primero» y «Tienes que agregar esas capacidades al sdk») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §11 (R18.2), §12, §16 |
| Current version → new version | SPEC-006 `1.45.0 → 1.46.0` |

## 2. Requested change

**Current (R18/R18.1):** el SDK implementa el canal primario (8421): anuncio,
`game_frame` NDJSON, `input_report` con `player`/`seq`/inercia, `video_config`,
`mic_request`/`mic_chunk`, el encuadre y el encoder OpenH264. Cemu sigue con su
copia propia porque usa superficie que el SDK no ofrecía.

**Proposed:**

```text
**R18.2 (CR-182):** el SDK cubre también la superficie que solo usaba Cemu:
  - Canal media binario 8426 (CR-054): handshake `game_media_start` y tramas
    con header de 32 bytes little-endian (magic 0x5457, `gfn`, timestamp,
    `idr`, ancho, alto, longitud y formato 1 = H.264) seguidas de la access
    unit Annex B. Sin listener en 8426 el SDK emite `game_frame` NDJSON como
    antes; al caerse el canal vuelve solo a ese camino.
  - Canal de audio 8422 (SPEC-005 R4/R8): `game_audio_start` con
    `rate` 48000, `channels` 2 y `sample_fmt` `s16le`; `game_audio_chunk` con
    `seq`, `ts` y `data` base64url troceado a 16 KiB; `game_audio_stop` al
    cerrar. La cola es drop-old de 8 bloques y el bloque mono se intercala a
    estéreo.
  - Canal genérico de líneas: `send_line` para demandas que solo conoce el host
    (`camera_request`, `keyboard_request`, `mic_request`, `rumble`…) y
    `take_line` para las que el SDK no consume (`camera_frame`,
    `keyboard_input`, `amiibo_tag`, `video_stage_stats`, `mic_chunk`…), con
    cola acotada drop-old de 64 líneas.
  - `input_reset` (CR-106): reinicia la serie de `seq` por jugador para que la
    sesión de input nueva no se descarte.
  - Backend de encoder por hardware (VAAPI/NVENC/QSV/AMF/VideoToolbox) vía
    FFmpeg como primera opción y OpenH264 como fallback, con bitrate de
    `video_config`, y `set_hardware_encoder`/`hardware_encoder_active` en la
    frontera C. Es opcional en compilación (`TWINPAD_CLIENT_HARDWARE_ENCODER`):
    sin FFmpeg el SDK compila y codifica con OpenH264.
```

Y migrar Cemu en este CR al contrato C, conservando solo sus enganches.

## 3. Motivation

1. **Cemu era la última copia del wire.** Con los otros tres hosts ya en el SDK
   (CR-181), su copia de `Client`/`Core`/`Video` mantenía una segunda
   implementación del canal, del framing y del encoder: dos verdades que podían
   divergir en cada CR del protocolo.
2. **El coste de no portarlo era perder capacidad.** El canal media binario, el
   audio del juego, el encoder por hardware y el canal genérico de líneas no
   estaban en el SDK; migrar sin ellos habría borrado funcionalidad de Cemu.
3. **El SDK ya es la única puerta de los tests de wire.** TEST-0291 puede
   cubrir framing media, líneas de audio y `input_reset` una vez, en lugar de
   comprobarlos otra vez dentro del adaptador.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 / REQ-006 | No | Mismo modelo B, mismo wire y mismos mensajes | None |
| SPEC-003 | No | `game_frame` y H.264 ya definidos (fallback intacto) | None |
| SPEC-005 | No | `game_audio_*` ya definidos (R4/R8) | None |
| SPEC-006 | Yes | Nueva R18.2 y filas de verificación | Update (1.46.0) |
| Wire / Servidor | No | El Servidor ya habla media 8426, audio 8422 y `input_reset`; el SDK se alinea con él | None |
| Code | Yes | `client-sdk` (canales, líneas, `input_reset`, encoder HW, option CMake) y `integrations/cemu` como adaptador fino | Adaptador Cemu recortado |
| Tests | Yes | TEST-0291 pasa a 53 comprobaciones; TEST-0271/0272/0273 de Cemu se quedan en sus enganches | Update (sin TEST nuevos) |
| Data / migrations | No | Sin cambios de datos | None |

## 5. Options considered

1. **Portar todo al SDK y después migrar Cemu (elegida).** Una sola
   implementación del wire y de los canales extra; Cemu se queda con su mapeo,
   su conversión YUV, su cámara y sus métricas por etapa.
2. Migrar Cemu sin portar media/audio/HW: se pierde el canal binario, el audio
   del juego y la codificación por hardware.
3. Dejar que Cemu siga leyendo los canales extra por su cuenta: vuelve a haber
   dos implementaciones, que es el defecto que CR-180 corrige.
4. Reescribir el encoder HW en el SDK en vez de portar su unidad de
   compilación: mismo resultado con más riesgo de divergencia en los perfiles.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** la superficie nueva es exactamente la que Cemu ya usaba; el
  wire no cambia y el Servidor no se toca.
- **Rollout:** `client-sdk` primero en este CR; después el adaptador Cemu sobre
  la frontera C.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-006 1.46.0, changelog con CR-182)
- [x] Dependent documents updated (§12 con el contrato del SDK ampliado)
- [x] Tests added/updated (TEST-0291 a 53 comprobaciones)
- [x] `testing/traceability.md` rows updated
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (`client-sdk` + `integrations/cemu`): el SDK expone `request_keyframe` y Cemu enlaza `twinpad-client` desde `src/Cafe/CMakeLists.txt` (`add_subdirectory` del SDK, sin tests del SDK en el build de Cemu) con `TwinpadClient` como fachada fina; se borran `Client/{Connect,Pipeline,Encoder,InputLoop}.cpp`, `Core/TwinpadTransport.*` y `Video/TwinpadH264.*`, y el codec base64url queda en `Core/TwinpadBase64.*`; `Cemu_release` compila y enlaza

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-10 | Owner + Buffy (agente) | Abierto y aplicado: el SDK cubre media 8426, audio 8422, líneas del host, `input_reset` y encoder por hardware; Cemu migra a la frontera C |
