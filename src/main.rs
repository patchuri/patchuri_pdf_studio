mod app;
mod engine;

use dioxus::desktop::tao::window::Icon;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

fn load_window_icon() -> Option<Icon> {
    let icon_bytes = include_bytes!("../assets/pdf.ico");
    let img = image::load_from_memory(icon_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Icon::from_rgba(img.into_raw(), width, height).ok()
}

fn main() {
    let mut window = WindowBuilder::new()
        .with_title("Patchuri PDF Studio")
        .with_inner_size(LogicalSize::new(1024.0, 720.0))
        .with_min_inner_size(LogicalSize::new(800.0, 600.0))
        .with_always_on_top(false);

    if let Some(icon) = load_window_icon() {
        window = window.with_window_icon(Some(icon));
    }

    LaunchBuilder::desktop()
        .with_cfg(Config::new().with_window(window))
        .launch(app::App);
}