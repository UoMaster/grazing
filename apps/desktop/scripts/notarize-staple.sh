#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ]; then
  echo "usage: $0 <path-to-app-or-dmg> [keychain-profile]" >&2
  exit 2
fi

target="$1"
profile="${2:-${GRAZING_NOTARY_PROFILE:-grazing-notary}}"

if [ ! -e "$target" ]; then
  echo "target not found: $target" >&2
  exit 1
fi

xcrun notarytool submit "$target" --keychain-profile "$profile" --wait
xcrun stapler staple "$target"
xcrun stapler validate "$target"
if [[ "$target" == *.app ]]; then
  spctl -a -vv --type execute "$target"
fi
