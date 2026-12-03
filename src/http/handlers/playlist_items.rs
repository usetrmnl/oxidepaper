use laravel::db;
use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::screens::{self, Slot};
use crate::models::{Device, GridCell, MashupLayout, PlaylistItem, ScheduleRule, Screen};

#[laravel::input]
#[validate(anyone)]
pub struct NewPlaylistItem {
    #[serde(default)]
    pub layout: MashupLayout,
    #[validate(bail, required, max_items(9))]
    pub slots: Vec<SlotInput>,
}

#[laravel::input]
pub struct SlotInput {
    #[validate(required, exists(Screen::id))]
    pub screen_id: u64,
    pub cell: Option<GridCell>,
}

pub async fn store(
    inertia: Inertia,
    device: Device,
    Valid(input): Valid<NewPlaylistItem>,
) -> laravel::Result<HttpResponse> {
    let slots = arrange(input.layout, &input.slots)?;
    screens::add_item(&device, input.layout, &slots).await?;

    let text = if input.layout == MashupLayout::Full {
        "Screen added"
    } else {
        "Mashup added"
    };

    Ok(inertia
        .flash("flux:toast", json!({ "text": text, "variant": "success" }))
        .back())
}

#[laravel::input]
#[validate(anyone)]
pub struct PlaylistSettings {
    #[validate(between(60, 86_400))]
    pub duration: Option<i32>,
    #[validate(max_items(20))]
    pub schedule: Vec<ScheduleRule>,
    pub layout: Option<MashupLayout>,
    #[validate(bail, max_items(9))]
    pub slots: Option<Vec<SlotInput>>,
}

pub async fn update(
    inertia: Inertia,
    _device: Device,
    mut playlist_item: PlaylistItem,
    Valid(input): Valid<PlaylistSettings>,
) -> laravel::Result<HttpResponse> {
    let layout = input.layout.unwrap_or(playlist_item.layout);
    if let Some(slots) = &input.slots {
        let slots = arrange(layout, slots)?;
        screens::place_slots(&playlist_item, &slots).await?;
    }

    update!(playlist_item {
        layout,
        duration: input.duration,
        schedule: db::Json(input.schedule),
    })
    .await?;

    Ok(inertia
        .flash(
            "flux:toast",
            json!({ "text": "Playlist settings saved", "variant": "success" }),
        )
        .back())
}

pub async fn destroy(inertia: Inertia, _device: Device, playlist_item: PlaylistItem) -> laravel::Result<HttpResponse> {
    playlist_item.delete().await?;

    Ok(inertia
        .flash(
            "flux:toast",
            json!({ "text": "Removed from playlist", "variant": "success" }),
        )
        .back())
}

/// Checks that the screens fill the layout: a fixed layout takes exactly its number of screens, and the grid places
/// each screen on its own cells.
fn arrange(layout: MashupLayout, slots: &[SlotInput]) -> laravel::Result<Vec<Slot>> {
    if layout != MashupLayout::Grid {
        let count = layout.slot_count();
        if slots.len() != count {
            invalid!(slots => format!("The {} layout takes {count} screens.", layout.class()));
        }

        return Ok(slots.iter().map(|slot| (slot.screen_id, None)).collect());
    }

    if slots.is_empty() {
        invalid!(slots => "Place at least one screen on the grid.");
    }

    let mut placed: Vec<GridCell> = Vec::with_capacity(slots.len());
    for (index, slot) in slots.iter().enumerate() {
        let Some(cell) = slot.cell else {
            invalid!(format!("slots.{index}.cell") => "Place this screen on the grid.");
        };
        if !cell.fits() {
            invalid!(format!("slots.{index}.cell") => "This screen runs past the edge of the grid.");
        }
        if placed.iter().any(|other| other.overlaps(&cell)) {
            invalid!(format!("slots.{index}.cell") => "This screen overlaps another one.");
        }
        placed.push(cell);
    }

    Ok(slots.iter().map(|slot| (slot.screen_id, slot.cell)).collect())
}
