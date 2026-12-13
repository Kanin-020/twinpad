# Change Request (CR) — CR-189 — Twinpad

| | |
|---|---|
| ID | CR-189 |
| Title | Cemu publica el frame del DRC al terminar su readback, no en la siguiente captura |
| Type | `Optimization` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Owner (chat: «el delay parece haberse reducido bastante, puedes revisar si se puede reducir más») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | DES-004 |
| Sections | DES-004 §1, §10, §Changelog |
| Current version → new version | DES-004 1.25.0 → 1.26.0 |

## 2. Requested change

**Current (al abrir el CR):**

```text
VulkanRenderer::CaptureTwinpadFrameAsync se ejecuta una vez por frame del DRC.
En cada llamada hace dos cosas en este orden:
  1. publica el slot de readback terminado MÁS NUEVO (píxeles -> RGBA -> SDK), y
  2. encola el copy GPU->CPU del frame que se acaba de renderizar.

El copy que encola el paso 2 no puede haber terminado en ese mismo instante, así
que su frame se publica en la llamada siguiente. Resultado: la imagen que llega al
teléfono es siempre la del frame anterior, con un retraso de un período de frame
del DRC (33 ms a 30 fps) añadido antes del encoder.
```

**Proposed / Applied (2026-12-12):**

```text
La publicación se separa del callback de captura:

- PublishTwinpadReadbackSlot(slot): un único camino de publicación (invalidación
  de memoria, métrica, copia a vector, formato, PublishGamePadFrame). Publica
  cada slot una sola vez y en orden de secuencia; un slot ya publicado (o más
  viejo) no se vuelve a enviar, así que el `fn` del wire sigue siendo
  estrictamente creciente.
- PublishCompletedTwinpadReadback(): busca el slot terminado más nuevo, llama al
  publicador y libera los slots ya terminados hasta esa secuencia.
- ProcessFinishedCommandBuffers() llama a PublishCompletedTwinpadReadback() en
  cuanto un command buffer termina (hook de fence). Es el mismo hilo que el
  callback de captura, así que no hay concurrencia nueva.
- CaptureTwinpadFrameAsync sigue llamándolo al principio (red de seguridad y
  liberación de slots) y al reutilizar un slot pendiente publica ese slot por el
  mismo camino.
```

Sin cambio de wire, de contrato ni de configuración: el frame se publica antes.

## 3. Motivation

Tras CR-188 el retraso del teléfono bajó. Queda un retraso que no depende del
teléfono: la fuente publica el frame del DRC un período completo después de
capturarlo. SPEC-003 §4.1 pide que la fuente publique cada AU «en cuanto
captura+encoder lo permiten»; esperar al siguiente callback de captura no lo
cumple.

El coste de la espera es el período del DRC (≈33 ms a 30 fps, ≈17 ms a 60 fps)
en el camino imagen PC→teléfono, antes de codificar y de la red.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 | no | La latencia objetivo (NFR-001) no cambia; la realizada baja | none |
| SPEC-003 | no | §4.1 ya pide publicar en cuanto se pueda; esto lo cumple mejor | none |
| ARCH | no | Mismas fronteras | none |
| DES-004 | yes | §1 y §10 documentan el hook de fence y la publicación única por secuencia | update (1.26.0) |
| TEST-075 | no | Sigue cubriendo la selección del slot terminado y el centinela del anillo | none |
| Code | yes | `VulkanRenderer.h`/`VulkanRenderer.cpp`: dos métodos nuevos y llamada en `ProcessFinishedCommandBuffers` | 2 archivos |
| Wire / SDK / Android | no | Mismo contrato de AU y mismos campos | none |

## 5. Options considered

1. **Hook de fence en `ProcessFinishedCommandBuffers`** — mismo hilo, sin esperas
   ni bloqueos nuevos; quita el período de espera completo.
2. Publicar esperando el fence en el callback de captura — añade una espera de
   GPU en el hilo de render y puede estrangular el frame rate.
3. No hacer nada — se mantiene el período de frame de retraso.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 no bloquea, no toca el wire y ataca el tramo más
  largo que queda del lado PC.
- **Rollout:** misma entrega; solo Cemu. La medición física (`[TwinpadPerf]`
  `readback_ready` / `frame_queued`) queda pendiente de sesión con juego.

## 7. Execution checklist

- [x] Target document(s) updated (version bumped, changelog entry references this CR ID)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (no new test: cambio de orden, cubierto por TEST-075/E2E)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: publicación del frame al terminar el readback (hook de fence) |
