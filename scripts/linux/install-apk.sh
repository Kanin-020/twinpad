#!/usr/bin/env bash
# Instala (o reinstala) el APK debug en el dispositivo Android conectado.
# Uso: ./scripts/linux/install-apk.sh
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
APK="$ROOT/android/app/build/outputs/apk/debug/app-debug.apk"

if [[ ! -f "$APK" ]]; then
    echo "ERROR: no existe el APK. Compila primero: ./scripts/linux/build.sh" >&2
    exit 1
fi

ADB="$(find_adb)"

if ! "$ADB" get-state >/dev/null 2>&1; then
    echo "ERROR: no hay dispositivo conectado. Activa 'Depuración USB' y autoriza la PC." >&2
    exit 1
fi

echo "==> Instalando APK en $( "$ADB" get-state )"
"$ADB" install -r "$APK"

echo ""
echo "OK. Twinpad instalado. Ábrelo y pulsa 'Escanear QR'."
echo "(Ejecuta ./scripts/linux/run-server.sh en el PC para mostrar el QR de pairing)"
