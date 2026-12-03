use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use laravel::{cache, storage};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actions::recipe_archives::{self, Recipe, RecipeFile};
use crate::config::services::Trmnl;
use crate::models::{RecipeStrategy, Screen};

pub const PER_PAGE: u32 = 24;

/// A recipe as the TRMNL catalog lists it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CatalogRecipe {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub screenshot_url: Option<String>,
    pub recipe_url: Option<String>,
    pub learn_more_url: Option<String>,
    pub installs: u64,
    #[serde(default)]
    pub forks: u64,
    pub categories: Vec<String>,
}

impl CatalogRecipe {
    fn from_api(item: &Value) -> Option<Self> {
        let text = |value: &Value| value.as_str().map(str::to_owned).filter(|value| !value.is_empty());
        let bio = &item["author_bio"];

        Some(Self {
            id: item["id"].as_u64()?,
            name: text(&item["name"]).unwrap_or_else(|| "Untitled".into()),
            description: text(&bio["description"]).or_else(|| text(&item["description"])),
            icon_url: text(&item["icon_url"]),
            screenshot_url: text(&item["screenshot_url"]),
            recipe_url: text(&item["recipe_url"]),
            learn_more_url: text(&bio["learn_more_url"]),
            installs: item["stats"]["installs"].as_u64().unwrap_or(0),
            forks: item["stats"]["forks"].as_u64().unwrap_or(0),
            categories: bio["category"]
                .as_str()
                .unwrap_or_default()
                .split(',')
                .map(|category| category.trim().to_lowercase())
                .filter(|category| !category.is_empty())
                .collect(),
        })
    }
}

/// The orders the TRMNL catalog can list recipes in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CatalogSort {
    Newest,
    #[default]
    Popularity,
    Oldest,
}

impl CatalogSort {
    fn value(self) -> &'static str {
        match self {
            Self::Newest => "newest",
            Self::Popularity => "popularity",
            Self::Oldest => "oldest",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CatalogPage {
    pub recipes: Vec<CatalogRecipe>,
    pub next_page: Option<u32>,
}

/// One page of the TRMNL catalog in the given order, optionally narrowed by a search term.
pub async fn search(term: Option<&str>, sort: CatalogSort, page: u32) -> laravel::Result<CatalogPage> {
    let term = term.map(str::trim).unwrap_or_default().to_owned();
    let page = page.max(1);
    let (key, lifetime) = if term.is_empty() {
        (format!("trmnl-catalog:{}:{page}", sort.value()), 12.hours())
    } else {
        (
            format!("trmnl-catalog:{}:{}:{page}", sort.value(), term.slug()),
            5.minutes(),
        )
    };

    cache::remember(&key, lifetime, async || {
        let mut query = vec![
            ("sort-by", sort.value().to_owned()),
            ("page", page.to_string()),
            ("per_page", PER_PAGE.to_string()),
        ];
        if !term.is_empty() {
            query.push(("search", term.clone()));
        }

        let response: Value = client::get(format!("{}/recipes.json", base_url()))
            .query(query)
            .accept_json()
            .ensure_successful()
            .await?
            .json()?;

        Ok(CatalogPage {
            recipes: response["data"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(CatalogRecipe::from_api)
                .collect(),
            next_page: response["next_page_url"].as_str().map(|_| page + 1),
        })
    })
    .await
}

/// A catalog recipe's source and what keeps it from working here, shown before installing it.
#[derive(Clone, Debug, Serialize)]
pub struct RecipePreview {
    pub name: String,
    pub strategy: RecipeStrategy,
    pub issues: Vec<String>,
    pub files: Vec<RecipeFile>,
}

/// Downloads a catalog recipe's archive to show it before it is installed.
pub async fn preview(id: u64) -> laravel::Result<RecipePreview> {
    let recipe = download(id).await?;

    Ok(RecipePreview {
        issues: recipe.compatibility_issues(),
        files: recipe.files(),
        strategy: recipe.data_strategy,
        name: recipe.name,
    })
}

/// Downloads a catalog recipe's archive and installs it as a new screen.
pub async fn install(id: u64) -> laravel::Result<Screen> {
    let base_url = base_url();
    let recipe = download(id).await?;
    let mut screen = recipe_archives::create(recipe, trmnlp_id(id).await?).await?;

    let listing: Value = client::get(format!("{base_url}/recipes/{id}.json"))
        .accept_json()
        .ensure_successful()
        .await?
        .json()?;

    if let Some(listing) = CatalogRecipe::from_api(&listing["data"]) {
        let icon_url = match listing.icon_url {
            Some(url) => Some(store_icon(id, &url).await.unwrap_or_else(|error| {
                tracing::warn!(catalog_id = id, %error, "Could not copy the recipe's icon, keeping its remote URL");
                url
            })),
            None => None,
        };

        update!(screen {
            catalog_id: id,
            icon_url,
            screenshot_url: listing.screenshot_url,
            recipe_url: listing.recipe_url,
            description: listing.description.or(screen.description.clone()),
            learn_more_url: listing.learn_more_url.or(screen.learn_more_url.clone()),
        })
        .await?;
    } else {
        update!(screen { catalog_id: id }).await?;
    }

    Ok(screen)
}

/// The first install of a catalog recipe takes its catalog id as trmnlp id, as on TRMNL; later installs get their own.
async fn trmnlp_id(id: u64) -> laravel::Result<String> {
    let catalog_id = id.to_string();
    if Screen::first_where(Screen::trmnlp_id.eq(&catalog_id)).await?.is_some() {
        return Ok(str::uuid7().to_string());
    }

    Ok(catalog_id)
}

async fn download(id: u64) -> laravel::Result<Recipe> {
    let archive = client::get(format!("{}/api/plugin_settings/{id}/archive", base_url()))
        .ensure_successful()
        .await?;

    Recipe::from_zip(archive.bytes()).map_err(|error| laravel::abort_with(422, error))
}

/// Copies the icon to the public disk, because the catalog's icon URLs change and stop working.
async fn store_icon(id: u64, url: &str) -> laravel::Result<String> {
    let icon = client::get(url)
        .timeout(10.seconds())
        .retry(3, 500.milliseconds())
        .ensure_successful()
        .await?;
    let extension = icon
        .header("content-type")
        .and_then(|content_type| match content_type.split(';').next()?.trim() {
            "image/svg+xml" => Some("svg"),
            "image/png" => Some("png"),
            "image/jpeg" => Some("jpg"),
            "image/webp" => Some("webp"),
            "image/gif" => Some("gif"),
            _ => None,
        })
        .map(str::to_owned)
        .or_else(|| {
            url.split(['?', '#'])
                .next()
                .and_then(|path| path.rsplit_once('.'))
                .map(|(_, extension)| extension.to_lowercase())
                .filter(|extension| ["svg", "png", "jpg", "jpeg", "webp", "gif"].contains(&extension.as_str()))
        })
        .unwrap_or_else(|| "png".into());
    let path = format!("catalog/recipes/icons/{id}.{extension}");

    let disk = storage::disk("public")?;
    disk.put(&path, icon.bytes()).await?;
    disk.url(&path).await
}

fn base_url() -> String {
    laravel::config()
        .section::<Trmnl>()
        .base_url
        .trim_end_matches('/')
        .to_owned()
}
