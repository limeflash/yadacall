#!/usr/bin/env bash
# Writes dist/update.json, the signed list of installers that running apps check for updates.
# The signing seed comes from RUNE_UPDATE_KEY.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
dist="${1:-$root/dist}"
version="$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' "$root/Cargo.toml")"
IFS=. read -r major minor patch <<< "$version"
sequence=$((major * 1000000 + minor * 1000 + patch))
base="https://github.com/limeflash/yadacall/releases/download/v$version"

targets=()
add() {
  local file="YadaCall_${version}_$2"
  targets+=(--target "$1=$dist/$file@$base/$file")
}
add darwin-aarch64 aarch64.app.zip
add darwin-aarch64-dmg aarch64.dmg
add windows-x86_64 x64.zip
add windows-x64-setup x64-setup.exe
add linux-x64-appimage amd64.AppImage
add linux-x86_64-deb amd64.deb

rune-update-sign manifest --app yadacall --artifact desktop --channel stable \
  --version "$version" --sequence "$sequence" --key-env RUNE_UPDATE_KEY \
  "${targets[@]}" --out "$dist/update.json"
