#!/bin/sh
# Drive a real phone through every command. Needs the SDK; creates and changes ~/.runapk.
set -eu
exe=${RUNAPK:-target/release/runapk}
expect() { # expect <text> <command...>
  want=$1; shift
  got=$("$@" 2>&1) || { echo "FAILED: $*"; echo "$got"; exit 1; }
  case $got in *"$want"*) echo "ok  $* -> $got" ;; *) echo "WRONG: $* gave: $got"; exit 1 ;; esac
}
"$exe" status > /dev/null # writes settings.ini
if [ -n "${CI:-}" ]; then # no graphics card, slow disks
  sed -i.bak 's/^gpu.*/gpu = swiftshader/; s/^boot_timeout_s.*/boot_timeout_s = 1200/' ~/.runapk/settings.ini
fi
"$exe" doctor
expect stopped "$exe" status
expect "Android ready" "$exe" start
expect running "$exe" status
expect "Play Store page is open" "$exe" open instagram
expect opened "$exe" open com.android.settings
expect created "$exe" pin com.android.settings "Phone settings"
expect stopped "$exe" stop
expect "Android ready" "$exe" start
expect stopped "$exe" stop
echo "smoke: all passed"
