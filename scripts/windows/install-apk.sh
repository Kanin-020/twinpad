#!/usr/bin/env bash
# Windows: instala (o reinstala) el APK debug en el dispositivo conectado.
# Uso: .\scripts\windows\install-apk.cmd
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
APK="$ROOT/android/app/build/outputs/apk/debug/app-debug.apk"

if [[ ! -f "$APK" ]]; then
    fail "no existe el APK. Compila primero: .\scripts\windows\build.cmd"
fi

ADB="$(find_adb)"

if ! "$ADB" get-state >/dev/null 2>&1; then
    fail "no hay dispositivo conectado. Activa 'Depuración USB' y autoriza la PC."
fi

echo "==> Instalando APK en $( "$ADB" get-state | tr -d '\r' )"
"$ADB" install -r "$APK"

echo ""

echo "OK. Twinpad instalado. Ábrelo y pulsa 'Escanear QR'."
echo "(Ejecuta .\scripts\windows\run-server.cmd en el PC para mostrar el QR de pairing)"
