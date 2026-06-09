use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};

pub struct HotkeyComponents {
    // Must keep manager alive to maintain hotkey registration
    #[allow(dead_code)]
    pub manager: GlobalHotKeyManager,
    pub screenshot_hotkey_id: u32,
}

pub fn setup_hotkey() -> Result<HotkeyComponents, Box<dyn std::error::Error>> {
    let manager = GlobalHotKeyManager::new()?;

    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyS);
    manager.register(hotkey)?;

    Ok(HotkeyComponents {
        manager,
        screenshot_hotkey_id: hotkey.id(),
    })
}
