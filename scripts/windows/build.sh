#!/usr/bin/env bash
# Windows: compila el workspace Rust + APK Android debug (Git Bash).
# Entrada: .\scripts\windows\build.cmd
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
cd "$ROOT"

echo "==> [1/2] Rust: cargo build --workspace"
cargo build --workspace

echo "==> [2/2] Android: gradlew.bat assembleDebug"
(cd android && cmd //c gradlew.bat assembleDebug)

APK="$ROOT/android/app/build/outputs/apk/debug/app-debug.apk"
echo ""

echo "OK. APK en: $APK"
