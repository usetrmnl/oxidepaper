# shellcheck shell=bash
# Helpers for run.sh. Every measurement is appended to $OUT/raw.jsonl as one JSON object.

BENCH_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
FIXTURES=(simple dashboard)
OHA_IMAGE=${OHA_IMAGE:-ghcr.io/hatoo/oha:latest}
NETWORK=paperbench_default

dc() { docker compose -f "$BENCH_DIR/compose.yaml" --profile oxide --profile lara "$@"; }
tools() { dc exec -T tools bash -c "$1"; }
now() { perl -MTime::HiRes=time -e 'printf "%.3f", time'; }
log() { printf '\033[1;34m==>\033[0m %s\n' "$*" >&2; }

record() { jq -cn "$@" >>"$OUT/raw.jsonl"; }

app_url() { case $1 in oxide) echo http://oxide-app:8000 ;; lara) echo http://lara-app:8080 ;; esac; }
app_services() { case $1 in oxide) echo "oxide-app oxide-scheduler" ;; lara) echo "lara-app" ;; esac; }
app_containers() { for service in $(app_services "$1"); do dc ps -q "$service"; done; }

# Fixture n (1-based) is served by device n in both apps.
device_headers() { echo "-H 'ID: AA:BB:CC:00:00:0$1' -H 'Access-Token: bench-key-$1'"; }

# The bench volume carries fixtures and seed scripts into the containers (bind mounts need Docker file sharing).
start_tools() {
  dc up -d --build tools >/dev/null 2>&1
  tools 'rm -rf /bench/fixtures /bench/seed && mkdir -p /bench/out/images'
  dc cp "$BENCH_DIR/fixtures" tools:/bench/fixtures >/dev/null 2>&1
  dc cp "$BENCH_DIR/seed" tools:/bench/seed >/dev/null 2>&1
}

# Blocks until /up answers 200; prints the seconds it took.
wait_up() {
  local app=$1 started=$2
  tools "until curl -fs -o /dev/null $(app_url "$app")/up; do sleep 0.1; done"
  echo "$(now) - $started" | bc
}

# Fresh volumes, app started, /up answering.
fresh_start() {
  local app=$1
  stop_apps
  dc rm -sfv >/dev/null 2>&1 || true
  docker volume rm -f paperbench_oxide-storage paperbench_lara-db paperbench_lara-images >/dev/null
  local started services
  read -ra services <<<"$(app_services "$app")"
  started=$(now)
  # The app creates its volumes first, so Docker seeds them from the image with the right owner.
  dc up -d --no-deps "${services[0]}" >/dev/null 2>&1
  dc up -d tools >/dev/null 2>&1
  wait_up "$app" "$started"
  # The scheduler waits on a Docker healthcheck (30 s interval), so start it after timing startup.
  if ((${#services[@]} > 1)); then dc up -d --no-deps "${services[@]:1}" >/dev/null 2>&1; fi
}

stop_apps() { dc stop oxide-app oxide-scheduler lara-app >/dev/null 2>&1 || true; }

seed() {
  case $1 in
    oxide)
      tools 'sqlite3 /oxide-storage/app/database.sqlite < /bench/seed/oxide.sql'
      ;;
    lara)
      dc exec -T lara-app php artisan tinker --execute="require '/bench/seed/lara.php';" >&2
      ;;
  esac
}

# Bytes in use by the app's containers, summed: cgroup v2 memory.current minus inactive page cache,
# which is what `docker stats` reports.
mem_current() {
  local total=0 id
  for id in $(app_containers "$1"); do
    total=$((total + $(docker exec "$id" sh -c \
      'echo $(( $(cat /sys/fs/cgroup/memory.current) - $(grep "^inactive_file " /sys/fs/cgroup/memory.stat | cut -d" " -f2) ))')))
  done
  echo "$total"
}

# Background sampler: writes summed memory.current every ~200 ms to $1 until killed.
mem_sampler_start() {
  local app=$1 file=$2
  : >"$file"
  (while :; do mem_current "$app" >>"$file" 2>/dev/null; sleep 0.2; done) &
  SAMPLER_PID=$!
  disown "$SAMPLER_PID"
  trap 'kill "$SAMPLER_PID" 2>/dev/null || true' EXIT
}
mem_sampler_stop() {
  kill "$SAMPLER_PID" 2>/dev/null || true
  sort -n "$1" | tail -1
}

# Clears the rendered-image cache so the next /api/display renders again. Runs outside timed windows.
invalidate() {
  case $1 in
    oxide) tools 'rm -rf /oxide-storage/app/public/screens' ;;
    lara) tools "sqlite3 /lara-db/database.sqlite 'UPDATE plugins SET current_image = NULL; UPDATE devices SET current_screen_image = NULL;'" ;;
  esac
}

# One /api/display request for fixture n; prints "<seconds> <image_url>". Fails unless status is 0.
display() {
  local app=$1 n=$2
  tools "curl -fsS -o /tmp/display.json -w '%{time_total}' $(device_headers "$n") $(app_url "$app")/api/display \
    && printf ' ' && jq -er 'select(.status == 0) | .image_url' /tmp/display.json"
}

# Summary statistics of a JSON array of numbers.
STATS='sort as $s | ($s | length) as $n
  | {n: $n, min: $s[0], median: (if $n % 2 == 1 then $s[($n - 1) / 2] else ($s[$n / 2 - 1] + $s[$n / 2]) / 2 end),
     p95: $s[(($n * 0.95) | ceil) - 1], max: $s[-1], mean: (add / $n)}'
