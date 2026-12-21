# Specifications Index — Twinpad

> Registry of all specifications. Content of each SPEC lives in its own file.

## Next free IDs

| Type | Next |
|---|---|
| SPEC | SPEC-014 |

> 💡 Reserve here when creating a Draft. Numbers are never reused.

## Candidate SPECs (from the interview definition, not yet drafted)

> 💡 These are suggested decompositions of REQ-001..008; reserve the ID when the Draft file is created.

| Candidate | Implements | Notes |
|---|---|---|
| Instalación y autoarranque del servidor PC | REQ-001 | Servicio/startup, indicador de estado |
| Generación y validez del QR de vinculación | REQ-002 | Contenido del QR, expiración |
| Handshake de sesión autenticada | REQ-002, NFR-004 | Challenge mutuo post-escaneo |
| Registro HID del celular como gamepad | REQ-003 | Aparición en el panel de controles del SO |
| Signature HID: mapeo de inputs (2 sticks, 10–12 botones, triggers, gyro) | REQ-003 | CTX-C5 |
| Feedback de vibración (rumble) hacia el celular | REQ-003 | PC → celular |
| Pipeline de captura y envío de framebuffers | REQ-004, REQ-005 | Captura en PC → transporte |
| Renderizado de la Segunda pantalla en Android | REQ-004 | Render + orientación |
| Transmisión y reproducción de audio | REQ-005 | Códec, sincronía A/V |
| Recuperación de streams tras corte de red | REQ-005 | Reanudación sin re-pairing |
| Detección de juego con SDK integrado | REQ-006 | Anuncio del juego al servidor |
| API del SDK Twinpad | REQ-006 | Contrato público del SDK |
| Formato y validación de Config externa | REQ-007 | JSON/DSL, carga y errores |
| Editor de superficie táctil | REQ-008 | Agregar/mover/asignar controles |
| Perfiles de configuración por juego | REQ-008 | Guardado y auto-carga |

## Active specifications

| ID | Title | Implements | Status | Realized by | Verified by | File |
|---|---|---|---|---|---|---|
| SPEC-001 | Pairing por QR y Handshake de sesión autenticada | REQ-002 | `Approved` | DES-001 | TEST-001..009 (5 en código `core/`), TEST-0226, TEST-0227 | [SPEC-001-pairing-session.md](SPEC-001-pairing-session.md) |
| SPEC-002 | App Android: escaneo del QR y pantalla de Pairing | REQ-002; selección de Plugin (CR-010); monitor de orientación (CR-016/CR-018) | `Approved` | DES-002 | TEST-010..014, TEST-053, TEST-055, TEST-078 | [SPEC-002-android-pairing-ui.md](SPEC-002-android-pairing-ui.md) |
| SPEC-003 | Stream de video de la Segunda pantalla (H.264/AVC; canal media UDP preferente CR-062; recuperación de IDR CR-225) | REQ-004, REQ-005 (video) | `Approved` | DES-003, DES-004 (Draft) | TEST-051, TEST-054, TEST-071..074, TEST-0138..0140, TEST-0335 | [SPEC-003-video-stream.md](SPEC-003-video-stream.md) |
| SPEC-004 | Signature HID y flujo de inputs del Gamepad | REQ-003 (muestras inerciales y fusión VPAD AndroidDSU CR-021; monitor externo CR-017/CR-018) | `Approved` | DES-002/004 (Draft) | TEST-018, TEST-019, TEST-052, TEST-059/060, TEST-078/079, TEST-083/084, TEST-0227 | [SPEC-004-signature-hid.md](SPEC-004-signature-hid.md) |
| SPEC-005 | Transmisión y reproducción de audio | REQ-005 | `Approved` | DES-004 (Draft) | TEST-020, TEST-051 | [SPEC-005-audio-stream.md](SPEC-005-audio-stream.md) |
| SPEC-006 | Detección/selección de Plugin y SDK Twinpad (build Windows del SDK/adaptadores CR-223; métricas Windows CR-224/CR-225) | REQ-006 (monitor Cemu externo CR-017) | `Approved` | DES-004 (Draft) | TEST-021, TEST-044, TEST-046, TEST-047, TEST-051..055, TEST-079, TEST-0226, TEST-0227, TEST-0334 | [SPEC-006-plugin-sdk-detection.md](SPEC-006-plugin-sdk-detection.md) |
| SPEC-007 | Config externa para juegos no integrados | REQ-007 | `Draft` | `-` | TEST-022 | [SPEC-007-external-config.md](SPEC-007-external-config.md) |
| SPEC-008 | Superficie de controles táctiles configurables | REQ-008 | `Draft` | `-` | TEST-023 | [SPEC-008-touch-controls.md](SPEC-008-touch-controls.md) |
| SPEC-009 | Descubrimiento mDNS/DNS-SD del Servidor PC (CR-057) | REQ-002 AC-4 | `Approved` | DES-001, DES-002 | TEST-0130, TEST-0133, TEST-0134 | [SPEC-009-mdns-discovery.md](SPEC-009-mdns-discovery.md) |
| SPEC-010 | Interfaz local de gestión del Servidor PC (tray Linux/Windows + página loopback, CR-061/CR-073/CR-220/CR-221/CR-224/CR-225/CR-226/CR-227/CR-228/CR-229/CR-230) | REQ-001 | `Approved` | DES-005 | TEST-0135, TEST-0136, TEST-0137, TEST-0141, TEST-0142, TEST-0146, TEST-0323, TEST-0326, TEST-0327, TEST-0328, TEST-0331, TEST-0332, TEST-0333, TEST-0334, TEST-0336, TEST-0337 | [SPEC-010-server-local-ui.md](SPEC-010-server-local-ui.md) |
| SPEC-011 | Reconocimiento y ajuste de controles físicos con perfil por mando (distinto del editor táctil de SPEC-008) | REQ-003 | `Approved` | `-` | TEST-0209, TEST-0210, TEST-0211, TEST-0212 | [SPEC-011-physical-gamepad-mapping.md](SPEC-011-physical-gamepad-mapping.md) |
| SPEC-012 | Canal de sesión Bluetooth clásico (control e inputs; CR-145, medios retirados por CR-146) | REQ-002, REQ-003 (transporte) | `Approved` | DES-002 | TEST-0241, TEST-0247, TEST-0248, TEST-0254 | [SPEC-012-bt-session-channel.md](SPEC-012-bt-session-channel.md) |
| SPEC-013 | Vídeo de la Segunda pantalla por el canal Bluetooth (capacidad conservada; perfil y cadencia por medir, CR-151) | REQ-005 (Segunda pantalla sin Wi‑Fi), REQ-002 (transporte) | `Draft` | `-` | — (TEST-0247…0252 superseded por CR-146) | [SPEC-013-bt-media-tunnel.md](SPEC-013-bt-media-tunnel.md) |

## Deprecated

| ID | Title | Superseded by | CR | File |
|---|---|---|---|---|
| — | — | — | — | — |

## Stats

| Metric | Value |
|---|---|
| Active SPECs | 13 |
| Approved SPECs without TEST | 0 |
| Approved SPECs | 10 |
| SPECs whose REQ is Deprecated | 0 |
| Last reviewed | 2026-12-21 |
