#!/usr/bin/env bash
# Windows: compila el APK de Twinpad en la variante indicada (Git Bash).
# Entrada: .\scripts\windows\build-apk.cmd [debug|release]
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
VARIANT="${1:-debug}"

case "$VARIANT" in
    debug)   TASK="assembleDebug";  OUT="app-debug.apk" ;;
    release) TASK="assembleRelease"; OUT="app-release.apk" ;;
    *)
        fail "variante desconocida '$VARIANT'. Usa: debug | release"
        ;;
esac

echo "==> Android: gradlew.bat $TASK"
(cd "$ROOT/android" && cmd //c gradlew.bat "$TASK")

APK="$ROOT/android/app/build/outputs/apk/$VARIANT/$OUT"
if [[ ! -f "$APK" ]]; then
    fail "no se generó $APK"
fi

SIZE="$(du -h "$APK" | cut -f1)"
echo ""

echo "OK. APK $VARIANT en: $APK ($SIZE)"
