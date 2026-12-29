#!/usr/bin/env bash
# Builds the installers for this computer's system into dist/, named the way the site links to them.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
app="$root/apps/desktop"
bundled="$root/target/bundle"
out="$root/dist"
version="$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' "$root/Cargo.toml")"

"$root/scripts/tinyasr.sh"

signed=(env)
if [ "$(uname -s)" = Darwin ]; then
  signed=("$root/scripts/macos-signing.sh")
fi

bundle() {
  (cd "$app" && "${signed[@]}" rune bundle --out-dir "$bundled" "$@")
}

rm -rf "$bundled"
mkdir -p "$out"
case "$(uname -s)" in
  Darwin)
    bundle --format app-zip,dmg --icon assets/icon/icon.icns \
      --resource bundle/ru.lproj:ru.lproj --resource bundle/en.lproj:en.lproj
    mv "$bundled"/*.app.zip "$out/YadaCall_${version}_aarch64.app.zip"
    mv "$bundled"/*.dmg "$out/YadaCall_${version}_aarch64.dmg"
    ;;
  Linux)
    bundle --format appimage,deb --icon assets/icon/icon.png --category Office
    mv "$bundled"/*.AppImage "$out/YadaCall_${version}_amd64.AppImage"
    mv "$bundled"/*.deb "$out/YadaCall_${version}_amd64.deb"
    ;;
  *)
    bundle --format win-zip,win-setup --icon assets/icon/icon.ico
    mv "$bundled"/*-setup.exe "$out/YadaCall_${version}_x64-setup.exe"
    mv "$bundled"/*.zip "$out/YadaCall_${version}_x64.zip"
    ;;
esac
ls -l "$out"
