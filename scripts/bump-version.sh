#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  printf 'Usage: %s <x.y.z>\n' "$0" >&2
  exit 2
fi

new_version="$1"
if [[ ! "$new_version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
  printf 'Version must be a stable x.y.z version (got %s)\n' "$new_version" >&2
  exit 2
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
python3 - "$repo_root" "$new_version" <<'PY'
from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
version = sys.argv[2]

cargo_path = root / "Cargo.toml"
cargo_contents = cargo_path.read_text(encoding="utf-8")
workspace_pattern = r"(?ms)(^\[workspace\.package\]\s*\n)(.*?)(?=^\[|\Z)"
workspace_match = re.search(workspace_pattern, cargo_contents)
if workspace_match is None:
    raise SystemExit("Could not find [workspace.package] in Cargo.toml")
workspace_body, count = re.subn(
    r'(?m)^(version\s*=\s*")[^"]+("\s*)$',
    rf'\g<1>{version}\g<2>',
    workspace_match.group(2),
    count=1,
)
if count != 1:
    raise SystemExit("Expected one version field in [workspace.package]")
updated_cargo = (
    cargo_contents[:workspace_match.start(2)]
    + workspace_body
    + cargo_contents[workspace_match.end(2):]
)

cargo_path.write_text(updated_cargo, encoding="utf-8")
print(f"Updated the workspace version to {version}")
PY

# Keep local workspace package versions in Cargo.lock aligned with the manifest.
cargo update --workspace --manifest-path "$repo_root/Cargo.toml"
