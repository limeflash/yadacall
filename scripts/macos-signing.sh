#!/usr/bin/env bash
# Runs a command with the YadaCall signing certificate at hand, in a keychain that lives only as long.
# The certificate comes from MACOS_SIGN_P12 (base64) and MACOS_SIGN_PASSWORD, else from
# ~/.config/yadacall. Without one the command signs ad hoc, which a release must not do.
set -euo pipefail

saved="$HOME/.config/yadacall/macos-signing"
work="$(mktemp -d)"
keychain="$work/signing.keychain-db"
searched=()

cleanup() {
  if [ "${#searched[@]}" -gt 0 ]; then
    security list-keychains -d user -s "${searched[@]}"
  fi
  security delete-keychain "$keychain" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT

if [ -n "${MACOS_SIGN_P12:-}" ]; then
  base64 -D <<< "$MACOS_SIGN_P12" > "$work/signing.p12"
  password="$MACOS_SIGN_PASSWORD"
elif [ -f "$saved.p12" ]; then
  cp "$saved.p12" "$work/signing.p12"
  password="$(cat "$saved.password")"
elif [ -n "${CI:-}" ]; then
  echo "::error::MACOS_SIGN_P12 is not set: users would lose the app's permissions with this build" >&2
  exit 1
else
  echo "No signing certificate, signing ad hoc" >&2
  "$@"
  exit
fi

lock="$(uuidgen)"
security create-keychain -p "$lock" "$keychain"
security set-keychain-settings "$keychain"
security unlock-keychain -p "$lock" "$keychain"
security import "$work/signing.p12" -k "$keychain" -P "$password" -T /usr/bin/codesign > /dev/null
security set-key-partition-list -S apple-tool:,apple: -s -k "$lock" "$keychain" > /dev/null

while IFS= read -r line; do
  searched+=("$line")
done < <(security list-keychains -d user | sed -e 's/^ *"//' -e 's/"$//')
security list-keychains -d user -s "$keychain" "${searched[@]}"

APPLE_SIGN_IDENTITY="$(security find-identity -p codesigning "$keychain" | awk '/"YadaCall"/ {print $2; exit}')"
export APPLE_SIGN_IDENTITY
"$@"
