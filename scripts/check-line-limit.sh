#!/usr/bin/env bash
set -euo pipefail

limit="${LINE_LIMIT:-500}"
root="$(git rev-parse --show-toplevel)"
cd "$root"

status=0
checked=0

while IFS= read -r -d '' file; do
  case "$file" in
    vendor/*|*/vendor/*|third_party/*|*/third_party/*|node_modules/*|*/node_modules/*|target/*|*/target/*|dist/*|*/dist/*|build/*|*/build/*) continue ;;
  esac
  case "$file" in
    *.rs|*.go|*.py|*.js|*.jsx|*.mjs|*.cjs|*.ts|*.tsx|*.vue|*.svelte|*.java|*.kt|*.kts|*.scala|*.c|*.h|*.cc|*.cpp|*.cxx|*.hpp|*.hh|*.cs|*.rb|*.php|*.swift|*.m|*.mm|*.sh|*.bash|*.zsh|*.fish|*.lua|*.pl|*.pm|*.r|*.R|*.jl|*.ex|*.exs|*.erl|*.hrl|*.hs|*.lhs|*.ml|*.mli|*.clj|*.cljs|*.cljc|*.nim|*.zig|*.dart|*.sql) ;;
    *) continue ;;
  esac
  case "$file" in
    *.min.js|*.min.css|*.pb.go|*_pb2.py|*.generated.*|*.g.rs|*.freezed.dart|*.g.dart) continue ;;
  esac
  [ -f "$file" ] || continue
  lines="$(awk 'END { print NR }' "$file")"
  checked=$((checked + 1))
  if (( lines > limit )); then
    printf '%s: %d lines (limit %d)\n' "$file" "$lines" "$limit" >&2
    status=1
  fi
done < <(git ls-files --cached --others --exclude-standard -z)

if (( status != 0 )); then
  printf 'Line limit exceeded: split every file to %d lines or fewer.\n' "$limit" >&2
  exit 1
fi

printf 'Line limit OK: %d files checked, limit %d.\n' "$checked" "$limit"
