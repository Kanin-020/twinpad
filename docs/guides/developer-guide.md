# Guía para desarrolladores

<p align="center">
  <b>Español</b> |
  <a href="developer-guide.en.md">English</a>
</p>

Cómo compilar Twinpad, dónde vive cada pieza y cómo se añade una integración. El
comportamiento normativo está en `docs/specs/`; esta guía solo explica el
trabajo diario.

## Requisitos

| Herramienta | Versión |
|---|---|
| Rust + cargo | stable ≥ 1.85 |
| JDK | 21 (Temurin) |
| Android SDK | platforms 34/35 + build-tools; `ANDROID_HOME` apuntando al SDK |
| Gradle | no se instala: se usa el wrapper (`android/gradlew`) |

Para las integraciones hace falta además el toolchain de cada fork (CMake 3.20+,
clang, Ninja, `libopenh264-dev` y, para el encoder por hardware, FFmpeg).

## Estructura

```text
core/               crate Rust: protocolo de sesión y tipos (sin I/O)
server/             Servidor PC (binario `twinpad-server`)
sdk/                SDK Twinpad para juegos (REQ-006)
client-sdk/         SDK de integración en C ABI (`twinpad-client`), lo enlazan los hosts
android/app|hid/    app Android y Motor HID (Kotlin)
integrations/       forks y plugins: cemu, dusklight, eden-duo, retroarch, decky-twinpad
docs/               documentación SDD (empieza por docs/README.md)
```

## Actualizar las integraciones

Las integraciones son submódulos, pero siguen la rama principal de su remoto
configurada en `.gitmodules`. Twinpad ignora los cambios de puntero de esos
submódulos, así que no hace falta actualizar referencias en commits del repo
raíz.

| Integración | Rama |
|---|---|
| Cemu | `main` |
| Dusklight | `dual-screen-v2` |
| Decky | `main` |
| Eden Duo | `main` |
| RetroArch | `master` |

```bash
./scripts/common/update-integrations.sh
```

En Windows:

```bat
.\scripts\windows\update-integrations
```

El script hace `fetch`, cambia cada submódulo a su rama y solo avanza con
`--ff-only`. Si hay cambios sin confirmar, un commit local sin publicar o
historial divergente, se detiene y no descarta nada. No actualiza los submódulos
anidados de cada integración.

## Compilar y probar

Todos los comandos se lanzan desde la raíz del repo salvo que se diga otra cosa.

### Rust

```bash
cargo fmt --all -- --check                            # formato (gate)
cargo clippy --workspace --all-targets -- -D warnings # lints (gate)
cargo build --workspace
cargo test --workspace                                # tests (gate)
cargo run -p twinpad-server                           # servidor en primer plano
```

### Android

```bash
cd android
./gradlew ktlintCheck detekt    # lints (gate)
./gradlew testDebugUnitTest     # tests (gate)
./gradlew assembleDebug         # APK: android/app/build/outputs/apk/debug/app-debug.apk
```

### Todos los gates

```bash
./scripts/test.sh
```

El CI (`.github/workflows/ci.yml`) ejecuta estos mismos gates en cada push y PR.

### SDK de integración

```bash
cmake -S client-sdk -B build/client-sdk -DCMAKE_BUILD_TYPE=Release
cmake --build build/client-sdk -j
ctest --test-dir build/client-sdk --output-on-failure
```

## Compilar las integraciones

Cada fork se compila en su submódulo. El SDK se toma de `client-sdk/` del repo
Twinpad; dentro del repo la ruta por defecto ya lo encuentra.

### Cemu

```bash
cd integrations/cemu
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
```

Fuera del layout del repo (por ejemplo en CI) se pasa la ruta del SDK:

```bash
cmake -S . -B build -DTWINPAD_CLIENT_SDK_DIR=/ruta/a/twinpad/client-sdk
```

### RetroArch

El plugin es una biblioteca aparte; RetroArch la carga con `dlopen()`.

```bash
cd integrations/retroarch
cmake -S twinpad -B twinpad/build -DCMAKE_BUILD_TYPE=Release
cmake --build twinpad/build -j
./configure --enable-twinpad
make -j"$(nproc)"
```

El plugin queda en `twinpad/build/libtwinpad.so`. El pegamento lo busca en
`TWINPAD_PLUGIN`, junto al ejecutable, en el directorio actual y en la búsqueda
del cargador. En el fork, el workflow `.github/workflows/twinpad-package.yml`
genera AppImage y Flatpak; los workflows del upstream quedaron en
`.github/workflows-disabled/`.

### Decky

```bash
cd integrations/decky-twinpad
pnpm install
pnpm run build     # genera dist/index.js
```

### Eden Duo y Dusklight

Cada fork lleva su propio README con los pasos:
`integrations/dusklight/src/dusk/twinpad/README.md` y
`integrations/eden-duo/src/twinpad/README.md`.

## Contrato con el Servidor

- Los hosts hablan el contrato de [`SPEC-006`](../specs/SPEC-006-plugin-sdk-detection.md)
  a través de `client-sdk`; ningún host copia el wire.
- El Servidor decide qué mensajes tienen ruta para cada `game_id` con
  [`server/integrations.json`](../../server/integrations.json), embebido en el
  binario.
- La página de gestión es solo local: `127.0.0.1:8430`. El panel de Decky usa esa
  misma superficie y no abre un canal nuevo.

## Añadir una integración

1. Publica el Plugin del juego con el SDK (`game_id`, capabilities y mensajes).
2. Añade la entrada a `server/integrations.json` con sus `features` y `messages`.
3. Actualiza [`docs/integrations/compatibility.md`](../integrations/compatibility.md)
   con lo que funciona en ese host.
4. Si el host necesita código nuevo en el Servidor, abre una SPEC o una CR antes
   de escribir: el comportamiento no se implementa sin SPEC `Approved`.

## Proceso

- Estado y orden de lectura de la documentación: [`docs/README.md`](../README.md).
- Proceso y gestión de cambios: [`docs/process/workflow.md`](../process/workflow.md).
- Qué prueba cubre qué: [`docs/testing/traceability.md`](../testing/traceability.md).
- Reglas para agentes de IA: [`AGENTS.md`](../../AGENTS.md).
- Cómo se hace un commit: [`.agents/skills/commit/SKILL.md`](../../.agents/skills/commit/SKILL.md).
