<?php
// In-process render loop, the counterpart of `oxidepaper bench:render`: Plugin::render (Liquid + layout)
// then ImageGenerationService::generateImageFromModel (Browsershot + Imagick), timed per iteration.
// Env: BENCH_DEVICE, BENCH_ITERATIONS, BENCH_WARMUP, BENCH_SAVE (optional path for the last image).

use App\Models\Device;
use App\Services\ImageGenerationService;
use Illuminate\Support\Facades\Storage;

$device = Device::with(['deviceModel', 'palette', 'deviceModel.palette', 'user'])->findOrFail((int) getenv('BENCH_DEVICE'));
$plugin = $device->playlists()->first()->items()->first()->plugin;
$iterations = (int) (getenv('BENCH_ITERATIONS') ?: 20);
$warmup = (int) (getenv('BENCH_WARMUP') ?: 3);

$uuid = null;
for ($i = 0; $i < $warmup + $iterations; $i++) {
    $started = hrtime(true);
    $html = $plugin->render(device: $device);
    $htmlMs = (hrtime(true) - $started) / 1e6;

    $uuid = ImageGenerationService::generateImageFromModel(
        markup: $html,
        deviceModel: $device->deviceModel,
        user: $device->user,
        palette: $device->palette ?? $device->deviceModel?->palette,
        device: $device,
    );
    $totalMs = (hrtime(true) - $started) / 1e6;

    $path = collect(Storage::disk('public')->files('images/generated'))->first(fn ($file) => str_contains($file, $uuid));
    if ($i >= $warmup) {
        echo json_encode([
            'html_ms' => $htmlMs,
            'rasterize_ms' => $totalMs - $htmlMs,
            'total_ms' => $totalMs,
            'bytes' => $path ? Storage::disk('public')->size($path) : null,
        ]), "\n";
    }
    if ($path && ($i < $warmup + $iterations - 1 || ! getenv('BENCH_SAVE'))) {
        Storage::disk('public')->delete($path);
    }
}

if (getenv('BENCH_SAVE') && $path) {
    copy(Storage::disk('public')->path($path), getenv('BENCH_SAVE'));
    Storage::disk('public')->delete($path);
}
