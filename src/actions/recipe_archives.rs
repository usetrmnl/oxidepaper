use std::io::{Cursor, Read, Write};

use laravel::model::{Fill, create, update};
use serde_json::{Map, Value};
use zip::ZipArchive;
use zip::write::{SimpleFileOptions, ZipWriter};

use serde::Serialize;

use crate::actions::transforms;
use crate::models::{ConfigurationTemplate, PollingVerb, RecipeStrategy, Screen, TransformLanguage};

/// One source file of a recipe archive, for reading before installing it.
#[derive(Clone, Debug, Serialize)]
pub struct RecipeFile {
    pub name: String,
    /// `yaml`, `liquid`, or the transform's language.
    pub language: String,
    pub code: String,
}

/// The settings and templates of a trmnlp recipe archive, ready to fill a screen.
#[derive(Fill)]
#[fills(Screen)]
pub struct Recipe {
    pub name: String,
    pub description: Option<String>,
    pub learn_more_url: Option<String>,
    pub settings_yaml: String,
    pub render_markup: Option<String>,
    pub render_markup_shared: Option<String>,
    pub render_markup_half_horizontal: Option<String>,
    pub render_markup_half_vertical: Option<String>,
    pub render_markup_quadrant: Option<String>,
    pub data_strategy: RecipeStrategy,
    pub polling_url: Option<String>,
    pub polling_verb: PollingVerb,
    pub polling_headers: Option<String>,
    pub polling_body: Option<String>,
    pub configuration_template: ConfigurationTemplate,
    pub static_data: Option<Value>,
    pub framework_version: Option<String>,
    pub no_bleed: bool,
    pub dark_mode: bool,
    pub data_stale_minutes: i32,
    pub transform_language: Option<TransformLanguage>,
    pub transform_code: Option<String>,
}

const TEMPLATES: [&str; 5] = ["full", "shared", "half_horizontal", "half_vertical", "quadrant"];

const MAX_TRANSFORM_BYTES: usize = 200_000;

/// Caps what one archive may unpack to, so a small upload can't expand into gigabytes.
const MAX_ENTRY_BYTES: u64 = 1_000_000;
const MAX_ENTRIES: usize = 200;

impl Recipe {
    /// Reads a recipe archive, whose `settings.yml` may sit at the root, in `src/`, or one folder deeper.
    pub fn from_zip(bytes: &[u8]) -> Result<Self, String> {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| "The file is not a ZIP archive.")?;
        if archive.len() > MAX_ENTRIES {
            return Err(format!("The archive has more than {MAX_ENTRIES} files."));
        }

        let settings_path = archive
            .file_names()
            .filter_map(Result::ok)
            .filter(|name| name == "settings.yml" || name.ends_with("/settings.yml"))
            .min_by_key(|name| name.len())
            .map(|name| name.into_owned())
            .ok_or("The archive has no settings.yml.")?;
        let folder = settings_path.trim_end_matches("settings.yml").to_owned();

        let mut read = |name: &str| -> Result<Option<String>, String> {
            let Ok(file) = archive.by_name(&format!("{folder}{name}")) else {
                return Ok(None);
            };
            let mut contents = String::new();
            if file.take(MAX_ENTRY_BYTES + 1).read_to_string(&mut contents).is_err() {
                return Ok(None);
            }
            if contents.len() as u64 > MAX_ENTRY_BYTES {
                return Err(format!("{name} is larger than 1 MB."));
            }
            Ok(Some(contents))
        };

        let settings_yaml = read("settings.yml")?.ok_or("settings.yml is not readable text.")?;
        let [full, shared, half_horizontal, half_vertical, quadrant] =
            TEMPLATES.map(|template| read(&format!("{template}.liquid")));
        let (full, shared, half_horizontal, half_vertical, quadrant) =
            (full?, shared?, half_horizontal?, half_vertical?, quadrant?);
        if full.is_none() && shared.is_none() {
            return Err("The archive needs a full.liquid or shared.liquid template.".into());
        }

        let settings: Value = serde_norway::from_str(&settings_yaml)
            .map_err(|error| format!("settings.yml is not valid YAML: {error}"))?;
        let mut transforms: Vec<(TransformLanguage, String)> = Vec::new();
        for language in TransformLanguage::ALL {
            if let Some(code) = read(&format!("transform.{}", language.extension()))? {
                transforms.push((language, code));
            }
        }
        let (transform_language, transform_code) = match transform(&settings, transforms)? {
            Some((language, code)) => (Some(language), Some(code)),
            None => (None, None),
        };
        let text = |key: &str| {
            settings[key]
                .as_str()
                .map(str::to_owned)
                .filter(|value| !value.is_empty())
        };
        let custom_fields = match &settings["custom_fields"] {
            Value::Array(fields) => fields.clone(),
            _ => Vec::new(),
        };
        let author_bio = custom_fields
            .iter()
            .find(|field| field["field_type"] == "author_bio")
            .cloned()
            .unwrap_or(Value::Null);

        Ok(Self {
            name: text("name").unwrap_or_else(|| "Imported recipe".into()),
            description: author_bio["description"].as_str().map(str::to_owned),
            learn_more_url: author_bio["learn_more_url"].as_str().map(str::to_owned),
            settings_yaml,
            render_markup: full,
            render_markup_shared: shared,
            render_markup_half_horizontal: half_horizontal,
            render_markup_half_vertical: half_vertical,
            render_markup_quadrant: quadrant,
            data_strategy: match settings["strategy"].as_str() {
                Some("polling") => RecipeStrategy::Polling,
                Some("webhook") => RecipeStrategy::Webhook,
                Some("plugin_merge") => RecipeStrategy::PluginMerge,
                Some("async_polling") => RecipeStrategy::AsyncPolling,
                _ => RecipeStrategy::Static,
            },
            polling_url: text("polling_url"),
            polling_verb: match settings["polling_verb"].as_str() {
                Some(verb) if verb.eq_ignore_ascii_case("post") => PollingVerb::Post,
                _ => PollingVerb::Get,
            },
            polling_headers: text("polling_headers"),
            polling_body: text("polling_body"),
            configuration_template: ConfigurationTemplate { custom_fields },
            static_data: match &settings["static_data"] {
                Value::String(json) => serde_json::from_str(json).ok(),
                Value::Null => None,
                data => Some(data.clone()),
            },
            framework_version: text("framework_version").filter(|version| is_framework_version(version)),
            no_bleed: settings["no_screen_padding"] == "yes",
            dark_mode: settings["dark_mode"] == "yes",
            data_stale_minutes: settings["refresh_interval"]
                .as_i64()
                .or_else(|| settings["refresh_interval"].as_str()?.parse().ok())
                .map_or(15, |minutes| minutes.clamp(1, 10080) as i32),
            transform_language,
            transform_code,
        })
    }

    /// What keeps the recipe from working in OxidePaper as it does on TRMNL.
    pub fn compatibility_issues(&self) -> Vec<String> {
        let mut issues: Vec<String> = self
            .data_strategy
            .unsupported_reason()
            .map(Into::into)
            .into_iter()
            .collect();

        if let Some(language) = self.transform_language {
            if self.data_strategy == RecipeStrategy::AsyncPolling {
                issues.push("TRMNL never runs the transform of an async polling recipe, so it is ignored.".into());
            } else if transforms::runner_url().is_none() {
                issues.push(format!(
                    "The recipe uses a {} transform, but no transform runner is configured (TRANSFORM_RUNNER_URL).",
                    language.label()
                ));
            }
        }

        issues
    }

    /// The recipe's source files, as the archive names them.
    pub fn files(&self) -> Vec<RecipeFile> {
        let templates = [
            &self.render_markup,
            &self.render_markup_shared,
            &self.render_markup_half_horizontal,
            &self.render_markup_half_vertical,
            &self.render_markup_quadrant,
        ];
        let transform = self.transform_language.zip(self.transform_code.as_deref());

        source_files(self.settings_yaml.clone(), templates, transform)
    }

    /// The settings each custom field starts with.
    fn default_configuration(&self) -> Map<String, Value> {
        self.configuration_template
            .custom_fields
            .iter()
            .filter_map(|field| Some((field["keyname"].as_str()?.to_owned(), field.get("default")?.clone())))
            .collect()
    }
}

/// Picks the recipe's transform: the only `transform.*` file, or the one `serverless_language` names when there are
/// several. `serverless_language: none` turns the transform off.
fn transform(
    settings: &Value,
    mut transforms: Vec<(TransformLanguage, String)>,
) -> Result<Option<(TransformLanguage, String)>, String> {
    let declared = settings["serverless_language"].as_str();
    if declared == Some("none") || transforms.is_empty() {
        return Ok(None);
    }

    let index = match transforms.len() {
        1 => 0,
        _ => declared
            .and_then(|declared| {
                transforms
                    .iter()
                    .position(|(language, _)| serde_json::to_value(language).is_ok_and(|language| language == declared))
            })
            .ok_or("Ambiguous transform files: set serverless_language to choose one.")?,
    };
    let transform = transforms.swap_remove(index);
    if transform.1.len() > MAX_TRANSFORM_BYTES {
        return Err("The transform is larger than 200 KB.".into());
    }

    Ok(Some(transform))
}

/// A version trmnl.com serves the framework at, such as `3.4.0` or `latest`.
fn is_framework_version(version: &str) -> bool {
    version == "latest"
        || (version.split('.').count() == 3
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())))
}

/// Creates a screen from the recipe, with each custom field set to its default.
pub async fn create(recipe: Recipe, trmnlp_id: String) -> laravel::Result<Screen> {
    let configuration = Value::Object(recipe.default_configuration());

    create!(Screen {
        trmnlp_id,
        configuration,
        ..recipe
    })
    .await
}

/// Replaces the screen's recipe, keeping its settings and adding defaults for new custom fields.
pub async fn replace(screen: &mut Screen, recipe: Recipe) -> laravel::Result<()> {
    let mut configuration = recipe.default_configuration();
    if let Value::Object(current) = &screen.configuration {
        configuration.extend(current.clone());
    }
    let configuration = Value::Object(configuration);

    update!(screen {
        configuration,
        ..recipe
    })
    .await
}

/// The screen's `settings.yml`, naming it by its trmnlp id so trmnlp pushes back to the same screen.
///
/// The pushed file is kept as written: trmnlp reads YAML 1.1, where re-serialized values such as `no` turn into
/// booleans.
pub fn settings_yaml(screen: &Screen) -> String {
    let id_line = format!("id: {}", screen.trmnlp_id);

    let Some(yaml) = &screen.settings_yaml else {
        let name = Value::String(screen.name.clone());
        return format!(
            "---\n{id_line}\nname: {name}\nstrategy: static\nrefresh_interval: {}\n",
            screen.data_stale_minutes
        );
    };

    let mut lines: Vec<&str> = yaml.lines().collect();
    match lines.iter().position(|line| line.starts_with("id:")) {
        Some(index) => lines[index] = &id_line,
        None => {
            let after_document_start = usize::from(lines.first().is_some_and(|line| line.trim() == "---"));
            lines.insert(after_document_start, &id_line);
        }
    }

    lines.join("\n") + "\n"
}

/// The screen's source files, as `trmnlp pull` writes them.
pub fn files(screen: &Screen) -> Vec<RecipeFile> {
    let templates = [
        &screen.render_markup,
        &screen.render_markup_shared,
        &screen.render_markup_half_horizontal,
        &screen.render_markup_half_vertical,
        &screen.render_markup_quadrant,
    ];

    source_files(settings_yaml(screen), templates, screen.transform())
}

fn source_files(
    settings_yaml: String,
    templates: [&Option<String>; 5],
    transform: Option<(TransformLanguage, &str)>,
) -> Vec<RecipeFile> {
    let mut files = vec![RecipeFile {
        name: "settings.yml".into(),
        language: "yaml".into(),
        code: settings_yaml,
    }];
    files.extend(TEMPLATES.iter().zip(templates).filter_map(|(template, markup)| {
        Some(RecipeFile {
            name: format!("{template}.liquid"),
            language: "liquid".into(),
            code: markup.clone()?,
        })
    }));
    if let Some((language, code)) = transform {
        files.push(RecipeFile {
            name: format!("transform.{}", language.extension()),
            language: serde_json::to_value(language)
                .ok()
                .and_then(|name| name.as_str().map(str::to_owned))
                .unwrap_or_else(|| "text".into()),
            code: code.to_owned(),
        });
    }

    files
}

/// Packs the screen as a trmnlp archive: `settings.yml` and its Liquid templates at the root, as TRMNL does.
pub fn to_zip(screen: &Screen) -> laravel::Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let zip_error = |error: zip::result::ZipError| laravel::Error::msg(error.to_string());

    for file in files(screen) {
        zip.start_file(file.name, SimpleFileOptions::default())
            .map_err(zip_error)?;
        zip.write_all(file.code.as_bytes())?;
    }

    Ok(zip.finish().map_err(zip_error)?.into_inner())
}
