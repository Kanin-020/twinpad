# Guía de uso de Twinpad

<p align="center">
  <b>Español</b> |
  <a href="user-guide.en.md">English</a>
</p>

Esta guía es para jugar, no para programar. Explica cómo instalar Twinpad y cómo
usarlo en diez minutos.

## 1. Qué necesitas

- Un PC con **Linux** (x86_64).
- Un **teléfono Android 12 o más nuevo**.
- El PC y el teléfono en la **misma red WiFi**.
- Un juego o emulador con soporte de Twinpad (mira la tabla del final).

## 2. Descarga las piezas

Cada pieza se descarga de su propio repositorio:

| Pieza | Dónde | Qué archivo |
|---|---|---|
| Servidor del PC | <https://github.com/Kanin-020/twinpad/releases/latest> | `twinpad-server-<versión>-x86_64.AppImage` |
| App del teléfono | <https://github.com/Kanin-020/twinpad/releases/latest> | `twinpad-android-<versión>-debug-signed.apk` |
| Juego con soporte | La tabla del final de esta guía | El paquete de ese proyecto |

## 3. Arranca el servidor

En el PC, abre una terminal donde descargaste el AppImage:

```bash
chmod +x twinpad-server-*.AppImage
./twinpad-server-*.AppImage
```

El servidor queda encendido y abre su página de gestión solo en tu equipo:
<http://127.0.0.1:8430>. Esa página no se ve desde el teléfono ni desde otros
equipos; es normal.

Si vuelves a abrir el AppImage con el servidor ya encendido, no se abre un
segundo; solo verás la página.

## 4. Vincula el teléfono

1. Instala el APK en el teléfono. Puedes abrirlo desde el explorador de archivos
   (tendrás que permitir «instalar apps desconocidas» para ese explorador).
2. Abre la app de Twinpad.
3. En el PC, entra en <http://127.0.0.1:8430>. Ahí está el **QR de vinculación**.
4. En la app, toca **Nueva conexión** y apunta la cámara al QR.

La vinculación se guarda. La próxima vez, el equipo aparece en **Conexiones** y
te reconectas sin escanear nada.

El QR caduca. Si sale un QR nuevo, escanea el nuevo o pulsa **Regenerar QR** en la
página y vuelve a escanear.

## 5. Juega

1. Deja el servidor encendido.
2. Abre el juego con soporte de Twinpad.
3. Cuando el juego pide la segunda pantalla, el teléfono la muestra.
4. Los controles del teléfono mueven el juego.

## 6. Controles

- **Toque en la imagen:** se envía al juego como toque de la pantalla del GamePad.
- **Controles en pantalla:** sticks, D-pad, botones y gatillos.
- **Mando conectado al teléfono:** se suma a los controles en pantalla.
- **Vibración:** el teléfono vibra cuando el juego pide vibración.
- **Micrófono, cámara y NFC:** solo se encienden cuando el juego los pide.

## 7. En Steam Deck

1. Instala [Decky Loader](https://github.com/SteamDeckHomebrew/decky-loader).
2. Descarga el plugin de <https://github.com/Kanin-020/decky-twinpad/releases/latest>
   y sigue las instrucciones de ese repositorio.
3. Recarga Decky en **Ajustes → Decky → Recargar**.
4. Abre el menú de acceso rápido de Steam: ahí está el panel **Twinpad**, con el
   QR, el estado y los botones de arrancar y detener el servidor.

El servidor tiene que correr en la propia Steam Deck. El autoarranque funciona en
el modo escritorio; en modo juego, arranca el servidor desde el panel.

## 8. Si algo no funciona

| Qué ves | Qué probar |
|---|---|
| La app no conecta | Revisa que el PC y el teléfono estén en la misma WiFi y que el servidor siga encendido. |
| El QR no aparece | Abre <http://127.0.0.1:8430> en el PC; si no abre, el servidor no está corriendo. |
| El QR caducó | Pulsa **Regenerar QR** en la página y escanea el nuevo. |
| El teléfono conecta pero no hay imagen | El juego no está publicando la segunda pantalla, o no es un juego con soporte. |
| No hay sonido en el teléfono | Sube el volumen del teléfono; el audio del juego sigue sonando en el PC. |
| No hay vibración | El teléfono no tiene vibrador, o el juego no la pide. |
| El mando virtual no aparece en Steam | Solo funciona en Linux y necesita `/dev/uhid`. |
| Nada conecta después de cambiar de red | El servidor se anuncia en la red por mDNS; si tu red lo bloquea, vincúlate otra vez con el QR. |

## 9. Detener y desinstalar

- Para **detener el servidor**, usa **Detener servidor** en la página local o
  cierra el proceso.
- Para **quitar la vinculación**, borra el equipo en la lista **Conexiones** de la
  app.
- Para **desinstalar**, borra el AppImage del PC y desinstala la app del teléfono.

## Juegos con soporte

| Juego o emulador | Repositorio | Estado |
|---|---|---|
| Cemu | <https://github.com/Kanin-020/Cemu> | Experimental, probado en Wii U |
| Dusklight | <https://github.com/Kanin-020/dusklight> | Experimental |
| RetroArch | <https://github.com/Kanin-020/RetroArch> | Experimental (DS y 3DS) |
| Eden Duo | <https://github.com/Kanin-020/eden-duo> | Experimental, build completo pendiente |

Twinpad no funciona con juegos sin integración: el juego tiene que publicar la
segunda pantalla.
