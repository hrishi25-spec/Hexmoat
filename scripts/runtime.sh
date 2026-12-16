#!/usr/bin/env bash
# Shared by run.sh and stop.sh. ROOT is the physical checkout directory.

# Match dotenvy's first assignment and exported-variable precedence without
# evaluating shell code from .env. Return only the bind address.
hub_bind_addr() {
  local bind=${BIND_ADDR:-}
  if [[ -z $bind && -f "$ROOT/.env" ]]; then
    bind=$(sed -n -E 's/^[[:space:]]*(export[[:space:]]+)?BIND_ADDR[[:space:]]*=[[:space:]]*//p' "$ROOT/.env" |
      sed -n '1p' | tr -d '\r' |
      sed -E "s/[[:space:]]+#.*$//; s/[[:space:]]+$//; s/^'(.*)'\$/\\1/; s/^\"(.*)\"\$/\\1/")
  fi
  printf '%s\n' "${bind:-127.0.0.1:3000}"
}

# If Vite exits before a helper, trust only a surviving member of its
# dedicated session carrying the checkout and the original leader PID.
hub_vite_worker() {
  local pid=$1 expected=${2:-} dir=/proc/$1 stat state group session
  [[ -O $dir && $dir/cwd -ef $ROOT/web ]] || return 1
  IFS= read -r stat 2>/dev/null < "$dir/stat" || return 1
  read -r state _ group session _ <<< "${stat##*) }"
  [[ $state != Z && $pid != "$group" && $group == "$session" ]] || return 1
  [[ -z $expected || $group == "$expected" ]] || return 1
  grep -Fzxq -- "SECURITY_HUB_RUN=$ROOT:$group" "$dir/environ" 2>/dev/null
}
