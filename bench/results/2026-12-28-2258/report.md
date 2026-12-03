# OxidePaper vs LaraPaper benchmark

- Date: 2026-12-28T21:58:27Z
- Host: Apple M1 Max
- Docker: 29.10.2 linux/arm64 (VM: 10 CPUs, 8214786048 bytes)
- Limits: 2 CPUs, 1g per container
- OxidePaper: `9d81443` · LaraPaper: `83229f6`

Ratio = LaraPaper ÷ OxidePaper (above 1× means OxidePaper is smaller or faster).

## Image size

| | OxidePaper | LaraPaper | Ratio |
|---|---:|---:|---:|
| Uncompressed (MB) | 1036.2 | 2577.5 | 2.49× |
| gzip, ≈ pull size (MB) | 303 | 705.4 | 2.33× |

## Startup (empty volume → first 200 on /up, includes migrations)

| | OxidePaper | LaraPaper | Ratio |
|---|---:|---:|---:|
| Median (s) | 0.482 | 3.644 | 7.56× |
| Max (s) | 0.500 | 3.855 | 7.71× |

## Memory (as `docker stats` reports it; OxidePaper = app + scheduler containers)

| | OxidePaper (MB) | LaraPaper (MB) | Ratio |
|---|---:|---:|---:|
| Idle (median) | 55.8 | 189.1 | 3.39× |
| Peak during pipeline render | 351.1 | 1000.8 | 2.85× |
| Peak during /api/display | 337.3 | 372.9 | 1.11× |
| Peak during HTTP load (c=10) | 90.3 | 243.7 | 2.7× |
| Peak before HTTP phase (cgroup memory.peak, incl. page cache) | 365.3 | 1024 | 2.8× |

## Rendering: pipeline only (in-process, per render, ms)

Liquid → HTML → Chrome screenshot → e-paper image, timed inside each app. No HTTP, no process boot.

| Fixture | Stage | OxidePaper median | p95 | LaraPaper median | p95 | Ratio (median) |
|---|---|---:|---:|---:|---:|---:|
| dashboard | html | 723 | 758.9 | 732.7 | 773.4 | 1.01× |
| dashboard | rasterize | 1326.6 | 1461.1 | 1783.7 | 1831.9 | 1.34× |
| dashboard | total | 2045.1 | 2184.8 | 2514.6 | 2591.2 | 1.23× |
| simple | html | 717.6 | 738.6 | 727.3 | 763.5 | 1.01× |
| simple | rasterize | 1276.3 | 1343.3 | 1778.6 | 1807.9 | 1.39× |
| simple | total | 2000.2 | 2053.5 | 2511.8 | 2556.7 | 1.26× |

## Rendering: end-to-end GET /api/display (ms)

Cold = the image cache is cleared before each request, so the request renders. Warm = cache hit.

| Fixture | | OxidePaper median | p95 | LaraPaper median | p95 | Ratio (median) |
|---|---|---:|---:|---:|---:|---:|
| dashboard | cold | 2061.2 | 2116 | 2532 | 2571.7 | 1.23× |
| dashboard | warm | 1.9 | 2.3 | 11.1 | 13.8 | 5.76× |
| simple | cold | 2068.7 | 2126 | 2567 | 2607.6 | 1.24× |
| simple | warm | 2.1 | 2.5 | 11.3 | 13.4 | 5.43× |

## HTTP throughput: warm GET /api/display (oha)

| Concurrency | | OxidePaper | LaraPaper | Ratio |
|---:|---|---:|---:|---:|
| 1 | req/s | 5553.3 | 141.7 | 39.18× |
| 1 | p50 (ms) | 0.2 | 6.8 | 42.14× |
| 1 | p99 (ms) | 0.3 | 10.2 | 29.83× |
| 1 | status codes | {"200":90,"429":166525} | {"200":4251} | |
| 10 | req/s | 22872.1 | 213.7 | 107.05× |
| 10 | p50 (ms) | 0.4 | 16.5 | 47.12× |
| 10 | p99 (ms) | 0.8 | 115.4 | 148.04× |
| 10 | status codes | {"200":30,"429":686199} | {"200":6400} | |

## Rendered output

| Fixture | OxidePaper | LaraPaper | Differing pixels (AE) |
|---|---|---|---:|
| simple | 800x480 2-bit 4 colors 3990B | 800x480 2-bit 4 colors 4078B | 5622 (0.0146406) |
| dashboard | 800x480 2-bit 4 colors 6132B | 800x480 2-bit 4 colors 6487B | 9831 (0.0256016) |

The diff fades the OxidePaper render and paints every pixel that differs from LaraPaper red.

**simple**: OxidePaper · LaraPaper · diff

![oxide simple](images/oxide-simple.png) ![lara simple](images/lara-simple.png) ![diff simple](images/diff-simple.png)

**dashboard**: OxidePaper · LaraPaper · diff

![oxide dashboard](images/oxide-dashboard.png) ![lara dashboard](images/lara-dashboard.png) ![diff dashboard](images/diff-dashboard.png)

