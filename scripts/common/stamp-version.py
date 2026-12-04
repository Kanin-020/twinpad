#!/usr/bin/env python3
"""Sella la versión de release en los manifiestos del repositorio.

Uso: ./scripts/common/stamp-version.py X.Y.Z

`version` del workspace de Cargo (de la que cuelgan twinpad-server,
twinpad-core, twinpad-sdk, twinpad-capture y twinpad-config-loader) y
`versionName`/`versionCode` de la app Android se escriben con la misma
versión, de modo que el binario del Servidor y el APK de una release
declaren el número del tag y no uno viejo.

Idempotente: si la versión ya es la pedida no toca ningún archivo.
Lo invoca el workflow de release (`./scripts/common/stamp-version.py`), que toma
la versión del tag o del input `version`.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
CARGO_MANIFEST = ROOT / "Cargo.toml"
GRADLE_MANIFEST = ROOT / "android" / "app" / "build.gradle.kts"
LOCK = ROOT / "Cargo.lock"

VERSION_RE = re.compile(r"^\d+\.\d+\.\d+$")
WORKSPACE_CRATES = (
    "twinpad-server",
    "twinpad-core",
    "twinpad-sdk",
    "twinpad-capture",
    "twinpad-config-loader",
)
VERSION_LINE_RE = re.compile(r'^(version = ")([^"]+)(")$')
VERSION_CODE_RE = re.compile(r"^(\s*versionCode = )(\d+)$")
VERSION_NAME_RE = re.compile(r'^(\s*versionName = ")([^"]+)(")$')


def stamp_cargo(version: str) -> bool:
    """Escribe `version` en `[workspace.package]`; True si cambió algo."""
    lines = CARGO_MANIFEST.read_text(encoding="utf-8").splitlines(keepends=True)
    try:
        start = next(i for i, line in enumerate(lines) if line.strip() == "[workspace.package]")
    except StopIteration:
        raise SystemExit("Cargo.toml: no encuentro [workspace.package]") from None
    for index in range(start + 1, len(lines)):
        match = VERSION_LINE_RE.match(lines[index].rstrip("\n"))
        if match and match.group(2) != version:
            lines[index] = f'{match.group(1)}{version}{match.group(3)}\n'
            CARGO_MANIFEST.write_text("".join(lines), encoding="utf-8")
            return True
        if match:
            return False
        if lines[index].startswith("["):
            break
    raise SystemExit("Cargo.toml: [workspace.package] sin línea version")


def stamp_lock(version: str) -> bool:
    """Actualiza las entradas del workspace en Cargo.lock.

    La release compila con `cargo build --locked`: si el lock se queda en la
    versión vieja, el build falla. Se reescriben solo las cinco entradas
    propias; ninguna otra versión del lock cambia.
    """
    text = LOCK.read_text(encoding="utf-8")
    changed = False
    for name in WORKSPACE_CRATES:
        pattern = re.compile(
            rf'(?m)^(name = "{re.escape(name)}"\nversion = ")([^"]+)(")$'
        )
        match = pattern.search(text)
        if match and match.group(2) != version:
            text = pattern.sub(rf'\g<1>{version}\g<3>', text, count=1)
            changed = True
    if changed:
        LOCK.write_text(text, encoding="utf-8")
    return changed


def stamp_android(version: str) -> bool:
    """Escribe `versionName` y `versionCode` (major*10000+minor*100+patch)."""
    major, minor, patch = (int(part) for part in version.split("."))
    code = major * 10_000 + minor * 100 + patch
    lines = GRADLE_MANIFEST.read_text(encoding="utf-8").splitlines(keepends=True)
    changed = False
    for index, line in enumerate(lines):
        code_match = VERSION_CODE_RE.match(line.rstrip("\n"))
        if code_match and int(code_match.group(2)) != code:
            lines[index] = f"{code_match.group(1)}{code}\n"
            changed = True
            continue
        name_match = VERSION_NAME_RE.match(line.rstrip("\n"))
        if name_match and name_match.group(2) != version:
            lines[index] = f'{name_match.group(1)}{version}{name_match.group(3)}\n'
            changed = True
    if changed:
        GRADLE_MANIFEST.write_text("".join(lines), encoding="utf-8")
    return changed


def main(argv: list[str]) -> int:
    if len(argv) != 2 or not VERSION_RE.fullmatch(argv[1]):
        print("uso: stamp-version.py X.Y.Z", file=sys.stderr)
        return 2
    version = argv[1]
    cargo_changed = stamp_cargo(version)
    lock_changed = stamp_lock(version)
    android_changed = stamp_android(version)
    if not (cargo_changed or lock_changed or android_changed):
        print(f"Versión ya sellada en {version}.")
        return 0
    print(f"Versión sellada en {version} (Cargo.toml, Cargo.lock y app Android).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
