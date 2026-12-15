#!/usr/bin/env bash
# Installs MedScale from the actual Linux .deb on a disposable Ubuntu runner,
# runs real lifecycle checks (first launch, idle network egress across app & WebKit
# child processes, normal shutdown, SIGKILL crash + restart, reinstall preserving
# user workspace, uninstall) and audits WebKitGTK/XDG storage + positive control.
set -euo pipefail
[ "${GITHUB_ACTIONS:-}" = "true" ] && [ "${RUNNER_ENVIRONMENT:-}" = "github-hosted" ] || {
  echo "disposable GitHub-hosted runner required"
  exit 2
}
command -v ss >/dev/null 2>&1 || { echo "ss required for fail-closed network egress check"; exit 1; }
command -v Xvfb >/dev/null 2>&1 || { echo "Xvfb required"; exit 1; }

release_root="$1"
report_txt="$2"
report_json="${report_txt%.txt}.json"
identifier="org.medscale.desktop.preview"
mkdir -p "$(dirname "$report_txt")/screens"
: > "$report_txt"
say() { echo "$*" | tee -a "$report_txt"; }

host_machine="$(uname -m)"
case "$host_machine" in
  x86_64) report_arch="x64" ;;
  aarch64|arm64) report_arch="arm64" ;;
  *) report_arch="$host_machine" ;;
esac

manifest_json="$release_root/package-manifest.json"
[ -f "$manifest_json" ] || { echo "missing $manifest_json"; exit 1; }

read -r source_sha expected_sha rel_deb < <(
  python3 - "$manifest_json" <<'PY'
import json, sys
m = json.load(open(sys.argv[1], encoding="utf-8-sig"))
print(m["source_sha"], m["installer"]["sha256"], m["installer"]["path"])
PY
)
deb_path="$(realpath "$release_root/$rel_deb")"
[ -f "$deb_path" ] || { echo "missing $deb_path"; exit 1; }
actual_sha="$(sha256sum "$deb_path" | awk '{print $1}')"
[ "$actual_sha" = "$expected_sha" ] || { echo "DEB SHA mismatch: $actual_sha != $expected_sha"; exit 1; }
say "ARCH=$host_machine"
say "DEB_SHA256=$actual_sha"
say "DEB_VERIFY=PASS"

pkg_name="$(dpkg-deb --field "$deb_path" Package | tr -d '[:space:]')"
if dpkg-query -W -f '${Status}' "$pkg_name" 2>/dev/null | grep -q 'installed'; then
  echo "$pkg_name already installed; refusing"
  exit 1
fi

sudo apt-get install -y --no-install-recommends "$deb_path"
mapfile -t installed_files < <(dpkg -L "$pkg_name" | while read -r p; do [ -f "$p" ] && echo "$p"; done)
app_bin=""
for f in "${installed_files[@]}"; do
  case "$f" in
    /usr/bin/*) app_bin="$f"; break ;;
  esac
done
[ -n "$app_bin" ] && [ -x "$app_bin" ] || { echo "missing /usr/bin executable after install"; exit 1; }
say "INSTALL=PASS"
say "INSTALLED_BIN=$app_bin"

iso_root="$(mktemp -d)"
export HOME="$iso_root/home"
export XDG_DATA_HOME="$iso_root/xdg_data"
export XDG_CACHE_HOME="$iso_root/xdg_cache"
export XDG_CONFIG_HOME="$iso_root/xdg_config"
export TMPDIR="$iso_root/tmp"
mkdir -p "$HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$XDG_CONFIG_HOME" "$TMPDIR"

xvfb_pid=""
cleanup() {
  if [ -n "${xvfb_pid:-}" ]; then
    kill "$xvfb_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT

display_num=":99"
Xvfb "$display_num" -screen 0 1440x900x24 >"$iso_root/xvfb.log" 2>&1 &
xvfb_pid=$!
for _ in $(seq 1 30); do
  [ -S "/tmp/.X11-unix/X99" ] && break
  sleep 0.5
done
[ -S "/tmp/.X11-unix/X99" ] || { echo "Xvfb socket failed to appear"; cat "$iso_root/xvfb.log" || true; exit 1; }

launch_and_probe() {
  local mode="$1"
  local kill_sig="$2"
  local logfile="$iso_root/launch-${mode}.log"
  local bin_name
  bin_name="$(basename "$app_bin")"

  DISPLAY="$display_num" "$app_bin" >"$logfile" 2>&1 &
  local pid=$!
  sleep 8
  kill -0 "$pid" 2>/dev/null || {
    echo "app PID $pid exited prematurely in mode=$mode"
    tail -n 30 "$logfile" || true
    return 1
  }

  # Inspect the app PID and any user-owned WebKitGTK child processes (WebKitNetworkProcess / WebKitWebProcess).
  local uid_pids_regex="pid=$pid,"
  local wk_pids
  wk_pids="$(pgrep -u "$(id -u)" -f "WebKit" || true)"
  for wp in $wk_pids; do
    uid_pids_regex="${uid_pids_regex}|pid=${wp},"
  done
  local ss_out remote_conns
  ss_out="$(ss -tunap)"
  remote_conns="$({ printf '%s\n' "$ss_out" | grep -E "$uid_pids_regex" | grep -vE '127\.0\.0\.1|\[::1\]' || true; } | wc -l | tr -d ' ')"
  say "IDLE_REMOTE_CONNECTIONS_${mode}=$remote_conns"
  [ "$remote_conns" -eq 0 ] || return 1

  if [ "$mode" = "first" ] && command -v import >/dev/null 2>&1; then
    DISPLAY="$display_num" import -window root "$(dirname "$report_txt")/screens/linux-window.png" 2>/dev/null || true
  fi

  kill "-$kill_sig" "$pid" 2>/dev/null || true
  pkill "-$kill_sig" -u "$(id -u)" -x "$bin_name" 2>/dev/null || true
  pkill "-$kill_sig" -u "$(id -u)" -f "WebKit" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  sleep 2
  say "LIFECYCLE_${mode}=PASS"
}

launch_and_probe "first" "TERM"
launch_and_probe "crash" "KILL"
launch_and_probe "restart" "TERM"

# Run scanner unit suite + clean isolated root audit (fail-closed on truncation, errors, residue, or canaries)
python3 scripts/e2e/test_linux_webview_scan.py -v
scan_json="$iso_root/scan.json"
python3 scripts/e2e/linux-webview-scan.py \
  --root "$XDG_DATA_HOME" \
  --root "$XDG_CACHE_HOME" \
  --root "$XDG_CONFIG_HOME" \
  --root "$HOME/.local/share/webkitgtk" \
  --root "$TMPDIR" \
  --output "$scan_json" \
  --assert-clean

pos_ctrl="$(python3 -c "import json,sys; print('PASS' if json.load(open(sys.argv[1]))['positive_control_pass'] else 'FAIL')" "$scan_json")"
wk_files="$(python3 -c "import json,sys; d=json.load(open(sys.argv[1])); print(sum(d['categories'].values()))" "$scan_json")"
wk_cookies="$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['categories']['cookies'])" "$scan_json")"
wk_salt="$(python3 -c "import json,sys; print(json.load(open(sys.argv[1])).get('webkit_init_salt', 0))" "$scan_json")"
canaries="$(python3 -c "import json,sys; print(json.load(open(sys.argv[1]))['canary_hits'])" "$scan_json")"

say "WEBVIEW_SCAN_POSITIVE_CONTROL=$pos_ctrl"
say "WEBKITGTK_STORAGE_FILES=$wk_files"
say "WEBKITGTK_PERSISTENT_COOKIES=$wk_cookies"
say "WEBKITGTK_INIT_SALT_FILES=$wk_salt"
say "WEBVIEW_CANARY_HITS=$canaries"

# Reinstall preserves user workspace marker, uninstall leaves zero package files
user_data="$XDG_DATA_HOME/$identifier"
mkdir -p "$user_data"
printf 'encrypted-vault-placeholder\n' > "$user_data/workspace.marker"
sudo apt-get install -y --reinstall --no-install-recommends "$deb_path"
[ -f "$user_data/workspace.marker" ] && say "REINSTALL_KEEPS_DATA=PASS" || { say "REINSTALL_KEEPS_DATA=FAIL"; exit 1; }

sudo dpkg -r "$pkg_name"
pkg_residue=0
for f in "${installed_files[@]}"; do
  [ -e "$f" ] && pkg_residue=$((pkg_residue + 1))
done
say "UNINSTALL_RESIDUE=$pkg_residue"
[ "$pkg_residue" -eq 0 ] && say "UNINSTALL=PASS" || { say "UNINSTALL=FAIL"; exit 1; }
[ -f "$user_data/workspace.marker" ] && say "USER_DATA_AFTER_REMOVAL=kept" || say "USER_DATA_AFTER_REMOVAL=none"
say "SIGNING=unsigned"
say "RESULT=PASS"

python3 - "$report_json" "$report_arch" "$source_sha" "$actual_sha" "$scan_json" <<'PY'
import json, sys
out_path, arch, sha, deb_sha, scan_path = sys.argv[1:6]
scan = json.load(open(scan_path, encoding="utf-8"))
report = {
    "platform": "linux",
    "arch": arch,
    "source_sha": sha,
    "installer_sha256": deb_sha,
    "INSTALL": "PASS",
    "LAUNCH": "PASS",
    "CRASH_RECOVERY": "PASS",
    "REINSTALL_KEEPS_DATA": "PASS",
    "UNINSTALL": "PASS",
    "SIGNING": "NOT_GRANTED",
    "egress_check_scope": "app_and_webkit_processes_via_ss",
    "webview_scan_positive_control": "PASS" if scan["positive_control_pass"] else "FAIL",
    "webview_residue": scan,
    "result": "PASS",
}
open(out_path, "w", encoding="utf-8").write(json.dumps(report, indent=2))
PY

rm -rf "$iso_root"
