# Change Request (CR) — CR-199 — Twinpad

| | |
|---|---|
| ID | CR-199 |
| Title | El teclado abierto a mano sin demanda del juego escribe en la PC (teclado virtual `uinput`) |
| Type | `New behavior` |
| Status | `Approved` |
| Author | Owner + Buffy (agente) |
| Created | 2026-12-14 |
| Decided | 2026-12-14 |
| Decided by | Owner (pedido directo) |

## 1. Target

| Field | Value |
|---|---|
| Document(s) changed | `SPEC-006`, `SPEC-002` |
| Sections | `SPEC-006 §4` (fila `keyboard_input`), `SPEC-002 §5` (R27) |
| Current version → new version | `SPEC-006 1.48.0 → 1.49.0`, `SPEC-002 1.33.0 → 1.34.0` |

## 2. Requested change

**Current:** `keyboard_input` (SPEC-006 §4) solo llega al Plugin Cemu vivo
seleccionado. Cuando el teclado se abre **a mano** con el botón de la sesión
(CR-153/R27) y no hay `keyboard_request` vigente, el texto viaja al Plugin y se
aplica a un form del `swkbd` que no existe: no pasa nada.

**Proposed:**

```text
SPEC-006 §4, fila `keyboard_input`: ...; si la sesión no tiene ninguna demanda
`keyboard_request` vigente con `on:true` (teclado abierto a mano, CR-153) el
Servidor NO reenvía la línea al Plugin: escribe el texto en la PC con un
teclado virtual del sistema (`/dev/uinput`, distribución `us+altgr-intl`
medida en este PC), aplicando la diferencia contra lo ya tecleado, y traduce
`confirm` a Enter y `cancel` a Esc. Sin `/dev/uinput` accesible el texto se
descarta y la sesión sigue. El wire no cambia: los mensajes y sus campos son
los de CR-044.

SPEC-002 R27: con el teclado abierto a mano y sin demanda del juego, lo
tecleado se escribe en la PC (ventana con el foco) y «Aceptar» pulsa Enter y
«Cancelar» pulsa Esc, en vez del form del juego.
```

## 3. Motivation

Pedido del owner (2026-12-14): «el teclado cuando se abre manualmente sin
petición de juego debe funcionar como teclado de la pc». La apertura manual
(CR-153) no tenía destino cuando no había demanda.

## 4. Impact analysis

| Area | Effect |
|---|---|
| Wire | Sin cambios: `keyboard_input` `update`/`confirm`/`cancel` con el texto en base64url. |
| Servidor | Nuevo módulo FFI `pc_keyboard` (único `unsafe`: `ioctl` de `uinput`), y la rama `keyboard_input` del bucle de sesión elige Plugin o PC según la demanda vigente. |
| Android | Sin cambios. |
| Plugin | Sin cambios: con demanda sigue recibiendo lo mismo. |
| Límites | Solo `us+altgr-intl` (ASCII imprimible + á é í ó ú ñ ü con AltGr); un carácter sin tecla segura se omite y se avisa una vez. Sin portapapeles: pegar requiere `wl-clipboard`, que no está instalado. |

## 5. Decision

Aprobado por el owner en el pedido. `Applied`. La inyección de pulsaciones no
se verificó de punta a punta (exigiría escribir en la ventana con foco del
usuario); sí se verifica que el kernel crea el teclado virtual.
