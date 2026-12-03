#!/usr/bin/env bash
# Benchmarks OxidePaper against LaraPaper in Docker. See bench/README.md.
#   bench/run.sh [--phase all|size|startup|memory|render|display|http|report] [--iterations N] [--apps "oxide lara"]
set -euo pipefail
source "$(dirname "$0")/lib.sh"

PHASES=all
ITERATIONS=20
WARMUP=3
STARTUP_RUNS=5
HTTP_DURATION=30s
APPS="oxide lara"
OUT=""

while (($#)); do
  case $1 in
    --phase) PHASES=$2; shift 2 ;;
    --iterations) ITERATIONS=$2; shift 2 ;;
    --warmup) WARMUP=$2; shift 2 ;;
    --startup-runs) STARTUP_RUNS=$2; shift 2 ;;
    --http-duration) HTTP_DURATION=$2; shift 2 ;;
    --apps) APPS=$2; shift 2 ;;
    --out) OUT=$2; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
done

OUT=${OUT:-$BENCH_DIR/results/$(date +%Y-%m-%d-%H%M)}
mkdir -p "$OUT/images"
touch "$OUT/raw.jsonl"
wants() { [[ $PHASES == all || ",$PHASES," == *",$1,"* ]]; }
image_of() { case $1 in oxide) echo "${OXIDE_IMAGE:-bench/oxidepaper}" ;; lara) echo "${LARA_IMAGE:-bench/larapaper}" ;; esac; }

environment() {
  record --arg host "$(sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -m)" \
    --arg docker "$(docker version --format '{{.Server.Version}} {{.Server.Os}}/{{.Server.Arch}}')" \
    --arg vm "$(docker info --format '{{.NCPU}} CPUs, {{.MemTotal}} bytes')" \
    --arg oxide "$(git -C "$BENCH_DIR/.." rev-parse --short HEAD)$(git -C "$BENCH_DIR/.." diff --quiet || echo -dirty)" \
    --arg lara "$(git -C "$BENCH_DIR/../../larapaper" rev-parse --short HEAD 2>/dev/null || echo unknown)" \
    --arg limits "${BENCH_CPUS:-2} CPUs, ${BENCH_MEMORY:-1g} per container" \
    '{metric: "environment", host: $host, docker: $docker, vm: $vm, oxide_sha: $oxide, lara_sha: $lara, limits: $limits, date: (now | todate)}'
}

phase_size() {
  local app=$1 image size gz
  image=$(image_of "$app")
  log "$app: image size ($image)"
  size=$(docker image inspect -f '{{.Size}}' "$image")
  gz=$(docker save "$image" | gzip -c | wc -c | tr -d ' ')
  docker history --format '{{.Size}}\t{{.CreatedBy}}' "$image" | cut -c1-160 >"$OUT/$app-layers.txt"
  record --arg app "$app" --argjson size "$size" --argjson gz "$gz" '{metric: "image_size", app: $app, bytes: $size, gzip_bytes: $gz}'
}

phase_startup() {
  local app=$1 samples=()
  for ((i = 1; i <= STARTUP_RUNS; i++)); do
    samples+=("$(fresh_start "$app")")
    log "$app: startup run $i: ${samples[${#samples[@]}-1]} s"
  done
  record --arg app "$app" --argjson s "$(printf '%s\n' "${samples[@]}" | jq -s .)" '{metric: "startup_s", app: $app, samples: $s}'
}

phase_idle_memory() {
  local app=$1 samples=()
  log "$app: idle memory (60 s settle, then 10 samples)"
  sleep "${IDLE_SETTLE:-60}"
  for ((i = 0; i < 10; i++)); do samples+=("$(mem_current "$app")"); sleep 1; done
  record --arg app "$app" --argjson s "$(printf '%s\n' "${samples[@]}" | jq -s .)" '{metric: "memory_idle", app: $app, samples: $s}'
  dc ps --format '{{.Service}}' | grep -q . && for id in $(app_containers "$app"); do docker top "$id" -o pid,rss,args; done >"$OUT/$app-processes.txt" 2>/dev/null || true
}

phase_render() {
  local app=$1 n fixture save lines peak
  mem_sampler_start "$app" "$OUT/$app-render-mem.txt"
  for n in 1 2; do
    fixture=${FIXTURES[$((n - 1))]}
    log "$app: pipeline render $fixture ($WARMUP warm-up + $ITERATIONS)"
    case $app in
      oxide)
        lines=$(dc exec -T oxide-app /app/oxidepaper bench:render "$n" --device "$n" \
          --iterations "$ITERATIONS" --warmup "$WARMUP" --save "/app/storage/bench-$fixture.png" | grep '^{')
        tools "cp /oxide-storage/bench-$fixture.png /bench/out/images/oxide-$fixture.png"
        ;;
      lara)
        save=/var/www/html/storage/app/public/images/generated/bench-$fixture.png
        lines=$(dc exec -T -e BENCH_DEVICE="$n" -e BENCH_ITERATIONS="$ITERATIONS" -e BENCH_WARMUP="$WARMUP" -e BENCH_SAVE="$save" \
          lara-app php artisan tinker --execute="require '/bench/seed/lara-render.php';" | grep '^{')
        tools "cp /lara-images/bench-$fixture.png /bench/out/images/lara-$fixture.png"
        ;;
    esac
    record --arg app "$app" --arg fixture "$fixture" --argjson s "$(jq -s . <<<"$lines")" \
      '{metric: "render_pipeline", app: $app, fixture: $fixture, samples: $s}'
  done
  peak=$(mem_sampler_stop "$OUT/$app-render-mem.txt")
  record --arg app "$app" --argjson peak "$peak" '{metric: "memory_render_peak", app: $app, bytes: $peak}'
}

phase_display() {
  local app=$1 n fixture result cold=() warm=() urls=() peak
  mem_sampler_start "$app" "$OUT/$app-display-mem.txt"
  for n in 1 2; do
    fixture=${FIXTURES[$((n - 1))]}
    cold=() warm=() urls=()
    log "$app: /api/display $fixture cold x$ITERATIONS"
    for ((i = 0; i < WARMUP + ITERATIONS; i++)); do
      invalidate "$app"
      result=$(display "$app" "$n")
      if ((i >= WARMUP)); then cold+=("${result%% *}"); urls+=("${result#* }"); fi
    done
    log "$app: /api/display $fixture warm x$ITERATIONS"
    for ((i = 0; i < WARMUP + ITERATIONS; i++)); do
      result=$(display "$app" "$n")
      if ((i >= WARMUP)); then warm+=("${result%% *}"); fi
    done
    record --arg app "$app" --arg fixture "$fixture" \
      --argjson cold "$(printf '%s\n' "${cold[@]}" | jq -s 'map(. * 1000)')" \
      --argjson warm "$(printf '%s\n' "${warm[@]}" | jq -s 'map(. * 1000)')" \
      --argjson urls "$(printf '%s\n' "${urls[@]}" | jq -R . | jq -s .)" \
      '{metric: "render_display", app: $app, fixture: $fixture, cold_ms: $cold, warm_ms: $warm, image_urls: $urls}'
  done
  peak=$(mem_sampler_stop "$OUT/$app-display-mem.txt")
  record --arg app "$app" --argjson peak "$peak" '{metric: "memory_display_peak", app: $app, bytes: $peak}'
}

phase_http() {
  local app=$1 concurrency result peak
  if [[ $app == lara ]]; then
    log "lara: restarting with CACHE_STORE=array so the device-api rate limiter doesn't answer 429"
    LARA_CACHE_STORE=array dc up -d --no-deps lara-app >/dev/null 2>&1
    wait_up lara "$(now)" >/dev/null
  fi
  display "$app" 1 >/dev/null # make sure the screen is cached
  for concurrency in 1 10; do
    log "$app: oha $HTTP_DURATION at concurrency $concurrency"
    mem_sampler_start "$app" "$OUT/$app-http-$concurrency-mem.txt"
    result=$(docker run --rm --network "$NETWORK" "$OHA_IMAGE" -z "$HTTP_DURATION" -c "$concurrency" --no-tui --output-format json \
      -H 'ID: AA:BB:CC:00:00:01' -H 'Access-Token: bench-key-1' "$(app_url "$app")/api/display")
    peak=$(mem_sampler_stop "$OUT/$app-http-$concurrency-mem.txt")
    record --arg app "$app" --argjson c "$concurrency" --argjson peak "$peak" --argjson r "$result" \
      '{metric: "http", app: $app, concurrency: $c, rps: $r.summary.requestsPerSec, p50_ms: ($r.latencyPercentiles.p50 * 1000),
        p99_ms: ($r.latencyPercentiles.p99 * 1000), status: $r.statusCodeDistribution, errors: $r.errorDistribution, memory_peak: $peak}'
  done
}

phase_compare_images() {
  log "comparing rendered images"
  local fixture
  for fixture in "${FIXTURES[@]}"; do
    local dir=/bench/out/images
    tools "test -f $dir/oxide-$fixture.png && test -f $dir/lara-$fixture.png" || continue
    record --arg fixture "$fixture" \
      --arg oxide "$(tools "magick identify -format '%wx%h %z-bit %k colors %b' $dir/oxide-$fixture.png")" \
      --arg lara "$(tools "magick identify -format '%wx%h %z-bit %k colors %b' $dir/lara-$fixture.png")" \
      --arg ae "$(tools "magick compare -metric AE $dir/oxide-$fixture.png $dir/lara-$fixture.png null: 2>&1 || true")" \
      '{metric: "image_compare", fixture: $fixture, oxide: $oxide, lara: $lara, differing_pixels: $ae}'
    # compare's own diff image keeps the grayscale input format, which turns its red highlights grey.
    tools "magick $dir/oxide-$fixture.png -colorspace sRGB -fill white -colorize 75% \\( +clone -fill red -colorize 100% \\) \\( $dir/oxide-$fixture.png $dir/lara-$fixture.png -compose difference -composite -threshold 0 \\) -compose over -composite -define png:color-type=2 $dir/diff-$fixture.png"
  done
}

run_app() {
  local app=$1
  if wants size; then phase_size "$app"; fi
  if wants startup; then phase_startup "$app"; fi
  if wants memory || wants render || wants display || wants http; then
    log "$app: fresh start + seed"
    fresh_start "$app" >/dev/null
    seed "$app"
    if wants memory; then phase_idle_memory "$app"; fi
    if wants render; then phase_render "$app"; fi
    if wants display; then phase_display "$app"; fi
    # Before the http phase, which recreates LaraPaper's container and so resets memory.peak.
    local peak=0 id
    for id in $(app_containers "$app"); do peak=$((peak + $(docker exec "$id" cat /sys/fs/cgroup/memory.peak))); done
    record --arg app "$app" --argjson peak "$peak" '{metric: "memory_lifetime_peak", app: $app, bytes: $peak}'
    if wants http; then phase_http "$app"; fi
  fi
  stop_apps
}

if [[ $PHASES != report ]]; then
  start_tools
  environment
  for app in $APPS; do run_app "$app"; done
  if wants render; then phase_compare_images; fi
  dc cp tools:/bench/out/images/. "$OUT/images/" >/dev/null 2>&1 || true
  dc down -v >/dev/null 2>&1 || true
fi

jq -s . "$OUT/raw.jsonl" >"$OUT/raw.json"
"$BENCH_DIR/report.sh" "$OUT"
log "report: $OUT/report.md"
