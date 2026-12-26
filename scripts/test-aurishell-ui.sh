#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ]] && command -v dbus-run-session >/dev/null 2>&1; then
  exec dbus-run-session -- bash "$0" "$@"
fi
TMP="$(mktemp -d)"
cleanup() {
  status=$?
  for pid in "${APP_PID:-}" "${SHELL_PID:-}" "${WM_PID:-}"; do
    [[ -n "$pid" ]] && kill "$pid" 2>/dev/null || true
  done
  if [[ "$status" -ne 0 ]]; then
    echo "AURIX desktop UI smoke test failed." >&2
    for log in "$TMP/state.log" "$TMP/fluxbox.log" "$TMP/dunst.log" "$TMP/shell.log" "$TMP/files.log"; do
      if [[ -s "$log" ]]; then
        echo "===== $log =====" >&2
        cat "$log" >&2
      fi
    done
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

export ROOT
export AURIX_SMOKE_INIT="$TMP/init"
export AURIX_SMOKE_TMP="$TMP"
export PATH="$ROOT/target/debug:$PATH"

xvfb-run -a -s "-screen 0 1280x800x24" bash -Eeuo pipefail -c '
  fluxbox -display "$DISPLAY" -rc "$AURIX_SMOKE_INIT" -no-toolbar >"$AURIX_SMOKE_TMP/fluxbox.log" 2>&1 &
  WM_PID=$!
  dunst -config "$ROOT/config/dunst/dunstrc" >"$AURIX_SMOKE_TMP/dunst.log" 2>&1 &
  DUNST_PID=$!
  stage="Fluxbox startup"
  cleanup_inner() {
    status=$?
    if [[ "$status" -ne 0 ]]; then
      {
        echo "Failed stage: $stage"
        wmctrl -m || true
        wmctrl -lG || true
        wmctrl -d || true
        ps -ef | grep -E "[f]luxbox|[d]unst|[a]urix-shell|[a]urix-apps" || true
      } >"$AURIX_SMOKE_TMP/state.log" 2>&1
    fi
    for pid in "${APP_PID:-}" "${SHELL_PID:-}" "$DUNST_PID" "$WM_PID"; do
      [[ -n "$pid" ]] && kill "$pid" 2>/dev/null || true
    done
    wait 2>/dev/null || true
  }
  trap cleanup_inner EXIT

  wm_ready=false
  for _ in $(seq 1 50); do
    if ! kill -0 "$WM_PID" 2>/dev/null; then break; fi
    if wmctrl -m >/dev/null 2>&1; then wm_ready=true; break; fi
    sleep 0.1
  done
  kill -0 "$WM_PID"
  if [[ "$wm_ready" != true ]]; then
    echo "Fluxbox is running; wmctrl EWMH metadata is unavailable, using X11 window-tree checks."
  else
    echo "Fluxbox EWMH window management ready"
  fi
  stage="Dunst startup"
  echo "Fluxbox ready"
  dunst_ready=false
  for _ in $(seq 1 30); do
    if kill -0 "$DUNST_PID" 2>/dev/null; then dunst_ready=true; break; fi
    sleep 0.1
  done
  test "$dunst_ready" = true
  pgrep -x dunst >/dev/null
  stage="notification delivery"
  echo "Dunst ready"
  notify-send --app-name="AURIX OS" "Notification smoke test" "Dunst is receiving desktop notifications."
  wmctrl -n 4 >/dev/null 2>&1 || true
  wmctrl -s 0 >/dev/null 2>&1 || true

  "$ROOT/target/debug/aurix-shell" >"$AURIX_SMOKE_TMP/shell.log" 2>&1 &
  SHELL_PID=$!

  shell_ready=false
  for _ in $(seq 1 80); do
    if wmctrl -l 2>/dev/null | grep -Fq "AURIX OS" || xwininfo -root -tree 2>/dev/null | grep -Fq "\"AURIX OS\""; then shell_ready=true; break; fi
    if ! kill -0 "$SHELL_PID" 2>/dev/null; then break; fi
    sleep 0.1
  done
  test "$shell_ready" = true
  stage="fullscreen geometry"
  echo "AuriShell window ready"

  shell_geometry=""
  for _ in $(seq 1 40); do
    while read -r wid desk x y width height host title; do
      if [[ "$title" == "AURIX OS" ]]; then
        shell_geometry="${width}x${height}"
        break
      fi
    done < <(wmctrl -lG 2>/dev/null || true)
    if [[ -z "$shell_geometry" ]]; then
        shell_info="$(xwininfo -name "AURIX OS" 2>/dev/null || true)"
      shell_width="$(printf "%s\\n" "$shell_info" | sed -n "/Width:/s/.*Width: *//p")"
      shell_height="$(printf "%s\\n" "$shell_info" | sed -n "/Height:/s/.*Height: *//p")"
      if [[ -n "$shell_width" && -n "$shell_height" ]]; then
        shell_geometry="${shell_width}x${shell_height}"
      fi
    fi
    [[ "$shell_geometry" == "1280x800" ]] && break
    sleep 0.1
  done
  test "$shell_geometry" = "1280x800"
  stage="Files application startup"
  echo "AuriShell fullscreen: $shell_geometry"

  "$ROOT/target/debug/aurix-apps" gui files >"$AURIX_SMOKE_TMP/files.log" 2>&1 &
  APP_PID=$!

  files_ready=false
  for _ in $(seq 1 80); do
    if wmctrl -l 2>/dev/null | grep -Fq "AURIFILES" || xwininfo -root -tree 2>/dev/null | grep -Fq "\"AURIFILES"; then files_ready=true; break; fi
    if ! kill -0 "$APP_PID" 2>/dev/null; then break; fi
    sleep 0.1
  done
  test "$files_ready" = true
  stage="independent app windows"
  echo "Files window ready"

  # The shell and file manager must be independent, visible X11 windows.
  window_count="$( (wmctrl -l 2>/dev/null || xwininfo -root -tree 2>/dev/null) | grep -E "AURIX OS|AURIFILES" | wc -l)"
  test "$window_count" -ge 2
'
