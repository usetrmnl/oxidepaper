use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage, Model};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Timestamp, ZonedDateTime};
use laravel::{storage, url};
use sha2::{Digest, Sha256};

use crate::actions::recipes;
use crate::config::services::Chrome;
use crate::models::{Device, GridCell, MashupLayout, PlaylistItem, PlaylistItemSlot};

/// A screen keeps showing until this close to the end of its duration, so a poll arriving a
/// little early doesn't come back seconds later just to move on.
const DURATION_GRACE_SECONDS: i64 = 15;

const HISTORY_RESTAMP_SECONDS: i64 = 12 * 60 * 60;

pub enum Playback {
    Empty,
    /// The device has screens, but none is scheduled right now.
    Unscheduled,
    Showing {
        item: Box<PlaylistItem>,
        ends_at: Option<Timestamp>,
    },
}

/// Picks the playlist item the device shows now, moving the playlist on once the current item's
/// duration has passed and skipping items scheduled for another time.
pub async fn next_screen(device: &mut Device) -> laravel::Result<Playback> {
    let mut playlist = playlist(device).await?;
    if playlist.is_empty() {
        return Ok(Playback::Empty);
    }

    let Some((index, advances)) = current_position(device, &playlist, &device.local_now()) else {
        return Ok(Playback::Unscheduled);
    };

    if advances {
        update!(device {
            playlist_index: index as i32 + 1,
            screen_started_at: laravel::now().timestamp(),
        })
        .await?;
    }

    let item = Box::new(playlist.swap_remove(index));
    let ends_at = match (device.screen_started_at, item.duration) {
        (Some(started_at), Some(duration)) => Some(started_at.plus(i64::from(duration).seconds())),
        _ => None,
    };

    Ok(Playback::Showing { item, ends_at })
}

/// Steps the playlist back to the scheduled item before the one showing, for a TRMNL X's back tap. The item is left
/// without a start time, so the next poll moves on again rather than holding it for its duration.
pub async fn previous_screen(device: &mut Device) -> laravel::Result<Option<PlaylistItem>> {
    let mut playlist = playlist(device).await?;
    let len = playlist.len() as i32;
    let now = device.local_now();
    let showing = device.playlist_index - 1;

    let Some(index) = (1..=len)
        .map(|offset| (showing - offset).rem_euclid(len) as usize)
        .find(|&index| playlist[index].is_scheduled(&now))
    else {
        return Ok(None);
    };

    update!(device {
        playlist_index: index as i32 + 1,
        screen_started_at: None::<Timestamp>,
    })
    .await?;

    Ok(Some(playlist.swap_remove(index)))
}

/// The playlist position the device shows at `now`, and whether reaching it moves the playlist on.
pub fn current_position(device: &Device, playlist: &[PlaylistItem], now: &ZonedDateTime) -> Option<(usize, bool)> {
    let len = playlist.len() as i32;
    if len == 0 {
        return None;
    }

    let showing = (device.playlist_index - 1).rem_euclid(len) as usize;
    let current = &playlist[showing];
    if let (Some(started_at), Some(duration)) = (device.screen_started_at, current.duration) {
        let ends_at = started_at.plus((i64::from(duration) - DURATION_GRACE_SECONDS).seconds());
        if now.timestamp() < ends_at && current.is_scheduled(now) {
            return Some((showing, false));
        }
    }

    (0..len)
        .map(|offset| (device.playlist_index + offset).rem_euclid(len) as usize)
        .find(|&index| playlist[index].is_scheduled(now))
        .map(|index| (index, true))
}

/// The device's playlist items with their screens, in the order it shows them. Items whose screens were all
/// deleted are left out.
pub async fn playlist(device: &Device) -> laravel::Result<Vec<PlaylistItem>> {
    let items = PlaylistItem::query()
        .filter(PlaylistItem::device_id.eq(device.id))
        .with(
            PlaylistItem::slots
                .query(|slots| slots.order_by(PlaylistItemSlot::position.asc()))
                .with(PlaylistItemSlot::screen),
        )
        .order_by(PlaylistItem::position.asc())
        .order_by(PlaylistItem::id.asc())
        .get()
        .await?;

    Ok(items.into_iter().filter(|item| !item.slots.is_empty()).collect())
}

/// A screen to place in a playlist item, and where it goes on the grid layout.
pub type Slot = (u64, Option<GridCell>);

/// Adds an item to the end of the device's playlist.
pub async fn add_item(device: &Device, layout: MashupLayout, slots: &[Slot]) -> laravel::Result<PlaylistItem> {
    let position = device.playlist_items().count().await? as i32;
    let item = create!(PlaylistItem {
        device_id: device.id,
        layout,
        position,
    })
    .await?;

    place_slots(&item, slots).await?;

    Ok(item)
}

/// Replaces the item's screens, which are placed in the order given.
pub async fn place_slots(item: &PlaylistItem, slots: &[Slot]) -> laravel::Result<()> {
    PlaylistItemSlot::query()
        .filter(PlaylistItemSlot::playlist_item_id.eq(item.id))
        .delete()
        .await?;

    for (position, &(screen_id, cell)) in slots.iter().enumerate() {
        create!(PlaylistItemSlot {
            playlist_item_id: item.id,
            screen_id,
            position: position as i32,
            cell,
        })
        .await?;
    }

    Ok(())
}

/// Renders a playlist item for the device's model, reusing the cached image when none of its screens changed.
/// Stale recipe data is fetched first, so the image shows current data.
pub async fn render_item(device: &Device, item: &mut PlaylistItem) -> laravel::Result<String> {
    for slot in item.slots.iter_mut() {
        recipes::refresh_if_due(&mut slot.screen).await?;
    }

    let filename = item.render_key();
    let path = path(device, &filename);
    let disk = storage::disk("public")?;

    if !disk.exists(&path).await? {
        let palette = device.palette_id();
        let html = recipes::render_item_html(item, device.epaper_model(), palette.as_deref(), Some(device)).await?;
        let image = rasterize(device.epaper_model(), palette, html).await?;
        disk.put(&path, image).await?;
    }

    Ok(filename)
}

/// The cached image of a playlist item for the device's model, if it has been rendered.
pub async fn cached_item_url(device: &Device, item: &PlaylistItem) -> laravel::Result<Option<String>> {
    let path = path(device, &item.render_key());
    let disk = storage::disk("public")?;

    if disk.exists(&path).await? {
        Ok(Some(disk.url(&path).await?))
    } else {
        Ok(None)
    }
}

/// Renders the welcome screen for a device and returns its firmware filename.
pub async fn render_welcome(device: &Device) -> laravel::Result<String> {
    render_notice(device, "welcome").await
}

/// Renders the screen an approved device shows while nothing is scheduled.
pub async fn render_caught_up(device: &Device) -> laravel::Result<String> {
    render_notice(device, "caught_up").await
}

async fn render_notice(device: &Device, template: &str) -> laravel::Result<String> {
    let model = device.epaper_model();
    let filename = format!(
        "{template}-{}-{}",
        device.friendly_id.to_lowercase(),
        laravel::now().timestamp().as_second()
    );

    let html = view(
        format!("screens.{template}"),
        data! {
            app_name => laravel::config().app.name.clone(),
            server_url => url::to("/"),
            friendly_id => device.friendly_id.clone(),
            device_name => device.name.clone().unwrap_or_else(|| device.friendly_id.clone()),
            screen_classes => device.framework_classes(),
        },
    )
    .render()?
    .into_string();

    let image = rasterize(model, device.palette_id(), html).await?;

    storage::disk("public")?.put(&path(device, &filename), image).await?;

    Ok(filename)
}

/// The `filename` the firmware gets for a stored image, such as `screen-1a2b3c-1767052800`, so a TRMNL X can keep a
/// browsable history of recent screens. The firmware treats names sharing their first 13 characters as the same
/// screen and replaces the older one, and deletes any image whose trailing 10-digit timestamp is over 24 hours old, so
/// the name stays 25 characters, opens with a stable identity and ends in a recent time.
pub fn firmware_filename(stored: &str) -> String {
    let (identity, version) = stored.rsplit_once('-').unwrap_or((stored, ""));
    let prefix = if identity.starts_with("mashup-") {
        "mashup-"
    } else {
        "screen-"
    };
    let hash = hex::encode(Sha256::digest(identity));

    // Content that hasn't changed in a while is restamped twice a day: the name stays put long enough for the
    // firmware to reuse its cached copy, yet inside the 24 hour window.
    let now = laravel::now().timestamp().as_second();
    let timestamp = version
        .parse::<i64>()
        .unwrap_or(now)
        .max(now - now.rem_euclid(HISTORY_RESTAMP_SECONDS));

    format!("{prefix}{}-{timestamp}", &hash[..6])
}

pub async fn screen_url(device: &Device, filename: &str) -> laravel::Result<String> {
    storage::disk("public")?.url(&path(device, filename)).await
}

/// Renders HTML into an image for the model, in the given palette or the model's default.
pub async fn rasterize(model: Model, palette: Option<String>, html: String) -> laravel::Result<Vec<u8>> {
    let no_sandbox = laravel::config().section::<Chrome>().no_sandbox;
    laravel::task::spawn_blocking(move || render(model, palette, html, no_sandbox)).await?
}

fn render(model: Model, palette: Option<String>, html: String, no_sandbox: bool) -> laravel::Result<Vec<u8>> {
    let image_stage = match palette {
        Some(palette) => ImageStage::new().palette(palette),
        None => ImageStage::new(),
    };

    let mut browser_stage = BrowserStage::new().html(html);
    if no_sandbox {
        browser_stage = browser_stage.set_browser_option("noSandbox", true);
    }

    let output = EpaperPipeline::new()
        .model(model)
        .pipe(browser_stage)
        .pipe(image_stage)
        .process()
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .into_path();

    let image = std::fs::read(&output)?;
    let _ = std::fs::remove_file(&output);

    Ok(image)
}

/// Images live per model and palette, so changing either renders every screen again.
fn path(device: &Device, filename: &str) -> String {
    let model = device.epaper_model();
    let palette = device.palette_id().unwrap_or_else(|| "default".into());
    let extension = match model.get_mime_type().as_str() {
        "image/bmp" => "bmp",
        "image/webp" => "webp",
        _ => "png",
    };

    format!("screens/{}/{palette}/{filename}.{extension}", model.value())
}
