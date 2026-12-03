use laravel::db;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::{Device, ScheduleRule, Screen};

/// An entry on a device's playlist: one screen, or several arranged as a mashup.
#[model]
pub struct PlaylistItem {
    pub id: u64,
    pub device_id: u64,
    #[default]
    pub layout: MashupLayout,
    #[default]
    pub position: i32,
    /// Seconds the item stays up before the playlist moves on; `None` moves on at every poll.
    pub duration: Option<i32>,
    #[default]
    pub schedule: db::Json<Vec<ScheduleRule>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub device: BelongsTo<Device>,
    #[has_many]
    pub slots: HasMany<PlaylistItemSlot>,
}

/// A screen placed in one position of a playlist item's layout.
#[model]
pub struct PlaylistItemSlot {
    pub id: u64,
    pub playlist_item_id: u64,
    pub screen_id: u64,
    #[default]
    pub position: i32,
    /// Where the screen sits on the 3x3 grid; only the grid layout places its slots.
    pub cell: Option<GridCell>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub playlist_item: BelongsTo<PlaylistItem>,
    #[belongs_to]
    pub screen: BelongsTo<Screen>,
}

/// The TRMNL Framework mashup layouts, named after their `mashup--*` classes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum MashupLayout {
    #[default]
    #[serde(rename = "1x1")]
    Full,
    #[serde(rename = "1Lx1R")]
    LeftRight,
    #[serde(rename = "1Lx2R")]
    LeftTwoRight,
    #[serde(rename = "2Lx1R")]
    TwoLeftRight,
    #[serde(rename = "1Tx1B")]
    TopBottom,
    #[serde(rename = "2Tx1B")]
    TwoTopBottom,
    #[serde(rename = "1Tx2B")]
    TopTwoBottom,
    #[serde(rename = "2x2")]
    Quadrants,
    /// The fluid grid, where each slot spans the cells its `GridCell` places it on.
    #[serde(rename = "3x3")]
    Grid,
}

/// The view sizes a recipe has markup for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewSize {
    Full,
    HalfHorizontal,
    HalfVertical,
    Quadrant,
}

/// A slot's place on the 3x3 grid: its first column and row (1–3) and how many it spans.
#[laravel::input]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, db::Json)]
pub struct GridCell {
    #[validate(required, between(1, 3))]
    pub col: u8,
    #[validate(required, between(1, 3))]
    pub row: u8,
    #[validate(required, between(1, 3))]
    pub col_span: u8,
    #[validate(required, between(1, 3))]
    pub row_span: u8,
}

impl PlaylistItem {
    /// Whether the schedule allows the item at this local time; an empty schedule always does.
    pub fn is_scheduled(&self, now: &ZonedDateTime) -> bool {
        self.schedule.is_empty() || self.schedule.iter().any(|rule| rule.covers(now))
    }

    /// Identifies the rendered image. A single screen keeps its own key. A mashup's key is `mashup-<arrangement>-<version>`,
    /// so editing or refreshing any of its screens renders it again, and identical mashups share an image.
    pub fn render_key(&self) -> String {
        let slots: &[PlaylistItemSlot] = &self.slots;
        if let (MashupLayout::Full, [slot]) = (self.layout, slots) {
            return slot.screen.render_key();
        }

        let mut arrangement = Sha256::new();
        arrangement.update(self.layout.class());
        for slot in slots {
            let cell = slot.cell.map(|cell| cell.classes()).unwrap_or_default();
            arrangement.update(format!("|{}:{cell}:{}", slot.position, slot.screen.id));
        }
        let version = slots
            .iter()
            .map(|slot| slot.screen.version().as_second())
            .max()
            .unwrap_or_default();

        format!("mashup-{}-{version}", &hex::encode(arrangement.finalize())[..16])
    }

    /// The names of the item's screens, in slot order, such as `Weather | Calendar`.
    pub fn name(&self) -> String {
        self.slots
            .iter()
            .map(|slot| slot.screen.name.as_str())
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

impl MashupLayout {
    pub const ALL: [Self; 9] = [
        Self::Full,
        Self::LeftRight,
        Self::LeftTwoRight,
        Self::TwoLeftRight,
        Self::TopBottom,
        Self::TwoTopBottom,
        Self::TopTwoBottom,
        Self::Quadrants,
        Self::Grid,
    ];

    /// The suffix of the framework's `mashup--*` class.
    pub fn class(self) -> &'static str {
        match self {
            Self::Full => "1x1",
            Self::LeftRight => "1Lx1R",
            Self::LeftTwoRight => "1Lx2R",
            Self::TwoLeftRight => "2Lx1R",
            Self::TopBottom => "1Tx1B",
            Self::TwoTopBottom => "2Tx1B",
            Self::TopTwoBottom => "1Tx2B",
            Self::Quadrants => "2x2",
            Self::Grid => "3x3",
        }
    }

    /// The view size of each slot, in markup order; empty for the grid, whose slots are sized by their cells.
    pub fn sizes(self) -> &'static [ViewSize] {
        use ViewSize::*;

        match self {
            Self::Full => &[Full],
            Self::LeftRight => &[HalfVertical, HalfVertical],
            Self::LeftTwoRight => &[HalfVertical, Quadrant, Quadrant],
            Self::TwoLeftRight => &[Quadrant, Quadrant, HalfVertical],
            Self::TopBottom => &[HalfHorizontal, HalfHorizontal],
            Self::TwoTopBottom => &[Quadrant, Quadrant, HalfHorizontal],
            Self::TopTwoBottom => &[HalfHorizontal, Quadrant, Quadrant],
            Self::Quadrants => &[Quadrant, Quadrant, Quadrant, Quadrant],
            Self::Grid => &[],
        }
    }

    /// How many screens the layout holds: fixed layouts need exactly this many, the grid up to nine.
    pub fn slot_count(self) -> usize {
        match self {
            Self::Grid => 9,
            layout => layout.sizes().len(),
        }
    }

    /// The size of the view in a slot, which the grid takes from the slot's span.
    pub fn view_size(self, position: usize, cell: Option<GridCell>) -> ViewSize {
        match (self, cell) {
            (Self::Grid, Some(cell)) => cell.view_size(),
            (Self::Grid, None) => ViewSize::Quadrant,
            (layout, _) => layout.sizes().get(position).copied().unwrap_or(ViewSize::Full),
        }
    }
}

impl ViewSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Full => "view--full",
            Self::HalfHorizontal => "view--half_horizontal",
            Self::HalfVertical => "view--half_vertical",
            Self::Quadrant => "view--quadrant",
        }
    }

    /// The name recipes see as `size` in Liquid.
    pub fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::HalfHorizontal => "half_horizontal",
            Self::HalfVertical => "half_vertical",
            Self::Quadrant => "quadrant",
        }
    }

    /// The recipe's markup for this size, falling back to its full layout when it has none.
    pub fn markup(self, screen: &Screen) -> Option<&str> {
        let markup = match self {
            Self::Full => &screen.render_markup,
            Self::HalfHorizontal => &screen.render_markup_half_horizontal,
            Self::HalfVertical => &screen.render_markup_half_vertical,
            Self::Quadrant => &screen.render_markup_quadrant,
        };

        markup
            .as_deref()
            .filter(|markup| !markup.trim().is_empty())
            .or(screen.render_markup.as_deref())
    }
}

impl GridCell {
    /// Whether the cell stays on the grid; a span past the edge would make the framework add a fourth track.
    pub fn fits(&self) -> bool {
        self.col + self.col_span <= 4 && self.row + self.row_span <= 4
    }

    pub fn overlaps(&self, other: &GridCell) -> bool {
        self.col < other.col + other.col_span
            && other.col < self.col + self.col_span
            && self.row < other.row + other.row_span
            && other.row < self.row + self.row_span
    }

    /// The framework's `mashup-cell--*` placement classes.
    pub fn classes(&self) -> String {
        format!(
            "mashup-cell--col-{} mashup-cell--col-span-{} mashup-cell--row-{} mashup-cell--row-span-{}",
            self.col, self.col_span, self.row, self.row_span
        )
    }

    /// Wide cells take the half-horizontal markup, tall ones the half-vertical, and cells two or more each way the
    /// full markup.
    pub fn view_size(&self) -> ViewSize {
        match (self.col_span > 1, self.row_span > 1) {
            (true, true) => ViewSize::Full,
            (true, false) => ViewSize::HalfHorizontal,
            (false, true) => ViewSize::HalfVertical,
            (false, false) => ViewSize::Quadrant,
        }
    }
}
