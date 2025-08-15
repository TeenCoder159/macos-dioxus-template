use std::rc::Rc;
use dioxus::desktop::tao::platform::macos::WindowExtMacOS;
use dioxus::desktop::tao::{
    event_loop::EventLoopBuilder,
    platform::macos::{ActivationPolicy, EventLoopExtMacOS, WindowBuilderExtMacOS},
};
use dioxus::desktop::trayicon::menu::{Menu, MenuItem};
use dioxus::desktop::trayicon::{Icon, TrayIconBuilder};
use dioxus::desktop::{use_global_shortcut, window, DesktopService, WindowBuilder};
use dioxus::desktop::{use_tray_menu_event_handler, Config};
use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn init_window() -> WindowBuilder {
    dioxus::desktop::tao::window::WindowBuilder::new()
        .with_resizable(false)
        .with_transparent(true)
        .with_decorations(false)
        .with_always_on_top(true)
        .with_has_shadow(false)
        .with_movable_by_window_background(true)
}

#[allow(deprecated)]
fn macos_window_config(main_window: &Rc<DesktopService>) {
    #[cfg(target_os = "macos")]
    use cocoa::appkit::{NSMainMenuWindowLevel, NSWindow, NSWindowCollectionBehavior};
    use cocoa::base::id;
    let ns_win = main_window.ns_window() as id;
    unsafe {
        ns_win.setLevel_(((NSMainMenuWindowLevel + 1) as u64).try_into().unwrap());
        ns_win.setCollectionBehavior_(
            NSWindowCollectionBehavior::NSWindowCollectionBehaviorCanJoinAllSpaces,
        );
    }
}


fn main() {
    let mut event_loop = EventLoopBuilder::with_user_event().build();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let window_ = init_window();
    LaunchBuilder::new()
        .with_cfg(
            Config::new()
                .with_window(window_)
                .with_event_loop(event_loop)
                .with_disable_context_menu(true),
        )
        .launch(App);
}

fn load_icon(bytes: &[u8]) -> Icon {
    let image = image::load_from_memory(bytes).expect("Invalid image format");
    let image = image.into_rgba8(); // Convert to RGBA8 format

    let (width, height) = image.dimensions();
    let rgba = image.into_raw(); // Raw RGBA bytes

    Icon::from_rgba(rgba, width, height).expect("Failed to create Icon")
}


#[component]
fn App() -> Element {
        let menu = Menu::new();
    let quit_item = MenuItem::with_id("quit", "Quit", true, None);

    let icon = load_icon(include_bytes!("../assets/favicon.ico"));
    menu.append(&quit_item).expect("Failed to append");

    // Create tray icon
    let builder = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Template")
        .with_icon(icon);

    provide_context(builder.build().expect("tray icon builder failed"));

    macos_window_config(&window());

    use_tray_menu_event_handler(move |event| match event.id.0.as_str() {
        "quit" => {
            std::process::exit(0);
        }
        _ => {}
    });

    let mut visibility = use_signal(|| 0);

    _ = use_global_shortcut("cmd+;", move || {
        visibility.set(visibility() + 1);

        if visibility() % 2 == 0 {
            let window = window();
            let is_visible = window.is_visible();

            if is_visible {
                window.set_focus();
            }

            window.set_visible(!is_visible);
        }
    });

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        h1 { "This is a template" }

    }
}

