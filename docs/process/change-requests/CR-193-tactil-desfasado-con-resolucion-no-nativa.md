# Change Request (CR) — CR-193 — Twinpad

| | |
|---|---|
| ID | CR-193 |
| Title | El táctil se desfasa con una resolución no nativa: el SDK no descuenta las barras del frame emitido |
| Type | `Defect fix` |
| Status | `Applied` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-12 |
| Decided | 2026-12-12 |
| Decided by | Owner (chat: «En retro arch cuando se usa otra resolución que no es la nativa el táctil está desfasado») |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | SPEC-004 |
| Sections | SPEC-004 §4 (`touch_x`, `touch_y`) |
| Current version → new version | 1.26.0 → 1.27.0 |

## 2. Requested change

**Current (al abrir el CR):**

```text
Con la resolución nativa el táctil cae donde se toca. Con 540p, 720p o 1080p
queda desfasado y el error crece hacia los bordes.

Cadena actual: la app normaliza el toque sobre el frame que recibe
(ProfileTouchController.updateDrcTouch, 0…65535) y lo envía en el
`input_report`. El adaptador lo aplica sobre la imagen de su juego: RetroArch
mapea 0…65535 al rectángulo del core dentro de su ventana
(twinpad_host_pointer). Con la resolución nativa el frame emitido es la propia
imagen del juego, así que ambos sistemas coinciden.

Desde CR-179 el SDK publica CONTENIDO + BARRAS: `video_config` fija el marco de
emisión y el contenido se encuadra centrado con su relación de aspecto. Con una
resolución no nativa y un contenido que no es 16:9 (un core de RetroArch con
4:3, 3:2…), el frame lleva barras. La app mide el toque sobre el frame completo,
barras incluidas, y el adaptador lo interpreta como si fuera la imagen del juego:
el punto se desplaza hacia el centro y el error es proporcional a la barra.
```

**Proposed / Applied (2026-12-12):**

```text
El SDK es quien añadió las barras, así que es quien las descuenta: al entregar
el snapshot de entrada (`twinpad_client_take_input`), `touch_x`/`touch_y` se
recalculan de la posición sobre el frame emitido a la posición sobre la región
de contenido del último frame (`H264Encoder::lastFit`). Sin barras el valor no
cambia, ni por redondeo. Un toque sobre una barra se pega al borde del
contenido: ahí el juego no tiene superficie.

El wire no cambia: el `input_report` sigue llevando la posición sobre la imagen
DRC que el teléfono está viendo (SPEC-004 §4), y un adaptador que prefiera la
coordenada cruda puede seguir leyéndola del reporte.
```

## 3. Motivation

El dueño reporta el desfase solo con resoluciones no nativas y solo en
RetroArch. Encaja: los otros hosts publican contenido 16:9 (panel DRC de Wii U,
TV de Eden Duo, panel de Dusklight), así que su contenido llena el marco 16:9 y
no hay barras que descontar; un core de RetroArch suele ser 4:3 o 3:2.

## 4. Impact analysis

| Artifact | Affected? | Impact | Action needed |
|---|---|---|---|
| REQ-003 / REQ-008 | no | Mismo comportamiento esperado: el toque cae donde se toca | none |
| SPEC-004 | yes | §4: el táctil se normaliza sobre la imagen DRC y el SDK lo devuelve al contenido antes de entregarlo | bump a 1.27.0 |
| SPEC-003 | no | El frame de emisión y las barras no cambian (CR-179) | none |
| SPEC-006 | no | El contrato del SDK ya dice «coordenadas normalizadas a la imagen publicada»; ahora se cumple también con barras | none |
| DES-003 | no | El pipeline de vídeo no cambia | none |
| Tests | yes | TEST-0297 en `client-sdk/test/client_sdk_test.cpp` | añadido |
| Wire | no | Mismo campo y mismo rango; cambia el valor que ve el adaptador | none |
| Adaptadores | no | Cemu, Eden Duo, Dusklight y RetroArch reciben ya la coordenada del contenido | none |

## 5. Options considered

1. **Descontar las barras en el SDK (elegida).** Un solo sitio, sirve a los
   cuatro adaptadores y deja el wire intacto.
2. Descontarlas en cada adaptador. Cuatro implementaciones del mismo cálculo y
   cada una tendría que aprender el encuadre de `video_config`.
3. Que la app no envíe toques sobre las barras. No sirve: la app no conoce el
   encuadre del host, y un toque en el borde de la imagen del juego quedaría
   bloqueado.

## 6. Decision

- **Outcome:** `Approved`
- **Rationale:** la opción 1 corrige el desfase en el componente que creó las
  barras y mantiene intactos el wire y los adaptadores.
- **Rollout:** misma entrega que CR-191/192. La prueba en el teléfono con un core
  4:3 a 720p queda pendiente: no hay dispositivo ni core en este entorno.

## 7. Execution checklist

- [x] Target document(s) updated (SPEC-004 1.27.0)
- [x] Dependent documents updated (from impact table)
- [x] Tests added/updated (TEST-0297)
- [x] `testing/traceability.md` rows updated (including CR history table)
- [x] Indexes (`_index.md`) updated
- [x] Code change merged (if any)

## Changelog

| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-12-12 | Owner + Buffy (agente) | Opened + applied: el SDK devuelve el táctil del frame emitido (con barras de CR-179) a la región del contenido; TEST-0297 |
