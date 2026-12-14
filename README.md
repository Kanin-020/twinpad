# Twinpad

<p align="center">
  <b>Español</b> |
  <a href="README.en.md">English</a>
</p>

<p align="center">Segunda pantalla y gamepad para tu PC, sin drivers: el teléfono Android muestra lo que publica el juego y tus dedos mueven el juego.</p>

Twinpad conecta un PC con un celular Android por la red local. La vinculación se
hace escaneando un QR. El teléfono muestra la segunda pantalla del juego y
funciona como control: botones, sticks, toque, giroscopio, vibración, micrófono,
cámara y NFC, según lo que pida el juego.

> **Estado (v0.13.0).** El servidor, la app Android y el mando virtual DualSense
> funcionan de punta a punta en Linux x86_64. Las integraciones con juegos son
> experimentales: cada una vive en su repositorio y avanza a su ritmo.

## Capturas

Todavía no hay capturas en el repositorio. Los archivos que faltan, con el
nombre exacto que usan los README, están en
[`docs/assets/screenshots`](docs/assets/screenshots/README.md).

| Captura | Qué muestra |
|---|---|
| `qr-panel.png` | Página local del servidor con el QR de vinculación |
| `android-screen.png` | Segunda pantalla en el teléfono con los controles táctiles |
| `decky-panel.png` | Panel Twinpad en el menú de acceso rápido de Steam |
| `cemu-gamepad.png` | Cemu con el GamePad en el teléfono |
| `retroarch-layout.png` | RetroArch con el layout Twinpad |

Cuando existan, se muestran así:

```markdown
![Panel con el QR de vinculación](docs/assets/screenshots/qr-panel.png)
```

## Empieza rápido

1. Descarga `twinpad-server-<versión>-x86_64.AppImage` y el APK de Android desde
   la [última release](https://github.com/Kanin-020/twinpad/releases/latest).
2. Arranca el servidor en el PC: `chmod +x *.AppImage && ./twinpad-server-*.AppImage`.
3. Abre `http://127.0.0.1:8430` en el PC y escanea el QR con la app.

La guía paso a paso, con problemas frecuentes, está en
[la guía de uso](docs/guides/user-guide.md).

## Integraciones

Cada integración es un fork o un plugin de un programa de PC. El servidor no
captura ni genera medios: el Plugin del juego publica lo que quiere mostrar y
Twinpad lo lleva al teléfono.

| Integración | Repositorio | Qué aporta | Estado |
|---|---|---|---|
| Cemu | <https://github.com/Kanin-020/Cemu> | Segunda pantalla del GamePad, entradas, audio, micrófono, cámara, NFC y teclado | Experimental, probado en WII U |
| Dusklight | <https://github.com/Kanin-020/dusklight> | Pantalla dual en Android y entradas Twinpad | Experimental |
| RetroArch | <https://github.com/Kanin-020/RetroArch> | Segunda pantalla con layout Twinpad, táctil y micrófono | Experimental (DS y 3DS) |
| Eden Duo | <https://github.com/Kanin-020/eden-duo> | Multipad: un jugador por teléfono | Experimental, build completo pendiente |
| Decky | <https://github.com/Kanin-020/decky-twinpad> | Panel de Twinpad en el menú de Steam (Steam Deck) | 0.5.0, instalable |

Las capacidades de cada host, función por función, están en
[`docs/integrations/compatibility.md`](docs/integrations/compatibility.md).

## Qué hace Twinpad

Twinpad no hace mirroring del escritorio ni captura medios por su cuenta. Estas
son las capacidades del sistema:

| Función | Qué aporta | Transporte | Estado y límites |
|---|---|---|---|
| Segunda pantalla | Convierte el teléfono en la pantalla del juego con frames H.264 publicados por el Plugin (por ejemplo, el DRC de Cemu). | LAN | Implementado. Sin Plugin no hay imagen. |
| Toque en la Segunda pantalla | Convierte el toque sobre la imagen en `touch_x`/`touch_y` del GamePad. | LAN | Implementado. Se conserva la última coordenada al soltar. |
| Controles táctiles | Superficie con sticks, D-pad, botones y triggers que se comportan como un gamepad. | Bluetooth HID o LAN | Implementado. El editor de perfiles táctiles (REQ-008) sigue en Draft. |
| Mando físico del teléfono | Un gamepad conectado por USB/Bluetooth al Android se fusiona con los controles táctiles. | Bluetooth HID o LAN | Implementado. Los botones fuera de la Signature se ignoran. |
| Acelerómetro y giroscopio | Envía movimiento del teléfono como movimiento del GamePad o del DualSense virtual. | LAN / SDK | Implementado. No viaja por Bluetooth HID. |
| Vibración | Hace vibrar el teléfono con la vibración que pide el juego. | Bluetooth HID o LAN | Implementado. Sin vibrador, el mensaje se ignora. |
| Audio del juego | Reproduce en el teléfono el PCM que publica el Plugin. | LAN | Implementado. El audio de TV sigue sonando en la PC. |
| Micrófono | Usa el micrófono del teléfono cuando el juego lo pide. | LAN | Implementado para Cemu y RetroArch. |
| Cámara | Usa la cámara del teléfono como cámara del GamePad. | LAN | Implementado para Cemu. H.264 320×240 a 30 fps, solo bajo demanda. |
| NFC / Amiibo | Lee un Amiibo con el NFC del teléfono y el juego lo monta como tag virtual. | LAN | Implementado para Cemu, solo lectura. |
| Teclado | Muestra el teclado del juego en el IME del teléfono. | LAN | Implementado para Cemu. |
| Gamepad HID Bluetooth | El teléfono se presenta al PC como un gamepad HID estándar, sin drivers. | Bluetooth | Implementado. Solo inputs y vibración. |
| Mando virtual DualSense | El servidor crea un DualSense virtual por `/dev/uhid`. | LAN para inputs; USB para el sistema | Implementado solo en Linux con `/dev/uhid`. Al activarlo, el HID Bluetooth se suspende. |
| Vinculación | QR, código manual y descubrimiento mDNS del servidor. | LAN | Implementado. El QR caduca y se puede regenerar desde la página local o desde Decky. |

El detalle normativo está en [SPEC-004](docs/specs/SPEC-004-signature-hid.md),
[SPEC-005](docs/specs/SPEC-005-audio-stream.md) y
[SPEC-006](docs/specs/SPEC-006-plugin-sdk-detection.md).

## Para desarrolladores

- Requisitos: Rust ≥ 1.85, JDK 21, Android SDK 34/35. Para las integraciones, el
  toolchain de cada fork.
- Gates: `cargo fmt`, `cargo clippy`, `cargo test`; en Android `ktlintCheck`,
  `detekt` y `testDebugUnitTest`.
- El comportamiento vive en `docs/specs/`; no se implementa nada sin una SPEC
  `Approved`.

La guía completa, con la estructura del repo, cómo compilar cada pieza y cómo
añadir una integración, está en
[la guía para desarrolladores](docs/guides/developer-guide.md).

## Documentación

| Documento | Para qué |
|---|---|
| [`docs/README.md`](docs/README.md) | Mapa de la documentación y orden de lectura |
| [`docs/product/context.md`](docs/product/context.md) | Problema, alcance y glosario |
| [`docs/integrations/compatibility.md`](docs/integrations/compatibility.md) | Qué función soporta cada host |
| [`docs/testing/traceability.md`](docs/testing/traceability.md) | Qué prueba cubre qué SPEC |
| [`AGENTS.md`](AGENTS.md) | Reglas para agentes de IA que tocan el código |
