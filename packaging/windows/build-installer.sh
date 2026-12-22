#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
base="${version%%-*}"
IFS=. read -r major minor patch <<<"$base"
quad="${major:-0}.${minor:-0}.${patch:-0}.0"

makensis="${MAKENSIS:-$(command -v makensis || true)}"
if [[ -z "$makensis" ]]; then
  echo "makensis not found. Install NSIS or set MAKENSIS (and NSISDIR for a portable copy)." >&2
  exit 1
fi

cargo build --release --target x86_64-pc-windows-gnu

out="$root/target/x86_64-pc-windows-gnu/Ammolite-Setup-${version}.exe"
"$makensis" -V3 \
  "-DAPP_VERSION=${version}" \
  "-DAPP_VERSION_QUAD=${quad}" \
  "-DSOURCE_EXE=${root}/target/x86_64-pc-windows-gnu/release/ammolite.exe" \
  "-DSOURCE_LICENSE=${root}/LICENSE" \
  "-DICON=${root}/packaging/windows/icon.ico" \
  "-DHEADER_BITMAP=${root}/packaging/windows/header.bmp" \
  "-DWELCOME_BITMAP=${root}/packaging/windows/welcome.bmp" \
  "-DOUTFILE=${out}" \
  "$root/packaging/windows/ammolite.nsi"

echo "$out"
