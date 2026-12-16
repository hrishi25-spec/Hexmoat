#!/usr/bin/env bash
# Linux smoke test. Use private stub services, no listeners, database or feeds.
set -euo pipefail
repo=$(cd -P -- "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
work=$(mktemp -d)
root="$work/Security Hub"
decoy=
cleanup() {
  if [[ -x $root/stop.sh ]]; then "$root/stop.sh" >/dev/null; fi
  if [[ -n $decoy ]]; then
    kill -TERM "$decoy" 2>/dev/null || true
    wait "$decoy" 2>/dev/null || true
  fi
  rm -rf -- "$work"
}
trap cleanup EXIT
unset BIND_ADDR DATABASE_URL CARGO_TARGET_DIR DISPLAY WAYLAND_DISPLAY
mkdir -p "$root"/{scripts,target/debug,web/node_modules/.bin} "$work/bin"
cp "$repo"/{run,stop}.sh "$root/"
cp "$repo"/scripts/{run,stop,runtime}.sh "$root/scripts/"
cd "$work"
export PATH="$work/bin:$PATH"
printf 'export BIND_ADDR="[::1]:3100" # first wins\nBIND_ADDR=127.0.0.1:3200\n' > "$root/.env"

printf '#!/usr/bin/env bash\nexit 0\n' > bin/cargo
printf '#!/usr/bin/env bash\necho 200\n' > bin/curl
cat > bin/ss <<'EOF'
#!/usr/bin/env bash
echo 'State Recv-Q Send-Q Local'
if [[ ${LISTENER:-} == 1 ]]; then echo 'LISTEN 0 1 [::1]:3100'; fi
EOF
printf '#!/usr/bin/env bash\nexec sleep 30\n' > "$root/target/debug/vulnwatch-server"
cat > "$root/web/node_modules/.bin/vite" <<'EOF'
#!/usr/bin/env node
const worker = require("node:child_process").spawn("sleep", ["30"], { stdio: "ignore" });
require("node:fs").writeFileSync("pids", process.pid + " " + worker.pid + "\n");
EOF
chmod +x bin/* "$root/target/debug/vulnwatch-server" "$root/web/node_modules/.bin/vite"

start() {
  : > "$root/web/pids"
  "$root/run.sh" dev > run.log 2>&1 &
  launcher=$!
  for _ in {1..100}; do
    if [[ -s $root/web/pids ]] && grep -Fq 'API: http://[::1]:3100' run.log; then
      read -r vite worker < "$root/web/pids"
      return
    fi
    sleep 0.05
  done
  cat run.log >&2
  exit 1
}

wait_for_exit() {
  local rc=0
  wait "$launcher" || rc=$?
  [[ $rc == "$1" ]] || { cat run.log >&2; exit 1; }
  for pid in "$vite" "$worker"; do
    if [[ -e /proc/$pid/stat ]] && ! grep -q ') Z ' "/proc/$pid/stat" 2>/dev/null && kill -0 "$pid" 2>/dev/null; then
      echo "Service process $pid survived shutdown" >&2
      exit 1
    fi
  done
}

# Even a tagged Node process in the same directory must have the Vite entry point.
( cd "$root/web" && SECURITY_HUB_RUN="$root:$BASHPID" exec node -e 'setTimeout(() => {}, 30000)' vitest ) &
decoy=$!
start
LISTENER=1 "$root/stop.sh" > stop.log
grep -Fq 'port 3100 is still in use' stop.log
wait_for_exit 143
kill -0 "$decoy"

# Simulate Vite crashing before its worker. The launcher must clean up the group.
start
kill -TERM "$vite"
wait_for_exit 1
"$root/scripts/stop.sh" > stop.log
grep -Fq 'Security Hub is not running.' stop.log
kill -0 "$decoy"
echo "Launcher lifecycle checks passed."
