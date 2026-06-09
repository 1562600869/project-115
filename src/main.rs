use chrono::Local;
use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use image::{ImageBuffer, RgbaImage};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::TrayIconBuilder;
use xcap::Monitor;

enum AppAction {
    CaptureScreenshot,
    Quit,
}

struct ScreenshotApp {
    status: Arc<Mutex<String>>,
    screenshot_count: Arc<Mutex<u32>>,
}

impl eframe::App for ScreenshotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("Screenshot Tool");
                ui.add_space(10.0);
                ui.label("Hotkey: Ctrl+Shift+S");
                ui.add_space(5.0);
                ui.separator();
                ui.add_space(5.0);
                let status = self.status.lock().unwrap().clone();
                ui.label(&status);
                let count = *self.screenshot_count.lock().unwrap();
                ui.label(format!("Screenshots taken: {}", count));
                ui.add_space(10.0);
                ui.label("Press Ctrl+Shift+S to capture full screen");
                ui.label("Screenshot saved to Desktop with timestamp name");
            });
        });
    }
}

fn capture_screenshot() -> Result<String, Box<dyn std::error::Error>> {
    let monitors = Monitor::all()?;
    if monitors.is_empty() {
        return Err("No monitor found".into());
    }

    let image = monitors[0].capture_image()?;
    let rgba_image: RgbaImage =
        ImageBuffer::from_raw(image.width(), image.height(), image.into_raw())
            .ok_or("Failed to create image buffer")?;

    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();

    let desktop = dirs::desktop_dir().ok_or("Cannot find desktop directory")?;
    let filename = format!("screenshot_{}.png", timestamp);
    let filepath = desktop.join(&filename);

    rgba_image.save(&filepath)?;

    Ok(filepath.to_string_lossy().to_string())
}

fn main() -> eframe::Result<()> {
    let status: Arc<Mutex<String>> = Arc::new(Mutex::new("Ready".to_string()));
    let screenshot_count: Arc<Mutex<u32>> = Arc::new(Mutex::new(0));

    let (tx, rx) = mpsc::channel::<AppAction>();

    // Global hotkey: Ctrl+Shift+S
    let hotkey_manager = global_hotkey::GlobalHotKeyManager::new().unwrap();
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyS);
    let hotkey_id = hotkey.id();
    hotkey_manager.register(hotkey).unwrap();

    // Hotkey event handler
    let tx_hotkey = tx.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.id == hotkey_id && event.state == HotKeyState::Pressed {
            let _ = tx_hotkey.send(AppAction::CaptureScreenshot);
        }
    }));

    // Create tray menu
    let menu = Menu::new();
    let capture_item = MenuItem::with_id("capture", "Capture Screenshot (Ctrl+Shift+S)", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit", true, None);
    let separator = PredefinedMenuItem::separator();
    menu.append(&capture_item).unwrap();
    menu.append(&separator).unwrap();
    menu.append(&quit_item).unwrap();

    let capture_id = capture_item.id().clone();
    let quit_id = quit_item.id().clone();

    // Create tray icon
    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_title("📸")
        .with_tooltip("Screenshot Tool")
        .build()
        .unwrap();

    // Menu event listener
    let tx_menu = tx.clone();
    std::thread::spawn(move || {
        let menu_receiver = MenuEvent::receiver();
        while let Ok(event) = menu_receiver.recv() {
            if event.id == quit_id {
                let _ = tx_menu.send(AppAction::Quit);
            } else if event.id == capture_id {
                let _ = tx_menu.send(AppAction::CaptureScreenshot);
            }
        }
    });

    // Screenshot handling thread
    let status_clone = status.clone();
    let count_clone = screenshot_count.clone();
    std::thread::spawn(move || loop {
        match rx.recv() {
            Ok(AppAction::CaptureScreenshot) => {
                *status_clone.lock().unwrap() = "Capturing...".to_string();
                match capture_screenshot() {
                    Ok(path) => {
                        *count_clone.lock().unwrap() += 1;
                        *status_clone.lock().unwrap() = format!("Saved: {}", path);
                    }
                    Err(e) => {
                        *status_clone.lock().unwrap() = format!("Error: {}", e);
                    }
                }
            }
            Ok(AppAction::Quit) => {
                std::process::exit(0);
            }
            Err(_) => break,
        }
    });

    // Start egui app
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 250.0])
            .with_title("Screenshot Tool"),
        ..Default::default()
    };

    eframe::run_native(
        "Screenshot Tool",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(ScreenshotApp {
                status,
                screenshot_count,
            }))
        }),
    )
}
