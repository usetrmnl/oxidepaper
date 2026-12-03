-- One approved device per fixture, each with one playlist item showing a single static screen.
-- Run by the sqlite sidecar, which mounts bench/ at /bench.
DELETE FROM playlist_item_slots;
DELETE FROM playlist_items;
DELETE FROM screens;
DELETE FROM devices;

INSERT INTO screens (id, name, trmnlp_id, strategy, markup_full, static_data, framework_version, created_at, updated_at)
VALUES
  (1, 'bench simple', 'bench-simple', 'static', CAST(readfile('/bench/fixtures/simple.liquid') AS TEXT),
   CAST(readfile('/bench/fixtures/data.json') AS TEXT), '3.4.0',
   strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now')),
  (2, 'bench dashboard', 'bench-dashboard', 'static', CAST(readfile('/bench/fixtures/dashboard.liquid') AS TEXT),
   CAST(readfile('/bench/fixtures/data.json') AS TEXT), '3.4.0',
   strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'));

INSERT INTO devices (id, name, mac_address, api_key, friendly_id, model, width, height, approved_at, created_at, updated_at)
VALUES
  (1, 'bench simple', 'AA:BB:CC:00:00:01', 'bench-key-1', 'BENCH1', 'og_plus', 800, 480,
   strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now')),
  (2, 'bench dashboard', 'AA:BB:CC:00:00:02', 'bench-key-2', 'BENCH2', 'og_plus', 800, 480,
   strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'));

INSERT INTO playlist_items (id, device_id, layout, position, created_at, updated_at)
VALUES
  (1, 1, '1x1', 0, strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now')),
  (2, 2, '1x1', 0, strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'));

INSERT INTO playlist_item_slots (playlist_item_id, screen_id, position, created_at, updated_at)
VALUES
  (1, 1, 0, strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now')),
  (2, 2, 0, strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'), strftime('%Y-%m-%dT%H:%M:%f+00:00', 'now'));
