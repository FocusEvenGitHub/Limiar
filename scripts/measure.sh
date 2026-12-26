#!/usr/bin/env bash
# Mede inicialização, memória e CPU do executável Linux. Uso: docker compose exec -T dev scripts/measure.sh
# A janela roda num display virtual, sem GPU: serve para comparar versões, não para prever o Windows.
set -euo pipefail
# Sessão D-Bus própria: sem ela, cada abertura deixa um dbus-daemon órfão.
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || exec dbus-run-session -- "$0" "$@"
bin=${1:-target/release/limiar}
runs=${RUNS:-5} idle=${IDLE:-15}
export XDG_DATA_HOME=$(mktemp -d) XDG_CACHE_HOME=${XDG_CACHE_HOME:-/cache/home/.cache} DISPLAY=:98
log=$(mktemp)
Xvfb :98 -screen 0 1280x800x24 >/dev/null 2>&1 & xvfb=$!
trap 'kill $xvfb 2>/dev/null || true; rm -rf "$XDG_DATA_HOME" "$log"' EXIT
sleep 1

tree() { local p; echo "$1"; for p in $(pgrep -P "$1" || true); do tree "$p"; done; }
ticks() { local t=0 p; for p in $(tree "$1"); do t=$((t + $(awk '{print $14+$15}' "/proc/$p/stat" 2>/dev/null || echo 0))); done; echo $t; }

for i in $(seq "$runs"); do
  "$bin" >"$log" 2>/dev/null & pid=$!
  for _ in $(seq 100); do grep -q startup_ms "$log" && break; sleep .1; done
  grep startup_ms "$log" || { echo "a janela não ficou pronta em 10 s" >&2; kill $pid; exit 1; }
  if [ "$i" = "$runs" ]; then
    sleep 5
    before=$(ticks $pid); sleep "$idle"; after=$(ticks $pid)
    echo "cpu_ociosa_pct=$(awk -v d=$((after - before)) -v s="$idle" -v hz="$(getconf CLK_TCK)" 'BEGIN{printf "%.2f", d/hz/s*100}')"
    pss=0; for p in $(tree $pid); do pss=$((pss + $(awk '/^Pss:/{print $2}' "/proc/$p/smaps_rollup" 2>/dev/null || echo 0))); done
    echo "memoria_pss_mb=$((pss / 1024))"
    [ -n "${SHOT:-}" ] && import -window root "$SHOT"
  fi
  kill $pid; wait $pid 2>/dev/null || true
done
