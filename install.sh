#!/bin/sh
set -eu

REPO="UoMaster/grazing"
VERSION="${GRAZING_VERSION:-latest}"
if [ "$VERSION" = "latest" ]; then
  DEFAULT_BASE="https://github.com/$REPO/releases/latest/download"
else
  DEFAULT_BASE="https://github.com/$REPO/releases/download/$VERSION"
fi
BASE="${GRAZING_BASE_URL:-$DEFAULT_BASE}"
INSTALL_DIR="${GRAZING_INSTALL_DIR:-$HOME/.local/bin}"

say() {
  printf '%s\n' "$*"
}

fail() {
  printf 'grazing: %s\n' "$*" >&2
  exit 1
}

os=$(uname -s 2>/dev/null || true)
arch=$(uname -m 2>/dev/null || true)

case "$os:$arch" in
  Darwin:arm64|Darwin:aarch64)
    target="aarch64-apple-darwin"
    ;;
  Darwin:x86_64|Darwin:amd64)
    target="x86_64-apple-darwin"
    ;;
  Linux:x86_64|Linux:amd64)
    target="x86_64-unknown-linux-gnu"
    ;;
  Linux:aarch64|Linux:arm64)
    target="aarch64-unknown-linux-gnu"
    ;;
  *)
    fail "unsupported platform: ${os:-unknown} ${arch:-unknown}"
    ;;
esac

command -v curl >/dev/null 2>&1 || fail "curl is required"
command -v tar >/dev/null 2>&1 || fail "tar is required"

archive="grazing-$target.tar.gz"
url="$BASE/$archive"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

say "downloading $url"
curl -fsSL "$url" -o "$tmp/$archive" || fail "no release found for $target"
curl -fsSL "$BASE/SHA256SUMS" -o "$tmp/SHA256SUMS" || fail "cannot download SHA256SUMS"

expected=$(awk -v name="$archive" '$2 == name { print $1; exit }' "$tmp/SHA256SUMS")
[ -n "$expected" ] || fail "SHA256SUMS does not list $archive"

if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/$archive" | awk '{ print $1 }')
elif command -v shasum >/dev/null 2>&1; then
  actual=$(shasum -a 256 "$tmp/$archive" | awk '{ print $1 }')
else
  fail "sha256sum or shasum is required to verify the download"
fi

[ "$actual" = "$expected" ] || fail "checksum mismatch for $archive"

tar -xzf "$tmp/$archive" -C "$tmp"
[ -f "$tmp/grazing" ] || fail "archive does not contain a grazing binary"

mkdir -p "$INSTALL_DIR"
cp "$tmp/grazing" "$INSTALL_DIR/grazing"
chmod 755 "$INSTALL_DIR/grazing"

say "installed grazing to $INSTALL_DIR/grazing"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    say ""
    say "add it to your PATH:"
    say "  export PATH=\"$INSTALL_DIR:\$PATH\""
    ;;
esac
"$INSTALL_DIR/grazing" --version
