use global_hotkey::GlobalHotKeyEvent;
use tray_icon::menu::MenuEvent;
use winit::application::ApplicationHandler;
use winit::event::StartCause;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::hotkey::{self, HotkeyComponents};
use crate::screenshot;
use crate::tray::{self, TrayComponents};

#[derive(Debug)]
pub enum UserEvent {
    MenuEvent(MenuEvent),
    HotKeyEvent(GlobalHotKeyEvent),
}

pub struct Application {
    tray: Option<TrayComponents>,
    hotkey: Option<HotkeyComponents>,
}

impl Application {
    pub fn new() -> Self {
        Self {
            tray: None,
            hotkey: None,
        }
    }

    fn take_screenshot(&self) {
        match screenshot::capture_and_save() {
            Ok(path) => eprintln!("Screenshot saved: {}", path.display()),
            Err(e) => eprintln!("Screenshot failed: {}", e),
        }
    }
}

impl ApplicationHandler<UserEvent> for Application {
    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if cause == StartCause::Init {
            // Create tray icon
            let tray = tray::create_tray_icon();
            self.tray = Some(tray);

            // Register global hotkey
            match hotkey::setup_hotkey() {
                Ok(hk) => {
                    self.hotkey = Some(hk);
                    eprintln!("Screenshot tool started. Press Ctrl+Shift+S to capture.");
                }
                Err(e) => {
                    eprintln!("Failed to register hotkey: {}", e);
                    eprintln!("The tool will still work via the tray menu.");
                }
            }

            // Wake up macOS run loop to render tray icon immediately
            #[cfg(target_os = "macos")]
            unsafe {
                extern "C" {
                    fn CFRunLoopGetMain() -> *mut std::ffi::c_void;
                    fn CFRunLoopWakeUp(rl: *mut std::ffi::c_void);
                }
                CFRunLoopWakeUp(CFRunLoopGetMain());
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::HotKeyEvent(ev) => {
                if let Some(ref hk) = self.hotkey {
                    if ev.id == hk.screenshot_hotkey_id
                        && ev.state == global_hotkey::HotKeyState::Pressed
                    {
                        self.take_screenshot();
                    }
                }
            }
            UserEvent::MenuEvent(ev) => {
                if let Some(ref tray) = self.tray {
                    if ev.id == tray.screenshot_menu_id {
                        self.take_screenshot();
                    } else if ev.id == tray.quit_menu_id {
                        eprintln!("Quitting...");
                        event_loop.exit();
                    }
                }
            }
        }
    }

    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        _event: winit::event::WindowEvent,
    ) {
    }
}
