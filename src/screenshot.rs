use chrono::Local;
use std::path::PathBuf;
use xcap::Monitor;

pub fn capture_and_save() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let monitors = Monitor::all()?;
    let monitor = monitors
        .into_iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .ok_or("No primary monitor found")?;

    let img = monitor.capture_image()?;

    let timestamp = Local::now().format("%Y-%m-%d_%H%M%S");
    let filename = format!("screenshot_{}.png", timestamp);

    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let desktop = PathBuf::from(home).join("Desktop");
    if !desktop.exists() {
        std::fs::create_dir_all(&desktop)?;
    }
    let save_path = desktop.join(&filename);

    img.save(&save_path)?;

    Ok(save_path)
}
