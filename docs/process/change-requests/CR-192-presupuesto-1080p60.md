# Change Request (CR) — CR-192 — Twinpad

| | |
|---|---|
| ID | CR-192 |
| Title | 1080p sin margen: rate-control a 60 fps, conversión de una pasada y decoder que drena su salida |
| Type | `Optimization` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Owner (chat: «también en 1080 no llega a los 60 fps estables revisa que pasa, debería haber suficiente presupuesto para permitirlo sin problemas») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | DES-003 (receptor), SPEC-003 (§4.3, mismo bump que CR-191) |
| Sections | DES-003 §7, §10; SPEC-003 §4.3 |
| Current version → new version | DES-003 0.5.0 → 0.6.0 |

## 2. Requested change

**Current (al abrir el CR):**

```text
1. SDK (`TwinpadH264.cpp`): el encoder se crea con `fMaxFrameRate = 30` y
   `layer.fFrameRate = 30` (y la ruta hardware con `time_base = 1/30`). Es el
   presupuesto de rate-control: con 60 frames por segundo reales, cada frame
   recibe la mitad de bits que el encoder cree tener y el VUI declara 30 fps.
   SPEC-003 §4.3 (CR-029) dice que ninguna capa fija el ritmo por un fps
   objetivo, así que el valor es además una desviación del contrato.

2. SDK (`TwinpadH264.cpp`): cada frame se prepara en tres recorridos completos:
   escalado nearest a un RGBA intermedio del tamaño del marco, conversión a I420
   y, en la ruta hardware NV12, reordenación del croma. Medido a 1080p en este
   equipo (16 núcleos, encoder VAAPI activo): 16,0 ms por frame, de un
   presupuesto de 16,6 ms a 60 fps. El bitrate no es el límite: el presupuesto de
   CPU del propio encoder tampoco deja margen, así que cualquier tirón cae por
   debajo de 60.

3. Android (`H264SurfaceDecoder.feedBacklog`): la salida del codec solo se drena
   después de encolar una AU con éxito. El codec no libera buffers de entrada
   mientras retiene salidas ya decodificadas, así que a 1080p (decode más lento
   que la llegada) la cola podía llegar a 8 AU y disparar
   `resetForDiscontinuity()`: flush + espera de IDR, que es un microcorte visible.
```

**Proposed / Applied (2026-12-12):**

```text
1. `kFrameRate` pasa a 60: presupuesto de rate-control para contenido de hasta
   60 fps, sin imponer tope (el encoder emite cada frame que recibe, CR-029
   intacto). `kIntraPeriod = 60` queda como 1 s a 60 fps.

2. Nueva conversión de una pasada (`Video/TwinpadConvert.h`): RGBA del readback
   → I420 o NV12 directamente en el tamaño del marco, con el encuadre de CR-179
   aplicado al vuelo y repartida por bandas de filas (hasta 4 hilos). Desaparece
   el RGBA intermedio y la reordenación de croma. Medido en el mismo equipo:
   1080p 16,0 → 10,0 ms con VAAPI (62 → 100 fps) y 14,5 → 8,2 ms con OpenH264
   (69 → 122 fps); 720p 7,6 → 4,7 ms; nativo 854×480 3,7 → 2,6 ms.

3. El decoder Android drena la salida al principio de `feedBacklog`, antes de
   pedir buffer de entrada, así que la cola no se llena por falta de drenaje y
   el reset por desbordamiento queda como fallback real de stall.
```

## 3. Motivation

El owner ve que el stream no mantiene 60 fps a 1080p y recuerda que el bitrate
configurado (20 Mbps) deja presupuesto de sobra. La medición confirma que el
límite es el tiempo por frame del host: el rate-control a 30 fps y los tres
recorridos de conversión consumían casi todo el hueco de 16,6 ms.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-004 / NFR-001 | no | Misma latencia objetivo; más margen para cumplirla | none |
| SPEC-003 | yes | §4.3 solo aclara el `ts_capture_us` de CR-191; el ritmo sigue sin fijarse | bump a 1.24.0 (CR-191) |
| SPEC-006 | no | Sin cambios de anuncio ni de SDK | none |
| ARCH / ADR-012 | no | La conversión añade hilos de corta vida en el hilo de red; la frontera no cambia | none |
| DES-003 | yes | §7/§10: el decoder drena su salida antes de pedir entrada | bump a 0.6.0 |
| DES-004 | no | El adaptador Cemu no cambia: llama al mismo `H264Encoder` | none |
| Tests | yes | TEST-0296 (conversión I420/NV12 contra la ruta de referencia) | añadido |
| Wire | no | Los valores de color son los mismos; el frame sigue midiendo `w`×`h` | none |

## 5. Options considered

1. **Rate-control a 60 fps + conversión de una pasada + drenaje previo en el
   decoder (elegida).** Tres cambios acotados, medidos en banco, sin tocar el
   wire ni el reparto de hilos.
2. Subir el bitrate. No aplica: el bitrate no era el límite (20 Mbps de 30.000
   posibles) y el problema es tiempo de CPU/GPU por frame.
3. Codificar en un hilo aparte para solapar conversión y encode. Añade un frame
   de latencia y complica el ciclo de vida del encoder; no hace falta con el
   margen recuperado.
4. Más slices en OpenH264. Medido: 8 slices a 1080p no mejora los 4 actuales.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 recupera ~40 % del tiempo por frame a 1080p y quita
  una desviación del contrato (fps fijo) sin añadir hilos persistentes.
- **Rollout:** misma entrega que CR-191. La comprobación en juego y en el
  teléfono (fps presentados a 540p/720p/1080p) queda pendiente: no hay
  dispositivo, ROM ni arranque de emulador en este entorno. Los números de arriba
  son del banco del SDK en este equipo, no del equipo del owner.

## 7. Execution checklist

- [x] Target document(s) updated (DES-003 0.6.0)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST-0296)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: rate-control a 60 fps, conversión RGBA→I420/NV12 de una pasada con el encuadre al vuelo y drenaje previo del decoder; TEST-0296 |
