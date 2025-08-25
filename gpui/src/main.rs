#![allow(unused)]
#![allow(unused_features)]
use gpui::*;

use tray_icon::TrayIcon;
use tray_icon::{menu::Menu, Icon, TrayIconBuilder};

use objc::declare::ClassDecl;
use objc::msg_send;
use objc::runtime::{Class, Object};
use objc::sel;
use objc::sel_impl;

struct HelloWorld {
    text: SharedString,
    tray: TrayIcon,
}
fn set_activation_policy(policy: ActivationPolicy) {
    let ns_app_class = Class::get("NSApplication").unwrap();
    let ns_app: *mut Object = unsafe { msg_send![ns_app_class, sharedApplication] };

    unsafe {
        let _: () = msg_send![ns_app, setActivationPolicy: policy as u64];
    }
}

#[repr(u64)]
enum ActivationPolicy {
    Regular = 0,
    Accessory = 1,
    Prohibited = 2,
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("This is a GPUI, {}!", &self.text))
    }
}

fn load_icon(bytes: &[u8]) -> Icon {
    let image = image::load_from_memory(bytes).expect("Invalid image format");
    let image = image.into_rgba8(); // Convert to RGBA8 format

    let (width, height) = image.dimensions();
    let rgba = image.into_raw(); // Raw RGBA bytes

    Icon::from_rgba(rgba, width, height).expect("Failed to create Icon")
}

fn main() {
    // Create tray icon
    let mut window_options = WindowOptions::default();
    window_options.titlebar = None;
    window_options.window_decorations = None;
    Application::new().run(|cx: &mut App| {
        let menu = Menu::new();

        let icon = load_icon(include_bytes!("../../assets/favicon.ico"));
        let builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Template")
            .with_icon(icon);

        cx.open_window(window_options, |_, cx| {
            cx.new(|_cx| HelloWorld {
                text: "Template".into(),
                tray: builder.build().unwrap()
            })
        })
        .unwrap();
        // The positioning of this function matters. If not placed correctly
        // The app will work but with an icon in the dock or it will give a panic
        // `Ivar platform not found on class NSApplication`
        // The second one happens because the window's Ivar platform hasnt been defined (in
        // simplified, and probably wrong terminology) and if it just doesnt have an effect then
        // its because its being called too late
        set_activation_policy(ActivationPolicy::Accessory);
    });
}
