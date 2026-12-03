#!/usr/bin/env bash
# Builds report.md from a results directory's raw.json: bench/report.sh bench/results/<run>
set -euo pipefail
source "$(dirname "$0")/lib.sh"

OUT=$1
RAW=$OUT/raw.json

q() { jq -r "def stats: $STATS; def mb: if . == null then null else . / 1048576 * 10 | round / 10 end; def ms: if . == null then null else . * 10 | round / 10 end;
  def ratio(a; b): if a == null or b == null or a == 0 then \"–\" else ((b / a * 100 | round) / 100 | tostring) + \"×\" end;
  def cell: if . == null then \"–\" else tostring end; $1" "$RAW"; }

{
  echo "# OxidePaper vs LaraPaper benchmark"
  echo
  q '.[] | select(.metric == "environment") |
    "- Date: \(.date)\n- Host: \(.host)\n- Docker: \(.docker) (VM: \(.vm))\n- Limits: \(.limits)\n- OxidePaper: `\(.oxide_sha)` · LaraPaper: `\(.lara_sha)`"'
  echo
  echo "Ratio = LaraPaper ÷ OxidePaper (above 1× means OxidePaper is smaller or faster)."

  echo
  echo "## Image size"
  echo
  echo "| | OxidePaper | LaraPaper | Ratio |"
  echo "|---|---:|---:|---:|"
  q 'def get(app): map(select(.metric == "image_size" and .app == app))[0];
    get("oxide") as $o | get("lara") as $l | select($o or $l) |
    "| Uncompressed (MB) | \($o.bytes | mb | cell) | \($l.bytes | mb | cell) | \(ratio($o.bytes; $l.bytes)) |",
    "| gzip, ≈ pull size (MB) | \($o.gzip_bytes | mb | cell) | \($l.gzip_bytes | mb | cell) | \(ratio($o.gzip_bytes; $l.gzip_bytes)) |"'

  echo
  echo "## Startup (empty volume → first 200 on /up, includes migrations)"
  echo
  echo "| | OxidePaper | LaraPaper | Ratio |"
  echo "|---|---:|---:|---:|"
  q 'def get(app): map(select(.metric == "startup_s" and .app == app))[0].samples | if . then stats else null end;
    get("oxide") as $o | get("lara") as $l | select($o or $l) |
    "| Median (s) | \($o.median | cell) | \($l.median | cell) | \(ratio($o.median; $l.median)) |",
    "| Max (s) | \($o.max | cell) | \($l.max | cell) | \(ratio($o.max; $l.max)) |"'

  echo
  echo "## Memory (as \`docker stats\` reports it; OxidePaper = app + scheduler containers)"
  echo
  echo "| | OxidePaper (MB) | LaraPaper (MB) | Ratio |"
  echo "|---|---:|---:|---:|"
  q 'def one(m; app): map(select(.metric == m and .app == app))[0];
    def row(name; o; l): "| \(name) | \(o | mb | cell) | \(l | mb | cell) | \(ratio(o; l)) |";
    (one("memory_idle"; "oxide").samples | if . then stats.median else null end) as $oi |
    (one("memory_idle"; "lara").samples | if . then stats.median else null end) as $li |
    select($oi or $li or one("memory_lifetime_peak"; "oxide") or one("memory_lifetime_peak"; "lara")) |
    row("Idle (median)"; $oi; $li),
    row("Peak during pipeline render"; one("memory_render_peak"; "oxide").bytes; one("memory_render_peak"; "lara").bytes),
    row("Peak during /api/display"; one("memory_display_peak"; "oxide").bytes; one("memory_display_peak"; "lara").bytes),
    row("Peak during HTTP load (c=10)"; (map(select(.metric == "http" and .app == "oxide" and .concurrency == 10))[0].memory_peak);
        (map(select(.metric == "http" and .app == "lara" and .concurrency == 10))[0].memory_peak)),
    row("Peak before HTTP phase (cgroup memory.peak, incl. page cache)"; one("memory_lifetime_peak"; "oxide").bytes; one("memory_lifetime_peak"; "lara").bytes)'

  echo
  echo "## Rendering: pipeline only (in-process, per render, ms)"
  echo
  echo "Liquid → HTML → Chrome screenshot → e-paper image, timed inside each app. No HTTP, no process boot."
  echo
  echo "| Fixture | Stage | OxidePaper median | p95 | LaraPaper median | p95 | Ratio (median) |"
  echo "|---|---|---:|---:|---:|---:|---:|"
  q 'map(select(.metric == "render_pipeline")) | group_by(.fixture)[] |
    (map(select(.app == "oxide"))[0].samples) as $o | (map(select(.app == "lara"))[0].samples) as $l |
    .[0].fixture as $f |
    ("html_ms", "rasterize_ms", "total_ms") as $k |
    ($o | if . then map(.[$k]) | stats else null end) as $os | ($l | if . then map(.[$k]) | stats else null end) as $ls |
    "| \($f) | \($k | rtrimstr("_ms")) | \($os.median | ms | cell) | \($os.p95 | ms | cell) | \($ls.median | ms | cell) | \($ls.p95 | ms | cell) | \(ratio($os.median; $ls.median)) |"'

  echo
  echo "## Rendering: end-to-end GET /api/display (ms)"
  echo
  echo "Cold = the image cache is cleared before each request, so the request renders. Warm = cache hit."
  echo
  echo "| Fixture | | OxidePaper median | p95 | LaraPaper median | p95 | Ratio (median) |"
  echo "|---|---|---:|---:|---:|---:|---:|"
  q 'map(select(.metric == "render_display")) | group_by(.fixture)[] |
    map(select(.app == "oxide"))[0] as $o | map(select(.app == "lara"))[0] as $l | .[0].fixture as $f |
    ("cold_ms", "warm_ms") as $k |
    ($o[$k] | if . then stats else null end) as $os | ($l[$k] | if . then stats else null end) as $ls |
    "| \($f) | \($k | rtrimstr("_ms")) | \($os.median | ms | cell) | \($os.p95 | ms | cell) | \($ls.median | ms | cell) | \($ls.p95 | ms | cell) | \(ratio($os.median; $ls.median)) |"'

  echo
  echo "## HTTP throughput: warm GET /api/display (oha)"
  echo
  echo "| Concurrency | | OxidePaper | LaraPaper | Ratio |"
  echo "|---:|---|---:|---:|---:|"
  q 'map(select(.metric == "http")) | group_by(.concurrency)[] |
    map(select(.app == "oxide"))[0] as $o | map(select(.app == "lara"))[0] as $l | .[0].concurrency as $c |
    "| \($c) | req/s | \($o.rps | ms | cell) | \($l.rps | ms | cell) | \(ratio($l.rps; $o.rps)) |",
    "| \($c) | p50 (ms) | \($o.p50_ms | ms | cell) | \($l.p50_ms | ms | cell) | \(ratio($o.p50_ms; $l.p50_ms)) |",
    "| \($c) | p99 (ms) | \($o.p99_ms | ms | cell) | \($l.p99_ms | ms | cell) | \(ratio($o.p99_ms; $l.p99_ms)) |",
    "| \($c) | status codes | \($o.status | tojson? | cell) | \($l.status | tojson? | cell) | |"'

  echo
  echo "## Rendered output"
  echo
  echo "| Fixture | OxidePaper | LaraPaper | Differing pixels (AE) |"
  echo "|---|---|---|---:|"
  q '.[] | select(.metric == "image_compare") | "| \(.fixture) | \(.oxide) | \(.lara) | \(.differing_pixels) |"'
  echo
  echo "The diff fades the OxidePaper render and paints every pixel that differs from LaraPaper red."
  echo
  for fixture in "${FIXTURES[@]}"; do
    if [[ -f $OUT/images/oxide-$fixture.png || -f $OUT/images/lara-$fixture.png ]]; then
      echo "**$fixture**: OxidePaper · LaraPaper · diff"
      echo
      echo "![oxide $fixture](images/oxide-$fixture.png) ![lara $fixture](images/lara-$fixture.png) ![diff $fixture](images/diff-$fixture.png)"
      echo
    fi
  done

} >"$OUT/report.md"
