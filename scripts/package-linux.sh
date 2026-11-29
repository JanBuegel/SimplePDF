#!/usr/bin/env bash
# Builds the Linux release binary and packs a portable archive:
#   dist/blattwerk-<version>-linux-x86_64.tar.gz
#     blattwerk-<version>-linux-x86_64/{blattwerk, libpdfium.so, README.txt, LICENSE.pdfium}
# Needs pdfium/lib/libpdfium.so (scripts/fetch-pdfium.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(uname -s)-$(uname -m)" == Linux-x86_64 ]] || { echo "builds on Linux x86_64 only" >&2; exit 1; }
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
lib=pdfium/lib/libpdfium.so
[[ -f $lib ]] || { echo "missing $lib: run scripts/fetch-pdfium.sh" >&2; exit 1; }

cargo build --release --locked
exe=target/release/blattwerk
file "$exe"

name=blattwerk-$version-linux-x86_64
stage=dist/linux/$name
rm -rf dist/linux
mkdir -p "$stage"
install -m755 "$exe" "$stage/blattwerk"
install -m644 "$lib" "$stage/libpdfium.so"
install -m644 packaging/linux/README.txt "$stage/README.txt"
install -m644 pdfium/LICENSE "$stage/LICENSE.pdfium"
tar -czf "dist/$name.tar.gz" -C dist/linux "$name"
ls -l "dist/$name.tar.gz"
tar -tzf "dist/$name.tar.gz"
