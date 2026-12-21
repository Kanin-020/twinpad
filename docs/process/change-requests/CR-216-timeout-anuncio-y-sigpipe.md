# Change Request (CR) — CR-216 — Twinpad

| | |
|---|---|
| ID | CR-216 |
| Title | Servidor y SDK: limpiar el timeout del anuncio y evitar SIGPIPE al cerrar el peer |
| Type | `Correction` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-15 |
| Decided | 2026-12-15 |
| Decided by | Owner (chat: «Haz las correcciones», tras el diagnóstico en vivo) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | Sin cambio normativo (`docs/testing/traceability.md`; `docs/integrations/compatibility.md` no cambia) |
| Sections | — |
| Current version → new version | — |

## 2. Requested change

**Current:**

```text
El servidor deja `read_timeout(Some(10 s))` fijado en el socket primario
después de leer `game_announce`. Un Plugin que no vuelve a escribir por ese
canal (RetroArch) agota el timeout, se le retira el registro y el teléfono
corta el vídeo y reconecta cada ~10 s.

`Socket::send` del SDK llama a `send(..., 0)`: si el peer cerró, el proceso
del juego recibe SIGPIPE y termina con código 141.
```

**Proposed / Applied:**

```text
`read_line_with_timeout` limpia el timeout (`set_read_timeout(None)`) al
terminar la lectura del anuncio; el resto de la conexión viva queda sin
deadline.

`Socket::send` usa `MSG_NOSIGNAL` en POSIX y `SO_NOSIGPIPE` cuando la
plataforma lo define; un peer cerrado devuelve error de envío sin matar al
juego.
```

## 3. Motivation

Diagnóstico en vivo con RetroArch y el teléfono: el ciclo `game_announce` →
10,1 s → desregistro → `applyCameraDemand(null)` → `MediaCodec STOPPING` →
nuevo `MediaCodec STARTED` se repetía cada ~10 s. En régimen el stream iba a
~50–57 fps con `Drop:0`, así que el corte lo causaba el timeout residual del
servidor, no el encoder ni la red. En la misma prueba RetroArch terminó con
`exitCode:141` (SIGPIPE) al cerrar el peer.

El contrato (SPEC-006 R2/§9) exige liveness por anuncio vivo y no autoriza
dejar un timeout de lectura en la conexión primaria viva; el fallo estaba en
la implementación.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ / SPEC / DES | no | El comportamiento ya está exigido por SPEC-006 R2/§9 | none |
| Tests | yes | TEST-0316 (timeout limpio) y TEST-0317 (sin SIGPIPE) | added |
| Code | yes | `server/src/games.rs`, `client-sdk/src/twinpad/sdk/Core/TwinpadSocket.cpp` | applied |
| Data / migrations | no | Sin datos | none |
| Integrations / contracts | no | El wire no cambia; RetroArch y el resto de hosts dejan de sufrir el corte y el SIGPIPE | none |

## 5. Options considered

1. **Limpiar el timeout tras el anuncio y usar `MSG_NOSIGNAL`/`SO_NOSIGPIPE` (elegida).** Corrige la causa sin cambiar el protocolo ni añadir mensajes de keep-alive.
2. Añadir un heartbeat periódico del Plugin por el canal primario — inventa tráfico y no arregla el timeout residual ni el SIGPIPE.

## 6. Decision

- **Outcome:** `Approved` / `Applied`
- **Rationale:** pedido directo del owner tras el diagnóstico en vivo; ambos fallos son defectos de implementación frente a SPEC-006.
- **Rollout:** misma release; hay que reiniciar el Servidor y reconstruir el plugin/juego para cargar el SDK corregido.

## 7. Execution checklist

- [x] Target document(s) updated (no aplica: sin cambio normativo)
- [x] Dependent documents updated (`docs/testing/traceability.md`)
- [x] Tests added/updated (TEST-0316, TEST-0317)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change applied en árbol de trabajo (sin commit)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-15 | Owner + Buffy (agente) | Opened + applied: timeout del anuncio y SIGPIPE del SDK |
