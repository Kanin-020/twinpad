#!/usr/bin/env bash
# Helpers compartidos por los scripts de scripts/linux y scripts/windows.
# Se carga con `source`; este archivo no se ejecuta por sí solo.

# Raíz del repo (este archivo vive en scripts/common/).
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export ROOT

fail() {
    echo "ERROR: $*" >&2
    exit 1
}

require_command() {
    command -v "$1" >/dev/null 2>&1 || fail "$1 no encontrado en PATH."
}

# Python del sistema: python3 en Linux; en Windows suele ser `py` o `python`.
# Se comprueba que el intérprete arranque: en Windows `python`/`python3` pueden
# ser el alias de Microsoft Store, que no ejecuta Python.
find_python() {
    local candidate
    for candidate in python3 python py; do
        if command -v "$candidate" >/dev/null 2>&1 \
            && "$candidate" -c 'import sys' >/dev/null 2>&1; then
            echo "$candidate"
            return 0
        fi
    done
    fail "Python no encontrado (python3, python o py en PATH)."
}

# adb desde el PATH, ANDROID_HOME o el SDK por defecto de Windows.
find_adb() {
    if command -v adb >/dev/null 2>&1; then
        echo adb
    elif [[ -n "${ANDROID_HOME:-}" && -x "$ANDROID_HOME/platform-tools/adb" ]]; then
        echo "$ANDROID_HOME/platform-tools/adb"
    elif [[ -n "${LOCALAPPDATA:-}" && -x "$LOCALAPPDATA/Android/Sdk/platform-tools/adb.exe" ]]; then
        echo "$LOCALAPPDATA/Android/Sdk/platform-tools/adb.exe"
    else
        fail "adb no encontrado (PATH, ANDROID_HOME/platform-tools o %LOCALAPPDATA%\\Android\\Sdk\\platform-tools)."
    fi
}
