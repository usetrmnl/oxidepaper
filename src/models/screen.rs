use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::{db, str};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::PlaylistItemSlot;

/// A TRMNL recipe, either installed from the TRMNL catalog or pushed with trmnlp.
#[model(table = "plugins")]
pub struct Screen {
    pub id: u64,
    pub name: String,
    pub trmnlp_id: String,
    pub catalog_id: Option<u64>,
    pub recipe_url: Option<String>,
    pub description: Option<String>,
    pub learn_more_url: Option<String>,
    pub icon_url: Option<String>,
    pub screenshot_url: Option<String>,
    #[serde(skip)]
    pub settings_yaml: Option<String>,
    pub render_markup: Option<String>,
    pub render_markup_shared: Option<String>,
    pub render_markup_half_horizontal: Option<String>,
    pub render_markup_half_vertical: Option<String>,
    pub render_markup_quadrant: Option<String>,
    #[default]
    pub data_strategy: RecipeStrategy,
    pub polling_url: Option<String>,
    #[default]
    pub polling_verb: PollingVerb,
    pub polling_headers: Option<String>,
    pub polling_body: Option<String>,
    #[default]
    pub configuration_template: ConfigurationTemplate,
    #[default]
    pub configuration: Value,
    pub static_data: Option<Value>,
    pub data_payload: Option<Value>,
    pub framework_version: Option<String>,
    #[default]
    pub no_bleed: bool,
    #[default]
    pub dark_mode: bool,
    #[default]
    pub data_stale_minutes: i32,
    pub data_payload_updated_at: Option<Timestamp>,
    pub error: Option<String>,
    pub transform_language: Option<TransformLanguage>,
    pub transform_code: Option<String>,
    pub transform_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub slots: HasMany<PlaylistItemSlot>,
}

impl Screen {
    /// Identifies the rendered image, so editing a screen or fetching its data invalidates its cached images.
    pub fn render_key(&self) -> String {
        format!("screen-{}-{}", self.id, self.version().as_second())
    }

    /// When the screen's content last changed: an edit, or fetched data.
    pub fn version(&self) -> Timestamp {
        self.data_payload_updated_at
            .map_or(self.updated_at, |fetched_at| fetched_at.max(self.updated_at))
    }

    /// Whether the screen fetches its data, by polling or running its transform, and its refresh interval has passed.
    pub fn is_due(&self) -> bool {
        (self.data_strategy == RecipeStrategy::Polling || self.runs_static_transform())
            && self
                .data_payload_updated_at
                .is_none_or(|fetched_at| fetched_at.plus((self.data_stale_minutes as i64).minutes()).is_past())
    }

    /// The recipe's transform, if it has one.
    pub fn transform(&self) -> Option<(TransformLanguage, &str)> {
        Some((self.transform_language?, self.transform_code.as_deref()?))
    }

    /// A static recipe with a transform generates its data by running the transform on every refresh.
    pub fn runs_static_transform(&self) -> bool {
        self.data_strategy == RecipeStrategy::Static && self.transform().is_some()
    }

    /// The editable custom fields, without the author bio TRMNL keeps among them.
    pub fn form_fields(&self) -> Vec<&Value> {
        self.configuration_template
            .custom_fields
            .iter()
            .filter(|field| field["field_type"] != "author_bio")
            .collect()
    }
}

/// The recipe's custom fields, wrapped in an object the way larapaper stores them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Json)]
pub struct ConfigurationTemplate {
    #[serde(default)]
    pub custom_fields: Vec<Value>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RecipeStrategy {
    Polling,
    #[default]
    Static,
    Webhook,
    PluginMerge,
    AsyncPolling,
}

impl RecipeStrategy {
    /// Why OxidePaper cannot feed a recipe of this strategy its data, if it can't.
    pub fn unsupported_reason(self) -> Option<&'static str> {
        match self {
            Self::Polling | Self::Static => None,
            Self::Webhook => Some("The recipe expects data pushed by webhook, which OxidePaper doesn’t receive yet."),
            Self::PluginMerge => {
                Some("The recipe merges data fetched by other TRMNL plugins, which OxidePaper doesn’t support.")
            }
            Self::AsyncPolling => Some(
                "The recipe uses async polling, where the server posts its data to a callback URL later. \
                 OxidePaper doesn’t support this yet.",
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PollingVerb {
    #[default]
    Get,
    Post,
}

/// The languages TRMNL transforms are written in, named as the transform runner expects them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransformLanguage {
    Node,
    Python,
    Ruby,
    Php,
}

impl TransformLanguage {
    pub const ALL: [Self; 4] = [Self::Node, Self::Python, Self::Ruby, Self::Php];

    pub fn label(self) -> &'static str {
        match self {
            Self::Node => "Node.js",
            Self::Python => "Python",
            Self::Ruby => "Ruby",
            Self::Php => "PHP",
        }
    }

    /// The extension of the recipe's `transform.*` file.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Node => "js",
            Self::Python => "py",
            Self::Ruby => "rb",
            Self::Php => "php",
        }
    }
}

#[factory(Screen)]
pub struct ScreenFactory;

impl ScreenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Screen> {
        create!(Screen {
            name: fake.words(2),
            trmnlp_id: str::uuid7().to_string(),
            render_markup: "<div class=\"layout\"><span class=\"title\">{{ greeting }}</span></div>",
            static_data: serde_json::json!({ "greeting": "Hello from OxidePaper" }),
        })
    }

    pub fn polling(self, url: &str) -> Self {
        let url = url.to_owned();
        self.state(move |screen, _| screen.data_strategy(RecipeStrategy::Polling).polling_url(url.clone()))
    }

    pub fn transform(self, language: TransformLanguage, code: &str) -> Self {
        let code = code.to_owned();
        self.state(move |screen, _| screen.transform_language(language).transform_code(code.clone()))
    }
}
