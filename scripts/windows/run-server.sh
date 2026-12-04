#!/usr/bin/env bash
# Windows: construye y ejecuta el Servidor PC: QR real de vinculación en la
# terminal + listener en la LAN para el pairing (el QR se regenera cada 300 s, R7).
# Entrada: .\scripts\windows\run-server.cmd [puerto]
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")/../common" && pwd)/script-common.sh"
cd "$ROOT"

UDP_MEDIA_PORT="${UDP_MEDIA_PORT:-8425}"
# Encodificador: el default del repo (30 000 kbps) emite ~3 400 datagrams/s
# por el UDP §4.4 y desborda el lector del teléfono (~2 300 datagrams/s con
# GCM+reensamblado en Kotlin): socket buffer desbordado → drops → AUs que no
# completan → FLUSH loop y 0 fps. 10 000 kbps ≈ 920 datagrams/s queda debajo
# de la capacidad del cliente (margen >2×). Súbelo solo si el enlace es
# robusto; la escalera CR-058 no puede pasar del techo que aquí fijes.
TWINPAD_VIDEO_BITRATE_KBPS="${TWINPAD_VIDEO_BITRATE_KBPS:-10000}"
export TWINPAD_VIDEO_BITRATE_KBPS

# CR-062 (SPEC-003 §4.4): el canal media UDP preferente comparte el puerto
# del TCP media (8425). Sin la regla entrante, el teléfono cae al fallback TCP
# (§8.5) cuyo SNDBUF acumula olas de ~100–160 ms. El TCP de fallback no
# necesita regla nueva: si ya conectas por TCP, sus puertos ya están abiertos.
ensure_udp_media_port() {
  local port="${1:-8425}"
  if ! command -v netsh >/dev/null 2>&1; then
    echo "==> Sin netsh en el PATH: abre ${port}/udp manualmente si usas otro firewall."
    return 0
  fi
  if netsh advfirewall firewall show rule name="Twinpad media UDP" >/dev/null 2>&1; then
    echo "==> Regla de Firewall de Windows para UDP ${port} ya presente."
    return 0
  fi
  echo "==> El canal media UDP preferente (CR-062) requiere ${port}/udp entrante en el Firewall de Windows."
  echo "==> Pide una sola vez desde una consola de administrador:"
  echo "==>   netsh advfirewall firewall add rule name=\"Twinpad media UDP\" dir=in action=allow protocol=UDP localport=${port}"
  echo "==> El stream arrancará por TCP fallback hasta que abras el puerto."
}

ensure_udp_media_port "$UDP_MEDIA_PORT"

echo "==> Compilando twinpad-server (release)..."
cargo build -q --release -p twinpad-server

PORT="${1:-8420}"
echo "==> Servidor release en el puerto $PORT (Ctrl+C para salir)"
echo "==> Canal media: UDP ${UDP_MEDIA_PORT} preferente + TCP fallback (CR-062 §4.4/§8.5)."
exec ./target/release/twinpad-server.exe "$PORT"
