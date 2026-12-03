use std::path::PathBuf;
use std::time::Instant;

use laravel::console::{Console, command};
use serde_json::json;

use crate::actions::{recipes, screens};
use crate::models::{Device, Screen};

/// Render a screen for a device repeatedly and print each iteration's timings as JSON lines.
#[command("bench:render")]
async fn bench_render(
    /// The ID of the screen to render.
    screen: u64,
    /// The ID of the device whose model and palette to render for.
    #[arg(long)]
    device: u64,
    /// Measured iterations.
    #[arg(long, default_value_t = 20)]
    iterations: u32,
    /// Unmeasured iterations run first, to warm caches.
    #[arg(long, default_value_t = 3)]
    warmup: u32,
    /// Write the last rendered image to this path.
    #[arg(long)]
    save: Option<PathBuf>,
    console: &mut Console,
) -> laravel::Result<()> {
    let screen = Screen::find_or_fail(screen).await?;
    let device = Device::find_or_fail(device).await?;
    let model = device.epaper_model();
    let palette = device.palette_id();

    let mut image = Vec::new();
    for iteration in 0..warmup + iterations {
        let started = Instant::now();
        let html = recipes::render_html(&screen, model, palette.as_deref(), Some(&device)).await?;
        let html_ms = started.elapsed().as_secs_f64() * 1000.0;

        image = screens::rasterize(model, palette.clone(), html).await?;
        let total_ms = started.elapsed().as_secs_f64() * 1000.0;

        if iteration >= warmup {
            console.line(
                json!({
                    "html_ms": html_ms,
                    "rasterize_ms": total_ms - html_ms,
                    "total_ms": total_ms,
                    "bytes": image.len(),
                })
                .to_string(),
            );
        }
    }

    if let Some(path) = save {
        std::fs::write(path, image)?;
    }

    Ok(())
}
