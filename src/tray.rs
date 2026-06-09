use tray_icon::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

pub struct TrayComponents {
    // Must keep tray_icon alive to keep it visible in menu bar
    #[allow(dead_code)]
    pub tray_icon: TrayIcon,
    pub screenshot_menu_id: tray_icon::menu::MenuId,
    pub quit_menu_id: tray_icon::menu::MenuId,
}

fn create_default_icon() -> Icon {
    let size = 22u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    // Draw a simple camera icon shape
    for y in 0..size {
        for x in 0..size {
            let idx = ((y * size + x) * 4) as usize;
            let in_body = y >= 8 && y <= 18 && x >= 2 && x <= 19;
            let in_lens = {
                let dx = x as f32 - 11.0;
                let dy = y as f32 - 13.0;
                (dx * dx + dy * dy) <= 16.0
            };
            let in_top = y >= 5 && y <= 8 && x >= 7 && x <= 14;

            if in_lens {
                rgba[idx] = 255; // R
                rgba[idx + 1] = 255; // G
                rgba[idx + 2] = 255; // B
                rgba[idx + 3] = 255; // A
            } else if in_body || in_top {
                rgba[idx] = 80;
                rgba[idx + 1] = 80;
                rgba[idx + 2] = 80;
                rgba[idx + 3] = 255;
            }
        }
    }

    Icon::from_rgba(rgba, size, size).expect("Failed to create tray icon")
}

pub fn create_tray_icon() -> TrayComponents {
    let menu = Menu::new();
    let screenshot_item = MenuItem::new("Take Screenshot (Ctrl+Shift+S)", true, None);
    let separator = PredefinedMenuItem::separator();
    let quit_item = MenuItem::new("Quit", true, None);

    menu.append_items(&[&screenshot_item, &separator, &quit_item])
        .expect("Failed to build tray menu");

    let icon = create_default_icon();

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Screenshot Tool - Ctrl+Shift+S")
        .with_icon(icon)
        .build()
        .expect("Failed to create tray icon");

    // Set up menu event handler
    let screenshot_id = screenshot_item.id().clone();
    let quit_id = quit_item.id().clone();

    TrayComponents {
        tray_icon,
        screenshot_menu_id: screenshot_id,
        quit_menu_id: quit_id,
    }
}
