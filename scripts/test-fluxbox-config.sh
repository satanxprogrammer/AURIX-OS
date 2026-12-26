#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
cleanup() {
  status=$?
  if [[ "$status" -ne 0 && -f "$TMP/fluxbox.log" ]]; then
    echo "Fluxbox smoke test failed; window-manager log follows:" >&2
    cat "$TMP/fluxbox.log" >&2
  fi
  rm -rf "$TMP"
  exit "$status"
}
trap cleanup EXIT

cat >"$TMP/init" <<EOF
session.styleFile: $ROOT/config/fluxbox/aurix.style
session.menuFile: $ROOT/config/fluxbox/aurix.menu
session.keyFile: $ROOT/config/fluxbox/aurix.keys
session.screen0.windowMenu: $ROOT/config/fluxbox/aurix.windowmenu
session.screen0.workspaces: 4
session.screen0.toolbar.visible: false
session.screen0.focusModel: ClickToFocus
session.screen0.focusNewWindows: true
EOF

export AURIX_FLUXBOX_INIT="$TMP/init"
export AURIX_FLUXBOX_LOG="$TMP/fluxbox.log"

xvfb-run -a -s "-screen 0 1280x800x24" bash -Eeuo pipefail -c '
  fluxbox -display "$DISPLAY" -rc "$AURIX_FLUXBOX_INIT" -no-toolbar >"$AURIX_FLUXBOX_LOG" 2>&1 &
  wm_pid=$!
  cleanup() {
    kill "$wm_pid" 2>/dev/null || true
    wait "$wm_pid" 2>/dev/null || true
  }
  trap cleanup EXIT

  ready=false
  for _ in $(seq 1 40); do
    if wmctrl -m >/dev/null 2>&1; then
      ready=true
      break
    fi
    sleep 0.1
  done
  test "$ready" = true
  wmctrl -n 4
  test "$(wmctrl -d | wc -l)" -eq 4
  wmctrl -s 2
  active=""
  while read -r index marker _; do
    if [[ "$marker" == "*" ]]; then
      active="$index"
      break
    fi
  done < <(wmctrl -d)
  test "$active" = 2
  kill -0 "$wm_pid"
'
