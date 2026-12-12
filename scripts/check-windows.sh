#!/bin/sh
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

if ! command -v cargo-xwin >/dev/null 2>&1; then
  printf '%s\n' "cargo-xwin is required: cargo install cargo-xwin --locked" >&2
  exit 1
fi

host="$(rustc -vV | sed -n 's/^host: //p')"
sysroot="$(rustc --print sysroot)"
llvm_bin="$sysroot/lib/rustlib/$host/bin"

rustup target add x86_64-pc-windows-msvc
PATH="$llvm_bin:$PATH" cargo xwin clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings

printf '%s\n' "Windows target check OK."
