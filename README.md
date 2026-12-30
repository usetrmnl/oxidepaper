<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="OxidePaper-dark.svg" />
    <img src="OxidePaper.svg" alt="OxidePaper" width="420" />
  </picture>
</p>

<p align="center">
  <strong>Self-hosted TRMNL server (BYOS) built with Laravel for Rust.</strong><br />
  Inspired, but not a port of <a href="https://github.com/usetrmnl/larapaper">LaraPaper</a>, by the same maintainer.
</p>

<p align="center">
  <a href="#setup"><strong>Quick Start</strong></a> ·
  <a href="bench/results/2026-12-28-2258/report.md">Benchmark vs LaraPaper</a> ·
  <a href="https://github.com/usetrmnl/larapaper">LaraPaper</a>
</p>

<p align="center">
  <a href="https://github.com/usetrmnl/oxidepaper/actions/workflows/ci.yml"><img src="https://github.com/usetrmnl/oxidepaper/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="LICENSE.md"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT" /></a>
</p>

> [!WARNING]
> **OxidePaper is experimental, pre-1.0 and not ready for production.** Expect breaking changes, including to migrations and configuration, and features that LaraPaper has but OxidePaper doesn't yet (see [Compared to LaraPaper](#compared-to-larapaper)). Until 1.0, OxidePaper accepts no issues, pull requests or vulnerability reports.

https://github.com/user-attachments/assets/d721aa74-b966-4e18-a4d5-5ee5834cd3a5

## What it is

OxidePaper is a Rust binary that serves:

- a web UI (Inertia + React)
- the TRMNL device API (`/api/setup`, `/api/display`, `/api/log`),
- the `trmnlp` API (`/api/plugin_settings`), so you can push and pull recipes with the `trmnlp` CLI.

It stores its data in SQLite (or PostgreSQL). It renders screens with [epaper-pipeline](https://crates.io/crates/epaper-pipeline), which drives Chrome headless shell and ImageMagick 7, and renders Liquid with [trmnl-liquid-cli](https://hub.docker.com/r/bnussbau/trmnl-liquid-cli). OxidePaper is built on [Laravel for Rust](https://laravel.com/rust).

## Features

- **Devices**: the **Add device** modal walks you through pointing a TRMNL at the server. Devices register through `/api/setup` and wait for approval. A device that is already registered can fetch its API key again only while the modal is open. Setup and the modal warn when `APP_URL` points at localhost. Each device has settings for model, palette, refresh rate, special function, temperature profile, maximum compatibility and timezone. OxidePaper shows battery, Wi-Fi signal and firmware version. Its device logs have status and detail views, search, and a clear button.
- **Screens & recipes**: Liquid recipes with Static, Polling and Webhook strategies. Polling supports GET/POST, several URLs (exposed as `IDX_n`), and headers and body templated in Liquid. It reads JSON, XML/RSS, CSV and plain-text. Recipes also support custom fields, the framework version set in their settings.yml, no-bleed and dark mode, duplicating, and an uploaded icon (SVG included). You can preview a recipe as an image or as HTML for any model and palette, and add it to playlists from its page.
- **Recipe catalog**: browse and install recipes from the [TRMNL Recipe Catalog](https://trmnl.com/recipes), after previewing their files and device compatibility if you like. A recipe's first install uses its catalog id as its `trmnlp` id. Any recipe, catalog ones included, can be edited with `trmnlp`.
- **Transforms**: Node, Python, Ruby and PHP transforms run through [byos-transform-runner](https://github.com/bnussbau/byos-transform-runner).
- **Playlists**: an ordered list of screens per device, with a duration and weekday/time-window schedules per screen. A playlist item can be a mashup of several screens.
- **Device models & palettes**: the TRMNL Models API catalog shipped with `epaper-pipeline`, covering TRMNL, BYOD and Kindle models.
- **Account**: a single admin user, a first-run setup wizard, optional two-factor authentication (once a password is set), API tokens for `trmnlp`, a general timezone setting, and a light and dark UI.

## Setup

### Docker (recommended)

The image (`ghcr.io/usetrmnl/oxidepaper`, amd64 and arm64) bundles the server, Chrome headless shell, ImageMagick 7 and `trmnl-liquid-cli`. It keeps its SQLite database and rendered screens in the `storage` volume.

You don't need to clone the repository. The install script creates an `oxidepaper` directory, downloads `compose.yaml`, writes a `.env` with a fresh `APP_KEY`, asks for the port and the URL your devices reach, and starts the containers:

```sh
curl -fsSL https://raw.githubusercontent.com/usetrmnl/oxidepaper/main/install.sh | sh
```

Set `OXIDEPAPER_DIR` to install somewhere else and `OXIDEPAPER_REF` to use the files from another branch or tag. Running the script again refreshes `compose.yaml` and keeps your `.env`. Back up `.env`: without its `APP_KEY`, encrypted data can't be read.

<details>
<summary><strong>Install without recipe transforms</strong></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/usetrmnl/oxidepaper/main/install.sh | sh -s -- --without-transform
```

</details>

<details>
<summary><strong>Manual setup</strong></summary>

```sh
mkdir oxidepaper && cd oxidepaper
curl -fsSL https://raw.githubusercontent.com/usetrmnl/oxidepaper/main/compose.yaml -o compose.yaml
curl -fsSL https://raw.githubusercontent.com/usetrmnl/oxidepaper/main/.env.docker.example -o .env
docker run --rm ghcr.io/usetrmnl/oxidepaper key:generate --show   # paste into APP_KEY in .env
docker compose up -d
```

</details>

<details>
<summary><strong>Build the image from source</strong></summary>

`compose.local.yaml` adds a `build` step to either compose file:

```sh
git clone https://github.com/usetrmnl/oxidepaper.git && cd oxidepaper
cp .env.docker.example .env   # set APP_KEY as above
docker compose -f compose.yaml -f compose.local.yaml up -d --build
```

</details>

Open `APP_URL` (default `http://localhost:4567` with the install script, `http://localhost:8000` in a manual setup) and finish the setup wizard, which asks for the admin password. Until setup is finished, or if you choose no password, anyone who can reach the port is logged in as admin. Change or turn off the password later under **Settings** → **Security**.

`compose.yaml` runs the web server, the scheduler, and the [BYOS transform runner](https://github.com/bnussbau/byos-transform-runner) for recipe transforms. The runner is only reachable on compose's internal `transform` network. `TRANSFORM_RUNNER_TOKEN` is a shared secret between the app and the runner. The install script generates it, and in a manual setup you can set it to the output of `openssl rand -hex 32`. `compose.without-transform.yaml` runs without transforms. The install script saves it as `compose.yaml` when you pass `--without-transform`.

- Update with `docker compose pull && docker compose up -d`.
- Migrations run each time the `app` container starts.
- Put a reverse proxy that handles HTTPS in front of `APP_PORT`, and set `APP_URL` to the address your TRMNL devices reach. Set `TRUSTED_PROXIES` to the proxy's network so login and device rate limits count each client separately instead of the proxy as one.
- Transform code runs with network access on the `transform` network, where it can also reach the app at `app:8000`. Set an admin password when transforms are enabled.
- Back up the `storage` volume, which holds the database and the screens.

Point your TRMNL device at `APP_URL` from the firmware's Wi-Fi setup, then approve it under **Devices** → **Add device**.

### Forgot the password?

Run `password:reset` on the server. The login page's **Forgot password?** link shows the exact command: the Docker image sets `DEPLOY_VARIANT=docker`, so it knows how OxidePaper runs. It asks for a new password and turns off two-factor authentication, so you can log in even without your authenticator. Pass `--remove` to turn the password off instead, then set a new one under **Settings** → **Security**.

```sh
docker compose run --rm app password:reset   # Docker
cargo run -- password:reset                  # from source, or: oxidepaper password:reset
```

### From source

The `epaper-pipeline` crate needs ImageMagick 7 development libraries, `pkg-config` and Clang. On macOS, run `brew install imagemagick pkg-config` and make sure the Xcode Command Line Tools are installed. On other platforms, install the equivalent ImageMagick 7 development package, `pkg-config` and Clang; `pkg-config` must be able to find `MagickWand`. Rendering also needs Chrome or Chrome headless shell, and `trmnl-liquid-cli` (`TRMNL_LIQUID_PATH`).

```sh
cp .env.example .env
npm ci && npm run build
cargo run -- key:generate
cargo run -- migrate
cargo run            # starts the server
cargo test
```

### Moving from LaraPaper

`import:larapaper` copies one LaraPaper user into OxidePaper, along with that user's devices, device logs, Liquid recipes and playlists. It reads a LaraPaper SQLite file or a PostgreSQL URL, and opens it read-only. Stop LaraPaper first: the command refuses a database that is still in use.

- The user keeps their email and password and replaces OxidePaper's own admin. Afterwards, log in with the LaraPaper password. Two-factor authentication is not carried over, so turn it on again under **Settings**.
- If LaraPaper has several users, the command lists them and asks which one to import. Pass `--user=you@example.com` to choose without the prompt.
- A device's playlists are merged into its single OxidePaper playlist. Each playlist's weekdays and time window become the schedule of its items.
- Blade recipes, LaraPaper's built-in recipes, native plugins and anything turned off are skipped. The command lists everything it skipped or changed.
- The import refuses to run if OxidePaper already has devices or screens. `--force` replaces them.

Devices keep their API keys, so they keep working once their server URL points at OxidePaper.

<details>
<summary><strong>With Docker Compose</strong></summary>

This assumes LaraPaper's `docker-compose.yml`, which keeps its database in the `database` volume as `database.sqlite`.

```sh
# 1. Stop LaraPaper (in its directory) and find its database volume
docker compose down
docker volume ls | grep database        # e.g. larapaper_database

# 2. Start OxidePaper once, so its database is created and migrated
docker compose up -d

# 3. Import with LaraPaper's volume mounted
docker compose run --rm -v larapaper_database:/larapaper app \
    import:larapaper /larapaper/database.sqlite --user=you@example.com
```

If LaraPaper runs on PostgreSQL, pass its URL instead of the path, for example `postgres://user:password@host:5432/larapaper`. The `app` container must be able to reach that host.

</details>

<details>
<summary><strong>Raw commands</strong></summary>

```sh
# Stop LaraPaper first, then create and migrate OxidePaper's database
cargo run -- migrate

# From a SQLite file
cargo run -- import:larapaper /path/to/larapaper/database/database.sqlite --user=you@example.com

# Or from PostgreSQL
cargo run -- import:larapaper postgres://user:password@host:5432/larapaper --user=you@example.com

# Replace existing OxidePaper devices and screens
cargo run -- import:larapaper /path/to/database.sqlite --force
```

With a built binary, run `oxidepaper import:larapaper …` instead of `cargo run -- import:larapaper …`.

</details>

## Compared to LaraPaper

OxidePaper covers LaraPaper's core loop: devices, Liquid recipes, playlists, mashups, and the TRMNL APIs. Some features are planned, and others are still missing.

| Feature | LaraPaper | OxidePaper |
|---|:---:|:---:|
| TRMNL device API (setup, display, log) | ✅ | ✅ |
| Device approval and telemetry (battery, Wi-Fi, firmware, logs) | ✅ | ✅ |
| Temperature/humidity sensor telemetry | ✅ | ❌ |
| Liquid recipes (`trmnl-liquid-cli`) | ✅ | ✅ |
| Blade recipes | ✅ | ❌ |
| TRMNL Recipe Catalog import | ✅ | ✅ |
| OSS Community Recipe Catalog | ✅ | ❌ planned |
| `trmnlp` push/pull | ✅ | ✅ |
| Static and Polling data (GET/POST, multiple URLs) | ✅ | ✅ |
| Polling of XML/RSS and iCal feeds | ✅ | ✅ XML/RSS and CSV, ❌ iCal |
| Webhook data endpoint (`replace`, `deep_merge`, `stream`) | ✅ | ❌ strategy only, no endpoint |
| Transforms via byos-transform-runner | ✅ | ✅ |
| Local sandboxed JavaScript transforms | ✅ | ❌ |
| Native plugins (Screenshot, Image Webhook, Markup, Screens API, Display Alias) | ✅ | ❌ |
| Playlist schedules (weekdays, time windows) | ✅ | ✅ one playlist per device |
| Multiple playlists per device | ✅ | ❌ |
| Mashups | ✅ | ✅ |
| Sleep windows, Holiday/Pause mode, device mirroring | ✅ | ❌ |
| OTA firmware updates | ✅ | ❌ planned |
| Device models and palettes from the TRMNL Models API | ✅ | ✅ |
| Custom device models and palettes | ✅ | ❌ |
| Hybrid cloud proxy | ✅ | ❌ |
| Passkeys | ✅ | ❌ |
| MCP server and Lab features | ✅ | ❌ |
| SQLite / PostgreSQL / MySQL | ✅ / ✅ / ✅ | ✅ / ✅ / ❌ |
| Home Assistant app, Dokploy and Umbrel packages | ✅ | ❌ |

## Benchmark

These are the headline numbers from [the benchmark report](bench/results/2026-12-28-2258/report.md). Both apps ran in Docker on an Apple M1 Max, each limited to 2 CPUs and 1 GB, rendering the same Liquid recipes for a 2-bit TRMNL OG.

| | OxidePaper | LaraPaper | Difference |
|---|---:|---:|---:|
| Image size (uncompressed / gzipped) | 1036 MB / 303 MB | 2578 MB / 705 MB | 2.5× / 2.3× smaller |
| Startup on empty volumes | 0.48 s | 3.64 s | 7.6× faster |
| Idle memory | 56 MB | 189 MB | 3.4× less |
| Peak memory while rendering (`/api/display`) | 337 MB | 373 MB | 1.1× less |
| Cold `GET /api/display` (renders the screen) | 2.06–2.07 s | 2.53–2.57 s | 1.2× faster |
| Warm `GET /api/display` (cached image) | 1.9–2.1 ms | 11 ms | ~5.5× faster |

Both apps produce the same image. See [bench/README.md](bench/README.md) for the method, and run `bench/run.sh` to reproduce.

## Contributing

OxidePaper is not ready for production. Until 1.0, this repository accepts neither issues nor pull requests; see [CONTRIBUTING.md](CONTRIBUTING.md).

### Why no issues or pull requests?

OxidePaper is at an early stage, and I want to shape it my own way and focus on what matters to me. There's no shortage of ideas. The security architecture aims high, but it hasn't been pentested or hardened yet, and I don't want to drown in vulnerability reports.

I also want to be clear about what OxidePaper is and isn't: it will never be multi-user, and it's meant to run on a private LAN.

### Want a feature?

Fork the repository and have your coding agent of choice build it. OxidePaper gives you a solid foundation to start from, and I'll keep an eye on forks for inspiration.

Once the project's non-goals are clearly defined and more features are in place, I plan to open up issues first and pull requests later. Until 1.0, don't consider OxidePaper secure enough to run on a public network or the internet.

### Support

OxidePaper is maintained voluntarily by [@bnussbau](https://github.com/bnussbau). If it powers your displays, consider supporting development via [GitHub Sponsors](https://github.com/sponsors/bnussbau) or [Buy Me a Coffee](https://www.buymeacoffee.com/bnussbau).

## Security

OxidePaper accepts neither vulnerability reports nor pull requests before 1.0. It is not ready for production, so don't expose it to untrusted networks. See [SECURITY.md](SECURITY.md).

## License

OxidePaper is open-source software licensed under the [MIT license](LICENSE.md).
