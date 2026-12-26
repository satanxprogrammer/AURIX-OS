use aurix_theme::ThemeManager;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation};
use std::process::Command;

fn css_color(color: aurix_theme::Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
}

fn app_binary() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("AURIX_APPS_BIN") { return path.into(); }
    std::env::current_exe().unwrap_or_default()
        .parent().unwrap_or(std::path::Path::new("target/debug"))
        .join("aurix-apps")
}

fn launch(name: &'static str) {
    let binary = app_binary();
    match Command::new(&binary).args(["gui", name])
        .env("WINIT_UNIX_BACKEND", "x11")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .spawn() {
        Ok(_) => println!("AURIX: launched {name}"),
        Err(error) => eprintln!("AURIX: could not launch {name} using {}: {error}", binary.display()),
    }
}

fn main() -> gtk::glib::ExitCode {
    let app = Application::new(Some("org.aurix.desktop"), Default::default());
    app.connect_activate(|app| {
        let theme = ThemeManager::default().snapshot().theme;
        let palette = theme.palette;
        let window = ApplicationWindow::new(app);
        window.set_title("AURIX Desktop");
        window.set_decorated(false);
        window.fullscreen();
        window.set_default_size(1280, 800);

        let root = GtkBox::new(Orientation::Vertical, 0);
        root.get_style_context().add_class("aurix-root");

        let top = GtkBox::new(Orientation::Horizontal, 10);
        top.set_margin_start(18);
        top.set_margin_end(18);
        top.set_margin_top(7);
        top.set_margin_bottom(7);
        top.get_style_context().add_class("aurix-panel");
        let brand = Label::new(Some("◆  AURIX"));
        brand.get_style_context().add_class("brand");
        top.pack_start(&brand, false, false, 0);
        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        top.pack_start(&spacer, true, true, 0);
        let status = Label::new(Some("Rust desktop"));
        top.pack_end(&status, false, false, 0);
        root.pack_start(&top, false, false, 0);

        let center = GtkBox::new(Orientation::Vertical, 0);
        center.set_vexpand(true);
        root.pack_start(&center, true, true, 0);

        let dock = GtkBox::new(Orientation::Horizontal, 0);
        dock.set_halign(gtk::Align::Center);
        dock.set_margin_bottom(14);
        dock.get_style_context().add_class("dock");
        for (glyph, name) in [
            ("⌂", "home"), ("▰", "files"), (">_", "terminal"),
            ("⚙", "settings"), ("◈", "network"), ("▦", "tasks"),
            ("⬡", "store"), ("✦", "games"),
        ] {
            let button = Button::with_label(glyph);
            button.set_tooltip_text(Some(name));
            button.get_style_context().add_class("dock-button");
            button.connect_clicked(move |_| launch(name));
            dock.pack_start(&button, false, false, 2);
        }
        root.pack_end(&dock, false, false, 0);
        window.add(&root);

        let wallpaper = concat!(env!("CARGO_MANIFEST_DIR"), "/../aurix-ui/assets/aurix-wallpaper.svg");
        let css = format!(
            "window {{ background: {}; }} .aurix-root {{ background-image: url('{}'); background-size: cover; background-position: center; }} .aurix-panel {{ background: {}; border-radius: 12px; color: {}; }} .brand {{ color: {}; font-weight: bold; }} .dock {{ background: {}; border: 1px solid {}; border-radius: 18px; padding: 8px; }} .dock-button {{ min-width: 42px; min-height: 42px; color: {}; background: {}; border: 1px solid {}; border-radius: 10px; font-size: 20px; }} .dock-button:hover {{ background: {}; }}",
            css_color(palette.background), wallpaper,
            css_color(palette.surface), css_color(palette.text),
            css_color(palette.accent_hover), css_color(palette.surface),
            css_color(palette.border), css_color(palette.text),
            css_color(palette.surface_elevated), css_color(palette.border),
            css_color(palette.accent)
        );
        let provider = gtk::CssProvider::new();
        if let Err(error) = provider.load_from_data(css.as_bytes()) {
            eprintln!("AURIX CSS error: {error}");
        }
        if let Some(screen) = gtk::gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(
                &screen, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION
            );
        }
        window.show_all();
    });
    app.run()
}
