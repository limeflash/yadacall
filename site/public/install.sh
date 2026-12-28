#!/bin/sh
# Installs YadaCall on a Mac, or updates it:
#   curl -fsSL https://limeflash.github.io/yadacall/install.sh | sh
# A downloaded YadaCall_*.app.zip can be given instead: sh install.sh <file>
set -eu

REPO=https://github.com/limeflash/yadacall
ID=app.yadacall.desktop
# Only builds signed with the project's own certificate are installed.
SIGNED="identifier \"$ID\" and certificate leaf = H\"2e2db6fc6f7cb0f21ee4d161db8dd93af371e6c8\""

case "$(defaults read -g AppleLanguages 2>/dev/null | sed -n 2p)" in
  *ru*) russian=1 ;;
  *) russian= ;;
esac

say() {
  if [ -n "$russian" ]; then echo "$1"; else echo "$2"; fi
}

fail() {
  say "$1" "$2" >&2
  exit 1
}

running() {
  pgrep -f "^$app/Contents/MacOS/" 2>/dev/null
}

close() {
  running > /dev/null || return 0
  say "Закрываю YadaCall…" "Closing YadaCall…"
  for process in $(running); do
    osascript -l JavaScript -e "ObjC.import('AppKit'); const app = $.NSRunningApplication.runningApplicationWithProcessIdentifier($process); if (!app.isNil()) app.terminate" > /dev/null 2>&1 || true
  done
  waited=0
  while running > /dev/null; do
    waited=$((waited + 1))
    [ "$waited" -le 60 ] || fail \
      "YadaCall ещё работает, возможно, сохраняет запись. Закрой его и повтори." \
      "YadaCall is still running, it may be saving a recording. Close it and try again."
    sleep 1
  done
}

clean() {
  if [ -d "$work/old" ] && [ ! -e "$app" ]; then mv "$work/old" "$app"; fi
  rm -rf "$work"
}

main() {
  [ "$(uname -s)" = Darwin ] || fail \
    "Эта команда для Mac. Установщики для Windows и Linux: $REPO/releases/latest" \
    "This command is for a Mac. Installers for Windows and Linux: $REPO/releases/latest"
  # Under Rosetta uname names Intel on Apple Silicon too.
  [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || fail \
    "Нужен Mac с Apple Silicon (M1 и новее)." "A Mac with Apple Silicon (M1 or newer) is needed."
  sw_vers -productVersion | awk -F. '{ exit !($1 > 14 || ($1 == 14 && $2 >= 2)) }' || fail \
    "Нужна macOS 14.2 или новее." "macOS 14.2 or newer is needed."

  if [ -d /Applications/YadaCall.app ] || [ -w /Applications ]; then
    folder=/Applications
  else
    folder="$HOME/Applications"
    mkdir -p "$folder"
  fi
  app="$folder/YadaCall.app"
  [ -w "$folder" ] || fail "Нет прав на запись в $folder." "$folder cannot be written to."

  # Beside the app, so that the swap below is only a rename.
  work="$(mktemp -d "$folder/.yadacall-install.XXXXXX")"
  trap clean EXIT
  trap 'exit 1' HUP INT TERM

  if [ $# -gt 0 ]; then
    zip="$1"
  else
    page="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$REPO/releases/latest")" || fail \
      "GitHub не отвечает. Проверь сеть и повтори." "GitHub does not answer. Check the network and try again."
    version="${page##*/v}"
    zip="$work/YadaCall.zip"
    say "Скачиваю YadaCall ${version}…" "Downloading YadaCall ${version}…"
    curl -fL --progress-bar -o "$zip" \
      "$REPO/releases/download/v$version/YadaCall_${version}_aarch64.app.zip" || fail \
      "Не получилось скачать. Проверь сеть или возьми установщик здесь: $REPO/releases/latest" \
      "The download failed. Check the network or take the installer here: $REPO/releases/latest"
  fi

  ditto -x -k "$zip" "$work/new" || fail "Архив повреждён." "The archive is damaged."
  new="$work/new/YadaCall.app"
  codesign --verify --deep --strict -R="$SIGNED" "$new" 2>/dev/null || fail \
    "Подпись не сходится, ничего не установлено." "The signature does not match, nothing was installed."
  xattr -dr com.apple.quarantine "$new" 2>/dev/null || true

  close
  known=1
  if [ -d "$app" ]; then
    codesign --verify -R="$SIGNED" "$app" 2>/dev/null || known=
    mv "$app" "$work/old"
  fi
  mv "$new" "$app" || fail "Не получилось установить, прежняя версия остаётся." \
    "The installation failed, the earlier version stays."

  if [ -z "$known" ]; then
    # Permissions of a build signed otherwise look granted but no longer work.
    for service in Accessibility PostEvent; do
      tccutil reset "$service" "$ID" > /dev/null 2>&1 || true
    done
    say "Для диктовки разреши «Универсальный доступ» ещё раз. После обновлений он сохранится." \
      "Allow Accessibility for dictation once more. It will stay after updates."
  fi
  open "$app"
  say "Готово: $app" "Done: $app"
}

main "$@"
