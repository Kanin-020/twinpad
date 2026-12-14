# Capturas pendientes

Las capturas que faltan para los README y las guías. Nadie las ha tomado
todavía: están listadas aquí para que quien tenga el hardware las añada con estos
nombres exactos, y los README puedan enlazarlas sin tocar nada más.

## Cómo añadirlas

1. Guarda la imagen en esta carpeta con el nombre de la tabla.
2. Usa PNG, 1600 px de ancho como máximo.
3. Recorta o difumina los datos personales: correos, nombres de usuario, rutas
   con tu nombre e IPs.
4. Borra la fila de esta tabla cuando la captura exista.

## Lista

| Archivo | Qué debe mostrar | Dónde se usa |
|---|---|---|
| `qr-panel.png` | La página `http://127.0.0.1:8430` con el QR vigente y la cuenta atrás | `README.md`, `README.en.md`, guía de uso |
| `android-pairing.png` | La pantalla «Nueva conexión» de la app con la cámara abierta | Guía de uso |
| `android-screen.png` | Un juego en la segunda pantalla, con los controles táctiles visibles | `README.md`, `README.en.md`, guía de uso |
| `decky-panel.png` | El panel **Twinpad** en el menú de acceso rápido de la Steam Deck | `README.md`, `README.en.md`, guía de uso, README del plugin |
| `cemu-gamepad.png` | Cemu con el GamePad en el teléfono y el juego en la TV o el monitor | `README.md`, `README.en.md`, tabla de integraciones |
| `retroarch-layout.png` | RetroArch con el layout Twinpad y la segunda pantalla activa | `README.md`, `README.en.md`, tabla de integraciones |

## Cómo citarlas

En Markdown, desde la raíz del repo:

```markdown
![Panel con el QR de vinculación](docs/assets/screenshots/qr-panel.png)
```

Desde `docs/guides/`:

```markdown
![Panel con el QR de vinculación](../assets/screenshots/qr-panel.png)
```

Desde `integrations/decky-twinpad/`:

```markdown
![Panel de Decky](../../docs/assets/screenshots/decky-panel.png)
```
