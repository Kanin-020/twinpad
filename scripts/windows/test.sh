#!/usr/bin/env bash
# Windows: corre TODOS los gates del proyecto (workflow §8): formato, lints y tests.
# Entrada: .\scripts\windows\test.cmd
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
cd "$ROOT"

echo "==> [1/6] Rust: cargo fmt --check"
cargo fmt --all -- --check

echo "==> [2/6] Rust: cargo clippy -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> [3/6] Rust: cargo test --workspace"
cargo test --workspace

echo "==> [4/6] Android: gradlew.bat ktlintCheck"
(cd android && cmd //c gradlew.bat ktlintCheck)

echo "==> [5/6] Android: gradlew.bat detekt"
(cd android && cmd //c gradlew.bat detekt)

echo "==> [6/6] Android: gradlew.bat testDebugUnitTest"
(cd android && cmd //c gradlew.bat testDebugUnitTest)

echo ""

echo "OK. Todos los gates en verde."
