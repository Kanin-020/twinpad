# client-sdk — SDK de integración de Twinpad

Implementación **única** del canal Servidor↔Plugin (SPEC-006 §4/§7, CR-180,
ADR-012): wire NDJSON, socket, reconexión, H.264 y encuadre de la Segunda
pantalla con su relación de aspecto (SPEC-003 §4.1, CR-179).

Cada integración de `integrations/` enlaza esta librería y aporta solo sus
enganches: de dónde sale el frame, a dónde va el táctil y qué hace con el
input.

## Contrato

`include/twinpad_client.h` es la frontera (**C ABI 1**): structs planos, sin STL
y sin tipos del emulador.

| Función | Para qué |
|---|---|
| `twinpad_client_create` | identidad del host (`game_id`, `game_name`), `capabilities`, `input_consumption` y puerto IPC |
| `twinpad_client_start` / `stop` | hilo de red; la conexión viva es el anuncio (SPEC-006 §6) |
| `twinpad_client_connected` | hay Servidor conectado |
| `twinpad_client_publish_frame` | ofrece un cuadro RGBA del panel; la librería lo encuadra y lo codifica |
| `twinpad_client_take_input` | último snapshot del jugador, en la convención del wire |
| `twinpad_client_version` | versión legible |

## Compilar y probar

```bash
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build
./build/twinpad_client_test     # TEST-0291
```

Requiere `openh264` (pkg-config) y un compilador C++20. En Windows enlaza
además `ws2_32`, igual que el resto del producto.

## Qué NO es

- No aplica el input al juego: eso es el enganche del host (o el mando virtual
  del Servidor, cuando se unifique la ruta de input).
- No captura el frame: el host entrega RGBA ya leído de su emulador.
- No decide el layout de la Segunda pantalla: el host elige la región del cuadro.
