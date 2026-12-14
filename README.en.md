# Twinpad

<p align="center">
  <a href="README.md">Español</a> |
  <b>English</b>
</p>

<p align="center">A second screen and a gamepad for your PC, with no drivers: your Android phone shows what the game publishes, and your fingers drive the game.</p>

Twinpad connects a PC with an Android phone over the local network. You pair them
by scanning a QR code. The phone shows the game's second screen and works as a
controller: buttons, sticks, touch, gyro, vibration, microphone, camera and NFC,
as the game asks for them.

> **Status (v0.13.0).** The server, the Android app and the virtual DualSense
> controller work end to end on Linux x86_64. Game integrations are
> experimental: each one lives in its own repository and moves at its own pace.

## Screenshots

There are no screenshots in the repository yet. The missing files, with the
exact names the READMEs use, are listed in
[`docs/assets/screenshots`](docs/assets/screenshots/README.md).

| Screenshot | What it shows |
|---|---|
| `qr-panel.png` | Local server page with the pairing QR |
| `android-screen.png` | Second screen on the phone with the touch controls |
| `decky-panel.png` | Twinpad panel in the Steam Quick Access Menu |
| `cemu-gamepad.png` | Cemu with the GamePad on the phone |
| `retroarch-layout.png` | RetroArch with the Twinpad layout |

Once they exist, they show like this:

```markdown
![Pairing panel](docs/assets/screenshots/qr-panel.png)
```

## Quick start

1. Download `twinpad-server-<version>-x86_64.AppImage` and the Android APK from
   the [latest release](https://github.com/Kanin-020/twinpad/releases/latest).
2. Start the server on the PC: `chmod +x *.AppImage && ./twinpad-server-*.AppImage`.
3. Open `http://127.0.0.1:8430` on the PC and scan the QR with the app.

The step-by-step guide, with common problems, is in the
[user guide](docs/guides/user-guide.en.md).

## Integrations

Each integration is a fork or a plugin of a PC program. The server does not
capture or generate media: the game's Plugin publishes what it wants to show and
Twinpad carries it to the phone.

| Integration | Repository | What it adds | Status |
|---|---|---|---|
| Cemu | <https://github.com/Kanin-020/Cemu> | GamePad second screen, input, audio, microphone, camera, NFC and keyboard | Experimental, tested on Wii U |
| Dusklight | <https://github.com/Kanin-020/dusklight> | Dual screen on Android and Twinpad input | Experimental |
| RetroArch | <https://github.com/Kanin-020/RetroArch> | Second screen with the Twinpad layout, touch and microphone | Experimental (DS and 3DS) |
| Eden Duo | <https://github.com/Kanin-020/eden-duo> | Multiplayer: one player per phone | Experimental, full build pending |
| Decky | <https://github.com/Kanin-020/decky-twinpad> | Twinpad panel in the Steam menu (Steam Deck) | 0.5.0, installable |

Per-host support, feature by feature, is in
[`docs/integrations/compatibility.md`](docs/integrations/compatibility.md).

## What Twinpad does

Twinpad does not mirror the desktop and does not capture media by itself. These
are the system capabilities:

| Feature | What it does | Transport | State and limits |
|---|---|---|---|
| Second screen | Turns the phone into the game screen with H.264 frames published by the Plugin (for example, the Cemu DRC). | LAN | Implemented. No Plugin, no image. |
| Touch on the Second screen | Turns the touch on the image into `touch_x`/`touch_y` of the GamePad. | LAN | Implemented. The last coordinate stays when you lift the finger. |
| Touch controls | Surface with sticks, D-pad, buttons and triggers that act as a gamepad. | Bluetooth HID or LAN | Implemented. The touch profile editor (REQ-008) is still Draft. |
| Phone gamepad | A gamepad plugged into the Android phone by USB/Bluetooth merges with the touch controls. | Bluetooth HID or LAN | Implemented. Buttons outside the Signature are ignored. |
| Accelerometer and gyro | Sends phone motion as GamePad motion or as the virtual DualSense motion. | LAN / SDK | Implemented. It does not travel over Bluetooth HID. |
| Vibration | Vibrates the phone with the vibration the game asks for. | Bluetooth HID or LAN | Implemented. A phone without a vibrator ignores it. |
| Game audio | Plays on the phone the PCM the Plugin publishes. | LAN | Implemented. TV audio keeps playing on the PC. |
| Microphone | Uses the phone microphone when the game asks for it. | LAN | Implemented for Cemu and RetroArch. |
| Camera | Uses the phone camera as the GamePad camera. | LAN | Implemented for Cemu. H.264 320×240 at 30 fps, on demand only. |
| NFC / Amiibo | Reads an Amiibo with the phone NFC and the game mounts it as a virtual tag. | LAN | Implemented for Cemu, read only. |
| Keyboard | Shows the game keyboard in the phone IME. | LAN | Implemented for Cemu. |
| Bluetooth HID gamepad | The phone shows up on the PC as a standard HID gamepad, with no drivers. | Bluetooth | Implemented. Inputs and vibration only. |
| Virtual DualSense controller | The server creates a virtual DualSense through `/dev/uhid`. | LAN for input; USB for the system | Implemented on Linux only, with `/dev/uhid`. Turning it on suspends Bluetooth HID. |
| Pairing | QR, manual code and mDNS discovery of the server. | LAN | Implemented. The QR expires and can be regenerated from the local page or from Decky. |

The normative detail is in [SPEC-004](docs/specs/SPEC-004-signature-hid.md),
[SPEC-005](docs/specs/SPEC-005-audio-stream.md) and
[SPEC-006](docs/specs/SPEC-006-plugin-sdk-detection.md).

## For developers

- Requirements: Rust ≥ 1.85, JDK 21, Android SDK 34/35. Integrations need the
  toolchain of each fork.
- Gates: `cargo fmt`, `cargo clippy`, `cargo test`; on Android `ktlintCheck`,
  `detekt` and `testDebugUnitTest`.
- Behavior lives in `docs/specs/`; nothing is implemented without an `Approved`
  SPEC.

The full guide, with the repository layout, how to build each piece and how to
add an integration, is in the
[developer guide](docs/guides/developer-guide.en.md).

## Documentation

| Document | Purpose |
|---|---|
| [`docs/README.md`](docs/README.md) | Documentation map and reading order |
| [`docs/product/context.md`](docs/product/context.md) | Problem, scope and glossary |
| [`docs/integrations/compatibility.md`](docs/integrations/compatibility.md) | Which feature each host supports |
| [`docs/testing/traceability.md`](docs/testing/traceability.md) | Which test covers which SPEC |
| [`AGENTS.md`](AGENTS.md) | Rules for AI agents that touch the code |
