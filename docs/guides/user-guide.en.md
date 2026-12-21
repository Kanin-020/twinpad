# Twinpad user guide

<p align="center">
  <a href="user-guide.md">Español</a> |
  <b>English</b>
</p>

This guide is for playing, not for programming. It explains how to install
Twinpad and how to use it in ten minutes.

## 1. What you need

- A **Linux** PC (x86_64).
- An **Android 12 or newer phone**.
- The PC and the phone on the **same WiFi network**.
- A game or emulator with Twinpad support (see the table at the end).

## 2. Download the pieces

Each piece comes from its own repository:

| Piece | Where | Which file |
|---|---|---|
| PC server | <https://github.com/Kanin-020/twinpad/releases/latest> | `twinpad-server-<version>-x86_64.AppImage` |
| Phone app | <https://github.com/Kanin-020/twinpad/releases/latest> | `twinpad-android-<version>-debug-signed.apk` |
| Game with support | The table at the end of this guide | That project's package |

## 3. Start the server

On the PC, open a terminal where you downloaded the AppImage:

```bash
chmod +x twinpad-server-*.AppImage
./twinpad-server-*.AppImage
```

The server runs and opens its management page on your PC only:
<http://127.0.0.1:8430>. That page is not visible from the phone or from other
PCs; that is expected.

If you open the AppImage again while the server runs, you do not get a second
one; you only see the page.

## 4. Pair the phone

1. Install the APK on the phone. You can open it from the file browser (allow
   "install unknown apps" for that browser).
2. Open the Twinpad app.
3. On the PC, open <http://127.0.0.1:8430>. The **pairing QR** is there.
4. In the app, tap **New connection** and point the camera at the QR.

The pairing is saved. Next time the PC shows up in **Connections** and you
reconnect without scanning anything.

The QR expires. If a new QR appears, scan it, or press **Regenerate QR** on the
page and scan again.

## 5. Play

1. Keep the server running.
2. Open the game with Twinpad support.
3. When the game asks for the second screen, the phone shows it.
4. The phone controls move the game.

## 6. Controls

- **Touch on the image:** goes to the game as a GamePad screen touch.
- **On-screen controls:** sticks, D-pad, buttons and triggers.
- **Gamepad plugged into the phone:** joins the on-screen controls.
- **Vibration:** the phone vibrates when the game asks for it.
- **Microphone, camera and NFC:** they turn on only when the game asks.

## 7. On the Steam Deck

1. Install [Decky Loader](https://github.com/SteamDeckHomebrew/decky-loader).
2. Download the plugin from <https://github.com/Kanin-020/decky-twinpad/releases/latest>
   and follow that repository's instructions.
3. Reload Decky in **Settings → Decky → Reload**.
4. Open the Steam Quick Access Menu: the **Twinpad** panel is there, with the QR,
   the status and the buttons to start and stop the server.

The server must run on the Steam Deck itself. Autostart works in Desktop Mode; in
Game Mode, start the server from the panel.

## 8. If something does not work

| What you see | What to try |
|---|---|
| The app does not connect | Check that the PC and the phone are on the same WiFi and the server is still running. |
| No QR | Open <http://127.0.0.1:8430> on the PC; if it does not open, the server is not running. |
| The QR expired | Press **Regenerate QR** on the page and scan the new one. |
| The phone connects but shows no image | The game is not publishing the second screen, or it is not a supported game. |
| No sound on the phone | Raise the phone volume; game audio keeps playing on the PC. |
| No vibration | The phone has no vibrator, or the game does not ask for it. |
| Steam does not see the virtual controller | It works on Linux only and needs `/dev/uhid`. |
| Nothing connects after a network change | The server advertises itself with mDNS; if your network blocks it, pair again with the QR. |

## 9. Stop and uninstall

- To **stop the server**, use **Stop server** on the local page or close the
  process.
- To **remove the pairing**, delete the PC from the **Connections** list in the
  app.
- To **uninstall**, delete the AppImage from the PC and uninstall the phone app.

## Supported games

| Game or emulator | Repository | Status |
|---|---|---|
| Cemu | <https://github.com/Kanin-020/Cemu> | Experimental, tested on Wii U |
| Dusklight | <https://github.com/Kanin-020/dusklight> | Experimental |
| RetroArch | <https://github.com/Kanin-020/RetroArch> | Experimental (DS and 3DS) |
| Eden Duo | <https://github.com/Kanin-020/eden-duo> | Experimental, full build pending |

Twinpad does not work with games without an integration: the game has to publish
the second screen.
