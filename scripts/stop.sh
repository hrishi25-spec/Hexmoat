#!/usr/bin/env bash
# Stop only Security Hub instances launched from this checkout on Linux.
set -euo pipefail

ROOT=$(cd -P -- "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.." && pwd)
# shellcheck source=scripts/runtime.sh
source "$ROOT/scripts/runtime.sh"
[[ -d /proc/self ]] || { echo "Stopping Security Hub requires Linux /proc." >&2; exit 1; }

# Match the interpreter and the exact script argument. Shell commands that
# mention run.sh, including a shell invoking this script, must be left alone.
is_launcher() {
  local dir=/proc/$1
  local -a args
  [[ -O $dir && $dir/cwd -ef $ROOT && $dir/exe -ef $BASH ]] || return 1
  mapfile -d '' -t args 2>/dev/null < "$dir/cmdline" || return 1
  [[ ${args[1]:-} == "$ROOT/scripts/run.sh" ]]
}

# A launcher may have crashed. Both server binaries and Vite get a
# checkout-specific marker from run.sh, including CARGO_TARGET_DIR builds.
# A manually started server, another Vite session and Vitest have no marker.
is_service() {
  local dir=/proc/$1 exe
  local -a args
  [[ -O $dir && ( $dir/cwd -ef $ROOT || $dir/cwd -ef $ROOT/web ) ]] || return 1
  if hub_vite_worker "$1"; then return 0; fi
  exe=$(readlink "$dir/exe" 2>/dev/null) || return 1
  case ${exe%" (deleted)"} in
    */vulnwatch-server) [[ $dir/cwd -ef $ROOT ]] || return 1 ;;
    */node)
      [[ $dir/cwd -ef $ROOT/web ]] || return 1
      mapfile -d '' -t args 2>/dev/null < "$dir/cmdline" || return 1
      [[ ${args[1]:-} == ./node_modules/.bin/vite ]] || return 1 ;;
    *) return 1 ;;
  esac
  grep -Fzxq -- "SECURITY_HUB_RUN=$ROOT:$1" "$dir/environ" 2>/dev/null
}

# Recheck identity before each signal. Only the launcher manages a process
# group, and only the private group it created for its own frontend.
stopped=0
stop_owned() {
  local matches=$1 dir pid sig deadline
  local -a pids=() remaining
  for dir in /proc/[0-9]*; do
    pid=${dir#/proc/}
    if "$matches" "$pid"; then pids+=("$pid"); fi
  done
  (( ${#pids[@]} )) || return 0
  stopped=1

  for sig in TERM KILL; do
    for pid in "${pids[@]}"; do
      if "$matches" "$pid"; then
        kill -s "$sig" "$pid" 2>/dev/null || true
      fi
    done
    deadline=$((SECONDS + 5))
    while (( SECONDS < deadline )); do
      remaining=()
      for pid in "${pids[@]}"; do
        if "$matches" "$pid"; then remaining+=("$pid"); fi
      done
      (( ${#remaining[@]} )) || return 0
      pids=("${remaining[@]}")
      sleep 0.1
    done
  done
  echo "Failed to stop Security Hub processes: ${pids[*]}" >&2
  exit 1
}

stop_owned is_launcher
stop_owned is_service
if (( stopped )); then
  echo "Stopped Security Hub."
else
  echo "Security Hub is not running."
fi

# Port checks are informational only. A listener is never proof of ownership.
if command -v ss >/dev/null 2>&1; then
  bind=$(hub_bind_addr)
  backend_port=3000
  if [[ $bind =~ :([0-9]{1,5})$ ]]; then backend_port=$((10#${BASH_REMATCH[1]})); fi
  listeners=$(ss -ltn 2>/dev/null | awk 'NR > 1 { print $4 }' || true)
  for port in "$backend_port" 4173 5173; do
    if grep -q ":$port\$" <<< "$listeners"; then
      echo "Note: port $port is still in use by another process (left untouched)."
    fi
  done
fi
