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
    status=$?
    if [[ "$status" -ne 0 ]]; then
      echo "wmctrl window-manager state:" >&2
      wmctrl -m >&2 || true
      wmctrl -d >&2 || true
      echo "Fluxbox process:" >&2
      ps -p "$wm_pid" -o pid,stat,cmd >&2 || true
    fi
    kill "$wm_pid" 2>/dev/null || true
    wait "$wm_pid" 2>/dev/null || true
    exit "$status"
  }
  trap cleanup EXIT

  ready=false
  for _ in $(seq 1 50); do
    if wmctrl -m >/dev/null 2>&1; then
      ready=true
      break
    fi
    if ! kill -0 "$wm_pid" 2>/dev/null; then break; fi
    sleep 0.1
  done
  test "$ready" = true

  desktop_count=0
  for _ in $(seq 1 40); do
    desktop_count="$(wmctrl -d | wc -l)"
    [[ "$desktop_count" -eq 4 ]] && break
    sleep 0.1
  done
  test "$desktop_count" -eq 4

  wmctrl -s 2
  active=""
  for _ in $(seq 1 40); do
    active=""
    while read -r index marker _; do
      if [[ "$marker" == "*" ]]; then active="$index"; break; fi
    done < <(wmctrl -d)
    [[ "$active" == "2" ]] && break
    sleep 0.1
  done
  test "$active" = 2
  kill -0 "$wm_pid"
'
