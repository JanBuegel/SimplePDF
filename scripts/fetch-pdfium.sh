#!/usr/bin/env bash
# Downloads a prebuilt Pdfium (bblanchon/pdfium-binaries) in the pinned version below.
#   fetch-pdfium.sh            -> libpdfium for this machine into ./pdfium/lib
#   fetch-pdfium.sh --windows  -> pdfium.dll (x64) into ./pdfium/win/bin, for the cross-build
#
# The version is pinned so two builds of the same commit ship the same Pdfium. To update it, change
# PDFIUM_BUILD and the checksums together (also in fetch-pdfium.ps1 and the Flatpak manifest).
set -euo pipefail
cd "$(dirname "$0")/.."

PDFIUM_BUILD=8179 # release chromium/8179 = Pdfium 160.0.8179.0
declare -A SHA256=(
  [pdfium-linux-x64.tgz]=b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b
  [pdfium-linux-arm64.tgz]=18bb6d568257b28d14f6c3b8bfb48caf73d4615b319ca4d43b424c2a03431d9f
  [pdfium-mac-arm64.tgz]=44b7c6f55dd33454d0909728bd0adf6c86a8e141b36f07a6b6f50e228e1dfb46
  [pdfium-mac-x64.tgz]=b29bbfe37efcad5b443fa3556c0485ec96fc1992d5b19d84df49d48fbed1d0d2
  [pdfium-win-x64.tgz]=836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6
)

if [[ "${1:-}" == "--windows" ]]; then
  asset=pdfium-win-x64.tgz
  dest=pdfium/win
else
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64)  asset=pdfium-linux-x64.tgz ;;
    Linux-aarch64) asset=pdfium-linux-arm64.tgz ;;
    Darwin-arm64)  asset=pdfium-mac-arm64.tgz ;;
    Darwin-x86_64) asset=pdfium-mac-x64.tgz ;;
    *) echo "unsupported platform: $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  dest=pdfium
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL -o "$tmp/$asset" \
  "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F$PDFIUM_BUILD/$asset"
echo "${SHA256[$asset]}  $tmp/$asset" | sha256sum -c --quiet - \
  || { echo "checksum mismatch for $asset (chromium/$PDFIUM_BUILD)" >&2; exit 1; }

mkdir -p "$dest"
tar -xzf "$tmp/$asset" -C "$dest"
echo "Pdfium chromium/$PDFIUM_BUILD -> $dest"
ls -l "$dest"/lib "$dest"/bin 2>/dev/null || true
