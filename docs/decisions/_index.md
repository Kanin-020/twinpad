# Decisions Index (ADR) — Twinpad

> Registry of Architecture Decision Records. An Accepted ADR is immutable; it is superseded, never edited.

## Next free IDs

| Type | Next |
|---|---|
| ADR | ADR-013 |

## Accepted

| ID | Title | Date | Affects | File |
|---|---|---|---|---|
| ADR-001 | Android nativo (Kotlin) + Rust para las rutas críticas | 2026-10-07 | ARCH §2, ADR-002 | [ADR-001-kotlin-rust-stack.md](ADR-001-kotlin-rust-stack.md) |
| ADR-002 | Conectividad v1: WiFi LAN + Bluetooth (sin internet) | 2026-10-07 | ARCH §1, §6 | [ADR-002-lan-bluetooth-transport.md](ADR-002-lan-bluetooth-transport.md) |
| ADR-003 | El celular se emula como Gamepad HID Bluetooth nativo (meta diferida, CR-024) | 2026-10-07 | ARCH §2, §6 | [ADR-003-bluetooth-hid-gamepad.md](ADR-003-bluetooth-hid-gamepad.md) |
| ADR-004 | Pairing por QR con autenticación mutua | 2026-10-07 | ARCH §4, §7 | [ADR-004-qr-pairing.md](ADR-004-qr-pairing.md) |
| ADR-005 | Segunda pantalla por framebuffers (no HTML/UI) | 2026-10-07 | ARCH §2, §4 | [ADR-005-framebuffer-second-screen.md](ADR-005-framebuffer-second-screen.md) |
| ADR-006 | Plugins: SDK Twinpad (B) + Config externa (C) | 2026-10-07 | ARCH §2, §6 | [ADR-006-plugin-models-sdk-and-config.md](ADR-006-plugin-models-sdk-and-config.md) |
| ADR-007 | Transporte inicial de inputs: sesión LAN de SPEC-001 | 2026-10-07 | SPEC-004 §17, DES-004 | [ADR-007-hid-over-lan-initial.md](ADR-007-hid-over-lan-initial.md) |
| ADR-008 | Canal IPC SDK ↔ Servidor: TCP localhost NDJSON | 2026-10-08 | SPEC-006 §4/§17 | [ADR-008-sdk-ipc-tcp-localhost.md](ADR-008-sdk-ipc-tcp-localhost.md) |
| ADR-009 | Canal Bluetooth HID nativo: alternativa completa + failover automático de inputs | 2026-11-01 | SPEC-004 §4/§6/§12, módulo hid (ARCH §2) | [ADR-009-bt-hid-native-complete-alt.md](ADR-009-bt-hid-native-complete-alt.md) |
| ADR-010 | UI local del Servidor PC: tray StatusNotifier + página HTTP loopback, sin framework web | 2026-11-01 | DES-005, adaptador ejecutable del server (CR-061) | [ADR-010-tray-webui-loopback.md](ADR-010-tray-webui-loopback.md) |
| ADR-011 | Canal de datos RFCOMM por Bluetooth: control y medios como ruta alternativa | 2026-11-27 | ADR-002 §4, ADR-009 §4, ARCH §1/§6, app Android y Servidor Linux (CR-143) | [ADR-011-rfcomm-data-channel.md](ADR-011-rfcomm-data-channel.md) |
| ADR-012 | El wire Servidor↔Plugin vive en una única librería con frontera C ABI | 2026-12-10 | SPEC-006 §11 R18/§12, ARCH §2, `client-sdk` (CR-180) | [ADR-012-sdk-integracion-c-abi.md](ADR-012-sdk-integracion-c-abi.md) |

## Amended

| ID | Amended by | Scope of the amendment |
|---|---|---|
| ADR-002 | ADR-011 | §4/§5: la LAN deja de ser exclusiva para medios; el canal RFCOMM es alternativa sin Wi-Fi |
| ADR-009 | ADR-011 | §4: se retira «Video y audio: nunca viajan por BT»; el HID y el resto de la decisión no cambian |

## Proposed

| ID | Title | Date | Affects | File |
|---|---|---|---|---|
| — | — | — | — | — |

## Superseded / Deprecated

| ID | Superseded by | File |
|---|---|---|
| — | — | — |

## Stats

| Metric | Value |
|---|---|
| Accepted | 12 |
| Proposed | 0 |
| Last reviewed | 2026-12-10 |
