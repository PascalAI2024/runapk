#!/bin/sh
# Time cold and warm starts. Usage: tools/bench.sh <rounds>   (prints one CSV row per start)
# "ms" runs from the command being typed until Android answers questions about its apps.
set -eu
exe=${RUNAPK:-target/release/runapk}
export RUNAPK_HEADLESS=1
now() { perl -MTime::HiRes=time -e 'printf "%d", time * 1000'; }
timed() { # timed <label> <arguments...>
  label=$1; shift
  a=$(now); "$exe" "$@" > /dev/null; b=$(now)
  echo "$label,$((b - a))"
}
"$exe" stop > /dev/null
i=0
while [ "$i" -lt "${1:-3}" ]; do
  timed cold start --cold; sleep 20
  timed stop stop
  timed warm start; sleep 5
  timed open open com.android.settings
  "$exe" stop > /dev/null
  i=$((i + 1))
done
