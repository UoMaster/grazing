#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

status=0

check_imports() {
  local path="$1"
  local label="$2"
  if git grep -n -E 'grazing_core|grazing_server|crate::registry|crate::git|crate::details|crate::project|crate::usage|crate::status|crate::ship|crate::core_data' -- "$path"; then
    printf '%s must not import core, server, or domain modules.\n' "$label" >&2
    status=1
  fi
}

check_deps() {
  local crate="$1"
  shift
  local manifest="crates/$crate/Cargo.toml"
  for dependency in "$@"; do
    if grep -q "^${dependency}" "$manifest"; then
      printf '%s must not depend on %s.\n' "$crate" "$dependency" >&2
      status=1
    fi
  done
}

check_imports crates/grazing-tui/src "TUI"
check_imports crates/grazing-client/src "Client"

if git grep -n -E 'grazing_core|grazing_server|grazing_client|grazing_tui|grazing::' -- 'crates/grazing-domain/src'; then
  printf 'Domain must not import upper layers or the CLI crate.\n' >&2
  status=1
fi

check_deps grazing-schema grazing-protocol grazing-core grazing-domain grazing-server grazing-client grazing-tui "grazing ="
check_deps grazing-protocol grazing-core grazing-domain grazing-server grazing-client grazing-tui "grazing ="
check_deps grazing-domain grazing-core grazing-server grazing-client grazing-tui "grazing ="
check_deps grazing-core grazing-server grazing-client grazing-tui "grazing ="
check_deps grazing-server grazing-client grazing-tui "grazing ="
check_deps grazing-client grazing-domain grazing-server grazing-tui "grazing ="
check_deps grazing-tui grazing-domain grazing-server grazing-core "grazing ="

if (( status == 0 )); then
  printf 'Core boundary OK.\n'
fi

exit "$status"
