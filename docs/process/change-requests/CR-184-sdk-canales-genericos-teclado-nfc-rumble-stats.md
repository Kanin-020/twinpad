# Change Request (CR) — CR-184 — Twinpad

| | |
|---|---|
| ID | CR-184 |
| Title | El SDK cubre el teclado, el NFC, el rumble y `video_stage_stats` |
| Type | `Scope change` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-10 |
| Decided | 2026-12-10 |
| Decided by | Owner («Abre CR-184 y sube al SDK los canales genéricos de teclado, amiibo, video_stage_stats y rumble» y «Cambia amiibo por nfc, amiibo es algo específico, tiene que ser un canal de datos general») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-006 |
| Sections | §11 (R18.3), §12, §16 |
| Current version → new version | SPEC-006 `1.47.0 → 1.48.0` |

## 2. Requested change

**Current (R18.2):** el SDK expone un canal genérico de líneas (`send_line` /
`take_line`) y Cemu conserva en su adaptador el parseo y la serialización de
cuatro mensajes del wire que no son específicos de Cemu:

- `keyboard_request` / `keyboard_input` (CR-044): `TwinpadKeyboardChannel`
  convierte el form UTF-16 a UTF-8, lo codifica en base64url, valida las
  transiciones y las encola (cap 8).
- `amiibo_tag` (CR-126): `ParseTag` valida UID y volcado NTAG215 y el adaptador
  los proyecta sobre `nn::nfp`.
- `rumble` (CR-033): `TwinpadClient::PublishRumble` arma la línea y la codifica.
- `video_stage_stats` (SPEC-002 R26): `TwinpadVideoMetrics::BuildStatsLine`
  serializa la geometría y los fragmentos JSON del HUD.

Esto obliga a cada host futuro a reimplementar el mismo contrato de mensajes.

**Proposed:** el SDK valida y serializa esos cuatro canales, y cada plugin se
queda solo con la adaptación a su API:

```text
**R18.3 (CR-184):** el SDK cubre los canales genéricos de dispositivo:
- `set_keyboard_demand(on, text_utf8, len, max_length)` publica
  `keyboard_request` (texto completo en base64url UTF-8, `max_length` 1…4096) y
  lo reenvía al reconectar; `take_keyboard` entrega las transiciones
  `keyboard_input` ya validadas (acción conocida, texto solo con `update`,
  ≤ 2048 B y UTF-8 válido) en una FIFO de 8 (drop-old).
- `take_nfc` entrega la lectura NFC validada del mensaje `amiibo_tag` (UID de 14
  hex minúscula y volcado de 540 B) como dato crudo: `present`, `uid` y los
  primeros 532 B. El nombre del canal en el SDK es **NFC**, no Amiibo: el
  mensaje del wire conserva `amiibo_tag` para no tocar Android ni el Servidor.
- `publish_rumble(pattern, length)` serializa `rumble` con 0…120 B.
- `build_stats_line(...)` serializa `video_stage_stats` con la geometría y los
  fragmentos `stages`/`events` que aporta el host.
`take_line` deja de devolver `keyboard_input` y `amiibo_tag` (los consume el
SDK). El wire no cambia.
```

Además, `twinpad_client_build_keyboard_request_line` queda en la ABI para que
los hosts y los tests usen el mismo serializador que la demanda viva.

## 3. Motivation

- Un solo contrato por mensaje: si el teclado o el NFC cambian, se cambian en
  la librería y todos los adaptadores los heredan.
- Los adaptadores se quedan con lo que de verdad es suyo: convertir a su API
  (UTF-16 del `swkbd`, `nn::nfp`, motores hápticos, métricas del HUD).
- El SDK ya consume internamente `mic_chunk`; dejar `keyboard_input` y
  `amiibo_tag` en el canal genérico obligaba a cada host a repetir su parseo
  estricto y sus colas.

## 4. Impact analysis

- `client-sdk`: nuevos parsers/builders en `Core/TwinpadProtocol`; estado,
  colas y publicadores en `Client/TwinpadClient`; 9 funciones/tipos en
  `include/twinpad_client.h`; comprobaciones nuevas en `client_sdk_test`.
- `integrations/cemu`: se borra `Channels/TwinpadKeyboardChannel`; el teclado,
  el NFC, el rumble y la línea de estadísticas pasan a la ABI; el adaptador
  conserva sus colchones y su montaje `nn::nfp`.
- Wire y Servidor: sin cambios (`amiibo_tag` sigue llamándose así en el wire).
- Android: sin cambios.

## 5. Options considered

1. Dejar los cuatro canales en Cemu y documentarlos como «de Cemu»: mantiene el
   problema para el siguiente host y duplica validación.
2. Moverlos al SDK sin renombrar: el SDK quedaría con vocabulario de Nintendo
   (Amiibo) para un dato que es NFC genérico.
3. Moverlos al SDK con el canal llamado `nfc` y el mensaje del wire intacto
   (**elegida**).

## 6. Decision

Opción 3.

## 7. Execution checklist

- [x] SPEC-006 1.48.0: R18.3, §12 y §16.
- [x] `client-sdk`: parsers, colas, ABI y tests (77 comprobaciones).
- [x] `integrations/cemu`: migración y borrado del canal de teclado.
- [x] Traceability: TEST-0291, TEST-0110 y TEST-0223 actualizados.

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 1.0 | 2026-12-10 | Owner + Buffy (agente) | CR creada y aplicada |
