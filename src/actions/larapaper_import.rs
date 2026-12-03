use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::str::FromStr;

use epaper_pipeline::Model;
use epaper_pipeline::data::ModelData;
use laravel::config::database::ConnectionConfig;
use laravel::db::{self, Connection, DatabaseManager, Driver, Transaction};
use laravel::str;
use laravel::time::Timestamp;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::models::{
    MashupLayout, PollingVerb, RecipeStrategy, ScheduleRule, Settings, SetupStep, SpecialFunction, TransformLanguage,
    generate_api_key, generate_friendly_id,
};

/// The larapaper database to import: a SQLite file or a PostgreSQL URL.
#[derive(Clone, Debug)]
pub enum Source {
    Sqlite(PathBuf),
    Postgres(String),
}

/// A larapaper user, who brings their own devices and plugins along.
#[derive(Clone, Debug, db::FromRow)]
pub struct Account {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub devices: i64,
    pub plugins: i64,
}

/// What an import copied, what it left out and why, and what the admin should know about the result.
#[derive(Debug, Default)]
pub struct Report {
    pub devices: usize,
    pub device_logs: usize,
    pub screens: usize,
    pub playlist_items: usize,
    pub skipped: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for ImportError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

/// The oldest larapaper migrations whose tables and columns the import reads.
const REQUIRED_MIGRATIONS: [&str; 2] = [
    "2025_02_08_143219_create_devices_table",
    "2026_11_10_200328_add_transform_error_to_plugins_table",
];

impl Source {
    pub fn parse(source: &str) -> Self {
        if source.starts_with("postgres://") || source.starts_with("postgresql://") {
            Self::Postgres(source.to_owned())
        } else {
            Self::Sqlite(PathBuf::from(source))
        }
    }
}

/// Connects to a larapaper database that larapaper isn't using, unless forced.
pub async fn open(database: &DatabaseManager, source: &Source, force: bool) -> Result<Connection, ImportError> {
    let connection = connect(database, source, force).await?;
    ensure_larapaper(&connection).await?;

    Ok(connection)
}

/// The larapaper users, with how many devices and plugins each would bring along.
pub async fn accounts(connection: &Connection) -> laravel::Result<Vec<Account>> {
    db::query!(
        connection,
        "SELECT id, email, name,
            (SELECT COUNT(*) FROM devices WHERE devices.user_id = users.id) AS devices,
            (SELECT COUNT(*) FROM plugins WHERE plugins.user_id = users.id) AS plugins
        FROM users ORDER BY id"
    )
    .select_as()
    .await
}

/// Copies one larapaper user, with their devices, plugins and playlists, into this database, keeping larapaper's IDs.
pub async fn import(connection: &Connection, account: &Account, force: bool) -> Result<Report, ImportError> {
    ensure_target_empty(force).await?;

    let user_id = account.id;
    let larapaper = connection
        .transaction(async |tx| Larapaper::read(tx, user_id).await)
        .await?;

    let mut report = Report::default();
    db::transaction(async |_| write(&larapaper, force, &mut report).await).await?;

    Ok(report)
}

async fn connect(database: &DatabaseManager, source: &Source, force: bool) -> Result<Connection, ImportError> {
    let url = match source {
        Source::Sqlite(path) => {
            let path = path
                .canonicalize()
                .map_err(|_| ImportError::Refused(format!("{} doesn't exist.", path.display())))?;
            if !force && sqlite_in_use(&path) {
                return Err(ImportError::Refused(format!(
                    "{} is in use. Stop larapaper first, or pass --force.",
                    path.display()
                )));
            }

            format!("sqlite://{}?mode=ro", path.display())
        }
        Source::Postgres(url) => url.clone(),
    };

    let connection = database.connect(ConnectionConfig::new(url))?;
    if !force && connection.driver() == Driver::Postgres {
        let others = db::query!(
            connection,
            "SELECT COUNT(*) FROM pg_stat_activity WHERE datname = current_database() AND pid <> pg_backend_pid()"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if others > 0 {
            return Err(ImportError::Refused(format!(
                "The larapaper database has {others} other connection(s). Stop larapaper first, or pass --force."
            )));
        }
    }

    Ok(connection)
}

/// A writer leaves a journal beside the file, and an open WAL-mode connection a non-empty `-wal` file...
fn sqlite_in_use(path: &std::path::Path) -> bool {
    let sidecar = |suffix: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        std::fs::metadata(PathBuf::from(name)).ok()
    };

    sidecar("-journal").is_some() || sidecar("-wal").is_some_and(|wal| wal.len() > 0)
}

async fn ensure_larapaper(connection: &Connection) -> Result<(), ImportError> {
    let migrations = db::query!(connection, "SELECT migration FROM migrations")
        .select_as::<String>()
        .await
        .map_err(|_| ImportError::Refused("This isn't a larapaper database.".into()))?;

    if !migrations.iter().any(|migration| migration == REQUIRED_MIGRATIONS[0]) {
        return Err(ImportError::Refused("This isn't a larapaper database.".into()));
    }
    if !REQUIRED_MIGRATIONS
        .iter()
        .all(|required| migrations.iter().any(|migration| migration == required))
    {
        return Err(ImportError::Refused(
            "This larapaper database is too old to import. Update larapaper and open it once, then try again.".into(),
        ));
    }

    Ok(())
}

async fn ensure_target_empty(force: bool) -> Result<(), ImportError> {
    let devices = db::query!("SELECT COUNT(*) FROM devices")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let screens = db::query!("SELECT COUNT(*) FROM plugins")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    if !force && devices + screens > 0 {
        return Err(ImportError::Refused(format!(
            "OxidePaper already has {devices} device(s) and {screens} screen(s). Pass --force to replace them."
        )));
    }

    Ok(())
}

/// Everything the import reads from larapaper, in one snapshot.
struct Larapaper {
    user: LarapaperUser,
    devices: Vec<LarapaperDevice>,
    device_models: HashMap<i64, LarapaperDeviceModel>,
    palettes: HashMap<i64, String>,
    device_logs: Vec<LarapaperDeviceLog>,
    plugins: Vec<LarapaperPlugin>,
    playlists: Vec<LarapaperPlaylist>,
    playlist_items: Vec<LarapaperPlaylistItem>,
}

#[derive(db::FromRow)]
struct LarapaperUser {
    id: i64,
    name: String,
    email: String,
    email_verified_at: Option<Timestamp>,
    password: String,
    remember_token: Option<String>,
    timezone: Option<String>,
    two_factor_confirmed_at: Option<Timestamp>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct LarapaperDevice {
    id: i64,
    user_id: Option<i64>,
    name: Option<String>,
    mac_address: String,
    api_key: Option<String>,
    friendly_id: Option<String>,
    device_model_id: Option<i64>,
    palette_id: Option<i64>,
    width: Option<i32>,
    height: Option<i32>,
    default_refresh_interval: i32,
    special_function: Option<String>,
    maximum_compatibility: bool,
    last_battery_voltage: Option<f64>,
    last_rssi_level: Option<i32>,
    last_firmware_version: Option<String>,
    last_refreshed_at: Option<Timestamp>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct LarapaperDeviceModel {
    id: i64,
    name: String,
    palette_id: Option<i64>,
}

#[derive(db::FromRow)]
struct NamedRow {
    id: i64,
    name: String,
}

#[derive(db::FromRow)]
struct LarapaperDeviceLog {
    id: i64,
    device_id: i64,
    device_timestamp: Timestamp,
    log_entry: String,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct LarapaperPlugin {
    id: i64,
    name: Option<String>,
    plugin_type: String,
    is_native: bool,
    markup_language: Option<String>,
    trmnlp_id: Option<String>,
    icon_url: Option<String>,
    render_markup: Option<String>,
    render_markup_shared: Option<String>,
    render_markup_half_horizontal: Option<String>,
    render_markup_half_vertical: Option<String>,
    render_markup_quadrant: Option<String>,
    data_strategy: Option<String>,
    polling_url: Option<String>,
    polling_verb: Option<String>,
    polling_header: Option<String>,
    polling_body: Option<String>,
    transform_language: Option<String>,
    transform_code: Option<String>,
    transform_error: Option<String>,
    configuration_template: Option<String>,
    configuration: Option<String>,
    data_payload: Option<String>,
    framework_version: Option<String>,
    no_bleed: bool,
    dark_mode: bool,
    data_stale_minutes: Option<i32>,
    data_payload_updated_at: Option<Timestamp>,
    created_at: Option<Timestamp>,
    updated_at: Option<Timestamp>,
}

#[derive(db::FromRow)]
struct LarapaperPlaylist {
    id: i64,
    device_id: i64,
    name: String,
    is_active: bool,
    weekdays: Option<String>,
    active_from: Option<String>,
    active_until: Option<String>,
    refresh_time: Option<i32>,
}

#[derive(db::FromRow)]
struct LarapaperPlaylistItem {
    id: i64,
    playlist_id: i64,
    plugin_id: i64,
    is_active: bool,
    mashup: Option<String>,
}

impl Larapaper {
    // JSON and time columns are cast to text so SQLite and PostgreSQL sources decode alike...
    async fn read(tx: &mut Transaction<'_>, user_id: i64) -> laravel::Result<Self> {
        let user = db::query!(
            tx,
            "SELECT id, name, email, email_verified_at, password, remember_token, timezone,
                two_factor_confirmed_at, created_at, updated_at
            FROM users WHERE id = {user_id}"
        )
        .select_one_as()
        .await?
        .ok_or_else(|| laravel::Error::msg("the larapaper user disappeared during the import"))?;
        let devices = db::query!(
            tx,
            "SELECT id, user_id, name, mac_address, api_key, friendly_id, device_model_id, palette_id, width, height,
                default_refresh_interval, special_function, maximum_compatibility, last_battery_voltage,
                last_rssi_level, last_firmware_version, last_refreshed_at, created_at, updated_at
            FROM devices WHERE user_id = {user_id} ORDER BY id"
        )
        .select_as()
        .await?;
        let device_models = db::query!(tx, "SELECT id, name, palette_id FROM device_models")
            .select_as::<LarapaperDeviceModel>()
            .await?;
        let palettes = db::query!(tx, "SELECT id, name FROM device_palettes")
            .select_as::<NamedRow>()
            .await?;
        let device_logs = db::query!(
            tx,
            "SELECT id, device_id, device_timestamp, log_entry, created_at, updated_at FROM device_logs
            WHERE device_id IN (SELECT id FROM devices WHERE user_id = {user_id}) ORDER BY id"
        )
        .select_as()
        .await?;
        let plugins = db::query!(
            tx,
            "SELECT id, name, plugin_type, is_native, markup_language, trmnlp_id, icon_url, render_markup,
                render_markup_shared, render_markup_half_horizontal, render_markup_half_vertical,
                render_markup_quadrant, data_strategy, polling_url, polling_verb, polling_header, polling_body,
                transform_language, transform_code, transform_error,
                CAST(configuration_template AS TEXT) AS configuration_template,
                CAST(configuration AS TEXT) AS configuration, CAST(data_payload AS TEXT) AS data_payload,
                framework_version, no_bleed, dark_mode, data_stale_minutes, data_payload_updated_at, created_at,
                updated_at
            FROM plugins WHERE user_id = {user_id} ORDER BY id"
        )
        .select_as()
        .await?;
        let playlists = db::query!(
            tx,
            "SELECT id, device_id, name, is_active, CAST(weekdays AS TEXT) AS weekdays,
                CAST(active_from AS TEXT) AS active_from, CAST(active_until AS TEXT) AS active_until, refresh_time
            FROM playlists WHERE device_id IN (SELECT id FROM devices WHERE user_id = {user_id}) ORDER BY id"
        )
        .select_as()
        .await?;
        let playlist_items = db::query!(
            tx,
            r#"SELECT id, playlist_id, plugin_id, is_active, CAST(mashup AS TEXT) AS mashup
            FROM playlist_items
            WHERE playlist_id IN (
                SELECT id FROM playlists WHERE device_id IN (SELECT id FROM devices WHERE user_id = {user_id})
            )
            ORDER BY playlist_id, "order", id"#
        )
        .select_as()
        .await?;

        let by_id = |rows: Vec<NamedRow>| rows.into_iter().map(|row| (row.id, row.name)).collect();

        Ok(Self {
            user,
            devices,
            device_models: device_models.into_iter().map(|model| (model.id, model)).collect(),
            palettes: by_id(palettes),
            device_logs,
            plugins,
            playlists,
            playlist_items,
        })
    }
}

async fn write(larapaper: &Larapaper, force: bool, report: &mut Report) -> laravel::Result<()> {
    clear(force).await?;

    write_user(larapaper, report).await?;
    write_settings(larapaper).await?;
    let devices = write_devices(larapaper, report).await?;
    write_device_logs(larapaper, &devices, report).await?;
    let screens = write_screens(larapaper, report).await?;
    write_playlists(larapaper, &devices, &screens, report).await?;

    if db::default_connection()?.driver() == Driver::Postgres {
        db::query!(
            "SELECT setval(pg_get_serial_sequence('users', 'id'), (SELECT COALESCE(MAX(id), 0) + 1 FROM users), false);
            SELECT setval(pg_get_serial_sequence('devices', 'id'), (SELECT COALESCE(MAX(id), 0) + 1 FROM devices), false);
            SELECT setval(pg_get_serial_sequence('device_logs', 'id'), (SELECT COALESCE(MAX(id), 0) + 1 FROM device_logs), false);
            SELECT setval(pg_get_serial_sequence('plugins', 'id'), (SELECT COALESCE(MAX(id), 0) + 1 FROM plugins), false);"
        )
        .unprepared()
        .await?;
    }

    Ok(())
}

/// The users are always replaced: a fresh installation already has the admin it created for itself.
async fn clear(force: bool) -> laravel::Result<()> {
    if force {
        db::query!("DELETE FROM playlist_item_slots").delete().await?;
        db::query!("DELETE FROM playlist_items").delete().await?;
        db::query!("DELETE FROM device_logs").delete().await?;
        db::query!("DELETE FROM devices").delete().await?;
        db::query!("DELETE FROM plugins").delete().await?;
    }
    db::query!("DELETE FROM sessions").delete().await?;
    db::query!("DELETE FROM personal_access_tokens").delete().await?;
    db::query!("DELETE FROM users").delete().await?;

    Ok(())
}

async fn write_user(larapaper: &Larapaper, report: &mut Report) -> laravel::Result<()> {
    let user = &larapaper.user;
    let now = laravel::now().timestamp();
    let (created_at, updated_at) = (user.created_at.unwrap_or(now), user.updated_at.unwrap_or(now));

    db::query!(
        "INSERT INTO users (id, name, email, email_verified_at, password, remember_token, created_at, updated_at)
        VALUES ({user.id}, {user.name}, {user.email}, {user.email_verified_at}, {user.password},
            {user.remember_token}, {created_at}, {updated_at})"
    )
    .insert()
    .await?;

    if user.two_factor_confirmed_at.is_some() {
        report.warnings.push(format!(
            "Two-factor authentication for {} wasn't carried over. Turn it on again under Settings → Security.",
            user.email
        ));
    }

    Ok(())
}

/// Larapaper always asked for a password, so the imported password keeps protecting the app.
async fn write_settings(larapaper: &Larapaper) -> laravel::Result<()> {
    let mut settings = Settings::current().await?;
    settings.set_timezone(&app_timezone(larapaper)).await?;
    settings.set_password_protected(true).await?;
    settings.complete_setup_step(SetupStep::Password).await?;
    settings.complete_setup_step(SetupStep::Timezone).await?;

    Ok(())
}

fn app_timezone(larapaper: &Larapaper) -> String {
    larapaper
        .user
        .timezone
        .clone()
        .filter(|timezone| !timezone.is_empty())
        .unwrap_or_else(|| "UTC".into())
}

/// Writes the devices and returns the IDs it wrote.
async fn write_devices(larapaper: &Larapaper, report: &mut Report) -> laravel::Result<HashSet<i64>> {
    let models = ModelData::load_from_json();
    let mut taken = Taken::default();
    let mut written = HashSet::new();

    for device in &larapaper.devices {
        let label = device.name.clone().unwrap_or_else(|| format!("device {}", device.id));
        let now = laravel::now().timestamp();

        let device_model = device.device_model_id.and_then(|id| larapaper.device_models.get(&id));
        let model = match device_model.map(|model| (model.name.as_str(), known_model(&model.name))) {
            Some((name, Some(model))) => {
                if name != model {
                    report
                        .warnings
                        .push(format!("{label}: model “{name}” was imported as {model}."));
                }
                model.to_owned()
            }
            Some((name, None)) => {
                report.warnings.push(format!(
                    "{label}: model “{name}” isn't supported, so it was set to TRMNL OG."
                ));
                "og_plus".into()
            }
            None => "og_plus".into(),
        };
        let (width, height) = match models.get(&model) {
            Some(data) => (Some(data.width), Some(data.height)),
            None => (device.width, device.height),
        };
        let palette = device
            .palette_id
            .or(device_model.and_then(|model| model.palette_id))
            .and_then(|id| larapaper.palettes.get(&id))
            .cloned();
        let timezone = app_timezone(larapaper);

        let mac_address = match taken.claim("mac", Some(&device.mac_address)) {
            Some(mac) => mac,
            None => {
                report.skipped.push(format!(
                    "{label}: its MAC address {} is already used by another device.",
                    device.mac_address
                ));
                continue;
            }
        };
        let api_key = taken.claim("api_key", device.api_key.as_deref()).unwrap_or_else(|| {
            report
                .warnings
                .push(format!("{label} got a new API key, so it has to run setup again."));
            taken.fresh("api_key", generate_api_key)
        });
        let friendly_id = taken
            .claim("friendly_id", device.friendly_id.as_deref())
            .unwrap_or_else(|| taken.fresh("friendly_id", generate_friendly_id));

        let special_function = match device.special_function.as_deref() {
            None => SpecialFunction::Sleep,
            Some(function) => parse_enum::<SpecialFunction>(function).unwrap_or_else(|| {
                report.warnings.push(format!(
                    "{label}: its button action {function} isn't supported, so it was set to sleep."
                ));
                SpecialFunction::Sleep
            }),
        };
        let special_function = enum_name(special_function);
        let (created_at, updated_at) = (device.created_at.unwrap_or(now), device.updated_at.unwrap_or(now));

        db::query!(
            "INSERT INTO devices (id, user_id, name, mac_address, api_key, friendly_id, model, palette, width, height,
                default_refresh_interval, special_function, maximum_compatibility, last_battery_voltage,
                last_rssi_level, last_firmware_version, timezone, last_refreshed_at, approved_at, created_at,
                updated_at)
            VALUES ({device.id}, {device.user_id}, {device.name}, {mac_address}, {api_key}, {friendly_id}, {model},
                {palette}, {width}, {height}, {device.default_refresh_interval}, {special_function},
                {device.maximum_compatibility}, {device.last_battery_voltage}, {device.last_rssi_level},
                {device.last_firmware_version}, {timezone}, {device.last_refreshed_at}, {created_at}, {created_at},
                {updated_at})"
        )
        .insert()
        .await?;

        written.insert(device.id);
        report.devices += 1;
    }

    Ok(written)
}

async fn write_device_logs(larapaper: &Larapaper, devices: &HashSet<i64>, report: &mut Report) -> laravel::Result<()> {
    for log in larapaper
        .device_logs
        .iter()
        .filter(|log| devices.contains(&log.device_id))
    {
        let now = laravel::now().timestamp();
        let (created_at, updated_at) = (log.created_at.unwrap_or(now), log.updated_at.unwrap_or(now));

        db::query!(
            "INSERT INTO device_logs (id, device_id, device_timestamp, log_entry, created_at, updated_at)
            VALUES ({log.id}, {log.device_id}, {log.device_timestamp}, {log.log_entry}, {created_at}, {updated_at})"
        )
        .insert()
        .await?;
        report.device_logs += 1;
    }

    Ok(())
}

/// Writes the plugins OxidePaper can run as screens and returns their IDs.
async fn write_screens(larapaper: &Larapaper, report: &mut Report) -> laravel::Result<HashSet<i64>> {
    let mut taken = Taken::default();
    let mut written = HashSet::new();

    for plugin in &larapaper.plugins {
        let name = plugin.name.clone().unwrap_or_else(|| "Untitled screen".into());
        let strategy = match screen_strategy(plugin) {
            Ok(strategy) => strategy,
            Err(reason) => {
                report.skipped.push(format!("Screen “{name}”: {reason}"));
                continue;
            }
        };

        let transform = match (plugin.transform_language.as_deref(), &plugin.transform_code) {
            (Some(language), Some(code)) if !code.trim().is_empty() => {
                match parse_enum::<TransformLanguage>(language) {
                    Some(language) => Some((language, code.clone())),
                    None => {
                        report
                            .warnings
                            .push(format!("Screen “{name}”: its {language} transform was left out."));
                        None
                    }
                }
            }
            _ => None,
        };
        let polling_headers = plugin.polling_header.as_deref().and_then(polling_headers);
        if polling_headers.as_deref().is_some_and(|headers| headers.contains('&')) {
            report.warnings.push(format!(
                "Screen “{name}”: a polling header contains “&”, which OxidePaper reads as a separator. Check its headers."
            ));
        }
        let data_payload = plugin
            .data_payload
            .as_deref()
            .and_then(|payload| serde_json::from_str::<Value>(payload).ok());
        let static_data = (strategy == RecipeStrategy::Static && transform.is_none())
            .then(|| data_payload.clone())
            .flatten();

        let now = laravel::now().timestamp();
        let trmnlp_id = taken
            .claim("trmnlp_id", plugin.trmnlp_id.as_deref())
            .unwrap_or_else(|| taken.fresh("trmnlp_id", || str::uuid7().to_string()));
        let data_strategy = enum_name(strategy);
        let polling_verb = enum_name(
            plugin
                .polling_verb
                .as_deref()
                .and_then(|verb| parse_enum::<PollingVerb>(&verb.to_lowercase()))
                .unwrap_or_default(),
        );
        let configuration_template = json_object(plugin.configuration_template.as_deref());
        let configuration = json_object(plugin.configuration.as_deref());
        let (transform_language, transform_code) = match transform {
            Some((language, code)) => (Some(enum_name(language)), Some(code)),
            None => (None, None),
        };
        let data_stale_minutes = plugin.data_stale_minutes.unwrap_or(15);
        let (created_at, updated_at) = (plugin.created_at.unwrap_or(now), plugin.updated_at.unwrap_or(now));

        db::query!(
            "INSERT INTO plugins (id, name, trmnlp_id, icon_url, render_markup, render_markup_shared,
                render_markup_half_horizontal, render_markup_half_vertical, render_markup_quadrant, data_strategy,
                polling_url, polling_verb, polling_headers, polling_body, transform_language, transform_code,
                transform_error, configuration_template, configuration, static_data, data_payload,
                framework_version, no_bleed, dark_mode, data_stale_minutes, data_payload_updated_at, created_at,
                updated_at)
            VALUES ({plugin.id}, {name}, {trmnlp_id}, {plugin.icon_url}, {plugin.render_markup}, {plugin.render_markup_shared},
                {plugin.render_markup_half_horizontal}, {plugin.render_markup_half_vertical}, {plugin.render_markup_quadrant},
                {data_strategy}, {plugin.polling_url}, {polling_verb}, {polling_headers}, {plugin.polling_body},
                {transform_language}, {transform_code}, {plugin.transform_error}, {configuration_template},
                {configuration}, {static_data}, {data_payload}, {plugin.framework_version}, {plugin.no_bleed}, {plugin.dark_mode},
                {data_stale_minutes}, {plugin.data_payload_updated_at}, {created_at}, {updated_at})"
        )
        .insert()
        .await?;

        written.insert(plugin.id);
        report.screens += 1;
    }

    Ok(written)
}

/// Larapaper's model editor accepts any name, so an edited or duplicated model such as `seeed_e1002 (Color)` or
/// `og_plus_copy` is matched by the identifier it starts with...
fn known_model(name: &str) -> Option<&str> {
    let mut candidate = name.trim();
    if Model::from_str(candidate).is_ok() {
        return Some(candidate);
    }

    candidate = candidate.split([' ', '(']).next().unwrap_or_default();
    if Model::from_str(candidate).is_ok() {
        return Some(candidate);
    }

    candidate
        .strip_suffix("_copy")
        .filter(|base| Model::from_str(base).is_ok())
}

/// The plugin's data strategy, or why OxidePaper can't run the plugin.
fn screen_strategy(plugin: &LarapaperPlugin) -> Result<RecipeStrategy, String> {
    if plugin.plugin_type != "recipe" {
        return Err(format!("{} plugins aren't supported.", plugin.plugin_type));
    }
    if plugin.is_native {
        return Err("larapaper's built-in plugins aren't supported.".into());
    }
    if plugin.markup_language.as_deref() != Some("liquid") {
        return Err(
            "it's a Blade recipe or one of larapaper's built-in ones, and OxidePaper only renders Liquid.".into(),
        );
    }

    let strategy = match plugin.data_strategy.as_deref() {
        None => RecipeStrategy::Static,
        Some(strategy) => {
            parse_enum::<RecipeStrategy>(strategy).ok_or_else(|| format!("the data strategy {strategy} is unknown."))?
        }
    };
    if let Some(reason) = strategy.unsupported_reason() {
        return Err(reason.into());
    }

    Ok(strategy)
}

/// Larapaper splits each header line at its first colon, while OxidePaper expects `Name: value`.
fn polling_headers(headers: &str) -> Option<String> {
    let lines: Vec<String> = headers
        .lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            let name = name.trim();
            (!name.is_empty()).then(|| format!("{name}: {}", value.trim()))
        })
        .collect();

    (!lines.is_empty()).then(|| lines.join("\n"))
}

async fn write_playlists(
    larapaper: &Larapaper,
    devices: &HashSet<i64>,
    screens: &HashSet<i64>,
    report: &mut Report,
) -> laravel::Result<()> {
    let names: HashMap<i64, &str> = larapaper
        .plugins
        .iter()
        .map(|plugin| (plugin.id, plugin.name.as_deref().unwrap_or("Untitled screen")))
        .collect();
    let mut positions: HashMap<i64, i32> = HashMap::new();
    let mut contributing: BTreeMap<i64, Vec<&str>> = BTreeMap::new();

    for playlist in &larapaper.playlists {
        if !devices.contains(&playlist.device_id) {
            continue;
        }
        if !playlist.is_active {
            report
                .skipped
                .push(format!("Playlist “{}”: it's turned off.", playlist.name));
            continue;
        }

        let schedule = playlist_schedule(playlist);
        for item in larapaper
            .playlist_items
            .iter()
            .filter(|item| item.playlist_id == playlist.id)
        {
            let describe = || format!("Playlist “{}”, item {}", playlist.name, item.id);
            if !item.is_active {
                report.skipped.push(format!("{}: it's turned off.", describe()));
                continue;
            }

            let (layout, plugin_ids) = match item_layout(item) {
                Ok(layout) => layout,
                Err(reason) => {
                    report.skipped.push(format!("{}: {reason}", describe()));
                    continue;
                }
            };
            if let Some(missing) = plugin_ids.iter().find(|id| !screens.contains(id)) {
                let name = names.get(missing).copied().unwrap_or("a deleted plugin");
                report
                    .skipped
                    .push(format!("{}: it shows “{name}”, which wasn't imported.", describe()));
                continue;
            }

            let next_position = positions.entry(playlist.device_id).or_default();
            let position = *next_position;
            let (device_id, layout, duration) = (playlist.device_id, layout.class(), playlist.refresh_time);
            let now = laravel::now().timestamp();
            let item_id: i64 = db::query!(
                "INSERT INTO playlist_items (device_id, layout, position, duration, schedule, created_at, updated_at)
                VALUES ({device_id}, {layout}, {position}, {duration}, {schedule}, {now}, {now}) RETURNING id"
            )
            .insert_returning_id()
            .await?
            .expect("inserted playlist item ID");
            *next_position += 1;

            for (slot, screen_id) in plugin_ids.iter().enumerate() {
                let slot = slot as i32;
                db::query!(
                    "INSERT INTO playlist_item_slots (playlist_item_id, screen_id, position, created_at, updated_at)
                    VALUES ({item_id}, {screen_id}, {slot}, {now}, {now})"
                )
                .insert()
                .await?;
            }

            report.playlist_items += 1;
            let playlists = contributing.entry(playlist.device_id).or_default();
            if !playlists.contains(&playlist.name.as_str()) {
                playlists.push(&playlist.name);
            }
        }
    }

    for playlists in contributing.values().filter(|playlists| playlists.len() > 1) {
        report.warnings.push(format!(
            "The playlists {} were merged. Larapaper showed only the most specific one at a time; their items now \
             rotate together wherever their schedules overlap.",
            playlists
                .iter()
                .map(|name| format!("“{name}”"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    Ok(())
}

/// A single plugin shows full screen, and a mashup lists its plugins in slot order.
fn item_layout(item: &LarapaperPlaylistItem) -> Result<(MashupLayout, Vec<i64>), String> {
    let Some(mashup) = item
        .mashup
        .as_deref()
        .and_then(|mashup| serde_json::from_str::<Value>(mashup).ok())
    else {
        return Ok((MashupLayout::Full, vec![item.plugin_id]));
    };
    if mashup.is_null() {
        return Ok((MashupLayout::Full, vec![item.plugin_id]));
    }

    let name = mashup["mashup_layout"].as_str().unwrap_or_default();
    let layout = parse_enum::<MashupLayout>(name).ok_or_else(|| format!("the mashup layout “{name}” is unknown."))?;
    let plugin_ids: Vec<i64> = mashup["plugin_ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|id| id.as_i64().or_else(|| id.as_str()?.parse().ok()))
        .collect();
    if plugin_ids.len() != layout.slot_count() {
        return Err(format!(
            "its {name} mashup needs {} screens but has {}.",
            layout.slot_count(),
            plugin_ids.len()
        ));
    }

    Ok((layout, plugin_ids))
}

/// Larapaper applies a time window only when both ends are set; a window from midnight to midnight is the whole day.
fn playlist_schedule(playlist: &LarapaperPlaylist) -> Value {
    let days: Option<Vec<i8>> = playlist.weekdays.as_deref().and_then(|weekdays| {
        let days: Vec<Value> = serde_json::from_str(weekdays).ok()?;
        Some(
            days.iter()
                .filter_map(|day| day.as_i64().or_else(|| day.as_str()?.parse().ok()))
                .filter_map(|day| i8::try_from(day).ok().filter(|day| (0..=6).contains(day)))
                .collect(),
        )
    });
    let window = match (playlist.active_from.as_deref(), playlist.active_until.as_deref()) {
        (Some(from), Some(until)) => Some((hours_minutes(from), hours_minutes(until))),
        _ => None,
    };

    if days.is_none() && window.is_none() {
        return json!([]);
    }

    let (from, to) = window.unwrap_or_else(|| ("00:00".into(), "00:00".into()));
    let rule = ScheduleRule {
        days: days.unwrap_or_else(|| (0..=6).collect()),
        from,
        to,
    };

    json!([rule])
}

fn hours_minutes(time: &str) -> String {
    time.get(..5).unwrap_or(time).to_owned()
}

fn json_object(text: Option<&str>) -> Value {
    text.and_then(|text| serde_json::from_str::<Value>(text).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

fn parse_enum<T: DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_value(Value::String(name.to_owned())).ok()
}

fn enum_name<T: serde::Serialize>(value: T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(ToOwned::to_owned))
        .unwrap_or_default()
}

/// Values a unique column already holds in this import.
#[derive(Default)]
struct Taken(HashSet<(&'static str, String)>);

impl Taken {
    /// Takes the value unless it's empty or another row already has it.
    fn claim(&mut self, column: &'static str, value: Option<&str>) -> Option<String> {
        let value = value.map(|value| value.trim()).filter(|value| !value.is_empty())?;
        self.0.insert((column, value.to_owned())).then(|| value.to_owned())
    }

    fn fresh(&mut self, column: &'static str, generate: impl Fn() -> String) -> String {
        loop {
            if let Some(value) = self.claim(column, Some(&generate())) {
                return value;
            }
        }
    }
}
