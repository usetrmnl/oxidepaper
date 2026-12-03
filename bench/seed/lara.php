<?php
// One device per fixture, each with an active playlist holding a single static Liquid recipe.
// Run inside the LaraPaper container: php artisan tinker --execute="require '/bench/seed/lara.php';"

use App\Models\Device;
use App\Models\DeviceModel;
use App\Models\Playlist;
use App\Models\PlaylistItem;
use App\Models\Plugin;
use App\Models\User;

$user = User::firstOrCreate(
    ['email' => 'bench@example.com'],
    ['name' => 'Bench', 'password' => bcrypt('bench-password')],
);
$model = DeviceModel::where('name', 'og_plus')->firstOrFail();
$data = json_decode(file_get_contents('/bench/fixtures/data.json'), true);

foreach (['simple' => 1, 'dashboard' => 2] as $fixture => $n) {
    $plugin = Plugin::updateOrCreate(['name' => "bench {$fixture}", 'user_id' => $user->id], [
        'plugin_type' => 'recipe',
        'data_strategy' => 'static',
        'markup_language' => 'liquid',
        'preferred_renderer' => 'trmnl-liquid',
        'framework_version' => '3.4.0',
        'render_markup' => file_get_contents("/bench/fixtures/{$fixture}.liquid"),
        'data_payload' => $data,
        'data_payload_updated_at' => now(),
        'data_stale_minutes' => 525600,
        'current_image' => null,
    ]);

    $device = Device::updateOrCreate(['mac_address' => "AA:BB:CC:00:00:0{$n}"], [
        'name' => "bench {$fixture}",
        'api_key' => "bench-key-{$n}",
        'friendly_id' => "BENCH{$n}",
        'user_id' => $user->id,
        'device_model_id' => $model->id,
        'current_screen_image' => null,
    ]);

    $playlist = Playlist::updateOrCreate(['device_id' => $device->id, 'name' => 'bench'], ['is_active' => true]);
    PlaylistItem::updateOrCreate(['playlist_id' => $playlist->id, 'plugin_id' => $plugin->id], ['order' => 0, 'is_active' => true]);

    echo "device {$device->id} plugin {$plugin->id}\n";
}
