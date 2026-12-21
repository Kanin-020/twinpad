#!/usr/bin/env bash
# Compila todo: workspace Rust + APK Android debug.
# Uso: ./scripts/linux/build.sh
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
cd "$ROOT"

echo "==> [1/2] Rust: cargo build --workspace"
cargo build --workspace

echo "==> [2/2] Android: ./gradlew assembleDebug"
(cd android && ./gradlew assembleDebug)

APK="$ROOT/android/app/build/outputs/apk/debug/app-debug.apk"
echo ""
echo "OK. APK en: $APK"
