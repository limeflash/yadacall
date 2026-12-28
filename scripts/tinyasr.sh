#!/usr/bin/env bash
# Puts the TinyASR program and its built-in models into tools/tinyasr-helper/dist for the app bundle.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
helper="$root/tools/tinyasr-helper"
dist="$helper/dist"
target="${1:-}"

cargo build --release --locked --manifest-path "$helper/Cargo.toml" ${target:+--target "$target"}
mkdir -p "$dist"
built="$helper/target/${target:+$target/}release/yadacall-tinyasr"
if [ -f "$built.exe" ]; then
  cp "$built.exe" "$dist/"
else
  cp "$built" "$dist/"
fi
cp "$helper/LICENSE" "$dist/LICENSE"

python3 -I - "$root/catalog/models.json" "$dist" <<'PY'
import hashlib, json, pathlib, sys, urllib.request

catalog, dist = json.load(open(sys.argv[1], encoding="utf-8")), pathlib.Path(sys.argv[2])
model = next(m for m in catalog["models"] if "builtin" in m["tags"])
for entry in model["files"]:
    path = dist / entry["path"]
    if path.exists() and hashlib.sha256(path.read_bytes()).hexdigest() == entry["sha256"]:
        continue
    data = urllib.request.urlopen(entry["urls"][0], timeout=300).read()
    if hashlib.sha256(data).hexdigest() != entry["sha256"]:
        sys.exit(f"{entry['path']}: wrong checksum")
    path.write_bytes(data)
    print("downloaded", entry["path"])
PY
