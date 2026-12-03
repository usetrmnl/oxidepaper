# OxidePaper vs LaraPaper benchmark

This compares OxidePaper with [LaraPaper](https://github.com/usetrmnl/larapaper) in Docker, on the same host with the same limits (2 CPUs, 1 GB per container). The apps run one at a time, each on fresh volumes.

```shell
docker build -t bench/oxidepaper .
docker build -t bench/larapaper ../larapaper
bench/run.sh                                  # everything, ~25 min
bench/run.sh --phase render,display --iterations 5
bench/run.sh --phase report --out bench/results/<run>   # rebuild report.md from raw.json
```

Results go to `bench/results/<date-time>/`: `report.md`, `raw.json` (every sample), the rendered images, and image layer and process listings. To test other images, set `OXIDE_IMAGE` / `LARA_IMAGE`. To change the limits, set `BENCH_CPUS` / `BENCH_MEMORY`. Requires bash, curl, jq, perl and Docker. Everything else runs in the `tools` sidecar or the `oha` image.

## What is measured

| Phase | How |
|---|---|
| `size` | `docker image inspect` size, and `docker save \| gzip` as an approximate pull size. |
| `startup` | From `docker compose up` on empty volumes to the first 200 on `/up`, migrations included. Median of 5. |
| `memory` | Idle: 60 s after start, median of 10 samples. Peaks are sampled every ~200 ms during the other phases. Memory is what `docker stats` shows (cgroup `memory.current` minus inactive page cache). OxidePaper's figure sums its app and scheduler containers. |
| `render` | Pipeline only, in-process: Liquid → HTML → Chrome → e-paper image, 3 warm-ups + 20 runs per fixture. OxidePaper uses `oxidepaper bench:render`; LaraPaper uses `seed/lara-render.php` through tinker. |
| `display` | End-to-end `GET /api/display` from a seeded device. Cold: the image cache is cleared before each request (outside the timed window). Warm: cache hit. |
| `http` | `oha` on warm `/api/display` for 30 s, at concurrency 1 and 10. |

The fixtures (`fixtures/*.liquid` with `fixtures/data.json`) are static Liquid recipes, rendered for the 2-bit OG (`og_plus`, 800×480). Both apps render Liquid with `trmnl-liquid-cli`. The report puts the two outputs side by side, with a pixel diff.

