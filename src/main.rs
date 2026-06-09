mod app;
mod hotkey;
mod screenshot;
mod tray;

use app::{Application, UserEvent};
use global_hotkey::GlobalHotKeyEvent;
use tray_icon::menu::MenuEvent;
use winit::event_loop::EventLoop;

fn main() {
    // On macOS, hide the Dock icon by setting activation policy to Accessory
    #[cfg(target_os = "macos")]
    {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
        // Safe: main() always runs on the main thread
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    }

    // Build event loop with custom user events
    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .expect("Failed to create event loop");

    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);

    // Set up event proxies to forward tray/hotkey events into the winit event loop
    let menu_proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let _ = menu_proxy.send_event(UserEvent::MenuEvent(event));
    }));

    let hotkey_proxy = event_loop.create_proxy();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        let _ = hotkey_proxy.send_event(UserEvent::HotKeyEvent(event));
    }));

    // Create and run the application
    let mut app = Application::new();
    event_loop
        .run_app(&mut app)
        .expect("Event loop terminated with error");
}
