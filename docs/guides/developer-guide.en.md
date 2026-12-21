# Developer guide

<p align="center">
  <a href="developer-guide.md">Español</a> |
  <b>English</b>
</p>

How to build Twinpad, where each piece lives and how to add an integration. The
normative behavior is in `docs/specs/`; this guide only covers day-to-day work.

## Requirements

| Tool | Version |
|---|---|
| Rust + cargo | stable ≥ 1.85 |
| JDK | 21 (Temurin) |
| Android SDK | platforms 34/35 + build-tools; `ANDROID_HOME` pointing at the SDK |
| Gradle | not installed: the wrapper is used (`android/gradlew`) |

Integrations also need each fork's toolchain (CMake 3.20+, clang, Ninja,
`libopenh264-dev` and, for the hardware encoder, FFmpeg).

## Layout

```text
core/               Rust crate: session protocol and types (no I/O)
server/             PC server (binary `twinpad-server`)
sdk/                Twinpad SDK for games (REQ-006)
client-sdk/         Integration SDK with a C ABI (`twinpad-client`), linked by hosts
android/app|hid/    Android app and HID engine (Kotlin)
integrations/       forks and plugins: cemu, dusklight, eden-duo, retroarch, decky-twinpad
docs/               SDD documentation (start at docs/README.md)
```

## Update the integrations

The integrations are submodules, but each one follows the main branch of its
remote configured in `.gitmodules`. Twinpad ignores submodule pointer changes,
so the root repository does not need pointer updates in commits.

| Integration | Branch |
|---|---|
| Cemu | `main` |
| Dusklight | `dual-screen-v2` |
| Decky | `main` |
| Eden Duo | `main` |
| RetroArch | `master` |

```bash
./scripts/common/update-integrations.sh
```

On Windows:

```bat
.\scripts\windows\update-integrations
```

The script fetches, switches each submodule to its branch and only advances with
`--ff-only`. If there are uncommitted changes, an unpublished local commit or
diverged history, it stops and discards nothing. It does not update the nested
submodules of each integration.

## Build and test

All commands run from the repository root unless stated otherwise.

### Rust

```bash
cargo fmt --all -- --check                            # format (gate)
cargo clippy --workspace --all-targets -- -D warnings # lints (gate)
cargo build --workspace
cargo test --workspace                                # tests (gate)
cargo run -p twinpad-server                           # server in the foreground
```

### Android

```bash
cd android
./gradlew ktlintCheck detekt    # lints (gate)
./gradlew testDebugUnitTest     # tests (gate)
./gradlew assembleDebug         # APK: android/app/build/outputs/apk/debug/app-debug.apk
```

### All gates

```bash
./scripts/test.sh
```

CI (`.github/workflows/ci.yml`) runs the same gates on every push and PR.

### Integration SDK

```bash
cmake -S client-sdk -B build/client-sdk -DCMAKE_BUILD_TYPE=Release
cmake --build build/client-sdk -j
ctest --test-dir build/client-sdk --output-on-failure
```

## Build the integrations

Each fork builds inside its submodule. The SDK comes from the Twinpad repository's
`client-sdk/`; inside the repo the default path already finds it.

### Cemu

```bash
cd integrations/cemu
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
```

Outside the repo layout (for example in CI) pass the SDK path:

```bash
cmake -S . -B build -DTWINPAD_CLIENT_SDK_DIR=/path/to/twinpad/client-sdk
```

### RetroArch

The plugin is a separate library; RetroArch loads it with `dlopen()`.

```bash
cd integrations/retroarch
cmake -S twinpad -B twinpad/build -DCMAKE_BUILD_TYPE=Release
cmake --build twinpad/build -j
./configure --enable-twinpad
make -j"$(nproc)"
```

The plugin ends up in `twinpad/build/libtwinpad.so`. The glue looks for it in
`TWINPAD_PLUGIN`, next to the executable, in the current directory and in the
loader search path. In the fork, the workflow
`.github/workflows/twinpad-package.yml` builds AppImage and Flatpak; the upstream
workflows are parked in `.github/workflows-disabled/`.

### Decky

```bash
cd integrations/decky-twinpad
pnpm install
pnpm run build     # writes dist/index.js
```

### Eden Duo and Dusklight

Each fork has its own README:
`integrations/dusklight/src/dusk/twinpad/README.md` and
`integrations/eden-duo/src/twinpad/README.md`.

## Contract with the Server

- Hosts speak the contract of
  [`SPEC-006`](../specs/SPEC-006-plugin-sdk-detection.md) through `client-sdk`;
  no host copies the wire.
- The Server decides which messages have a route for each `game_id` with
  [`server/integrations.json`](../../server/integrations.json), embedded in the
  binary.
- The management page is local only: `127.0.0.1:8430`. The Decky panel uses that
  same surface and opens no new channel.

## Adding an integration

1. Ship the game's Plugin with the SDK (`game_id`, capabilities and messages).
2. Add the entry to `server/integrations.json` with its `features` and `messages`.
3. Update [`docs/integrations/compatibility.md`](../integrations/compatibility.md)
   with what works on that host.
4. If the host needs new Server code, open a SPEC or a CR before writing: nothing
   is implemented without an `Approved` SPEC.

## Process

- Documentation state and reading order: [`docs/README.md`](../README.md).
- Process and change management: [`docs/process/workflow.md`](../process/workflow.md).
- Which test covers which SPEC: [`docs/testing/traceability.md`](../testing/traceability.md).
- Rules for AI agents: [`AGENTS.md`](../../AGENTS.md).
- How a commit is made: [`.agents/skills/commit/SKILL.md`](../../.agents/skills/commit/SKILL.md).
