use aurix_theme::ThemeManager;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Box as GtkBox, Button, Grid, Label, Orientation};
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
        Ok(_) => eprintln!("AURIX: launched {name}"),
        Err(error) => eprintln!("AURIX: could not launch {name} using {}: {error}", binary.display()),
    }
}

fn app_button(glyph: &str, title: &'static str, detail: &str) -> Button {
    let button = Button::new();
    button.set_relief(gtk::ReliefStyle::None);
    button.style_context().add_class("app-card");
    let body = GtkBox::new(Orientation::Vertical, 7);
    body.set_margin_top(14);
    body.set_margin_bottom(14);
    body.set_margin_start(12);
    body.set_margin_end(12);
    let icon = Label::new(Some(glyph));
    icon.style_context().add_class("app-icon");
    let name = Label::new(Some(title));
    name.style_context().add_class("app-name");
    let description = Label::new(Some(detail));
    description.style_context().add_class("app-detail");
    body.pack_start(&icon, false, false, 0);
    body.pack_start(&name, false, false, 0);
    body.pack_start(&description, false, false, 0);
    button.add(&body);
    button.connect_clicked(move |_| launch(title_to_id(title)));
    button
}

fn title_to_id(title: &str) -> &'static str {
    match title {
        "Files" => "files", "Browser" => "browser", "Terminal" => "terminal",
        "Settings" => "settings", "Network" => "network", "Tasks" => "tasks",
        "Store" => "store", "Games" => "games", _ => "home",
    }
}

fn main() -> gtk::glib::ExitCode {
    let app = Application::new(Some("org.aurix.desktop"), Default::default());
    app.connect_activate(|app| {
        let palette = ThemeManager::default().snapshot().theme.palette;
        let window = ApplicationWindow::new(app);
        window.set_title("AURIX Desktop");
        window.set_decorated(false);
        window.fullscreen();
        window.set_default_size(1280, 800);

        let root = GtkBox::new(Orientation::Vertical, 0);
        root.style_context().add_class("aurix-root");

        let top = GtkBox::new(Orientation::Horizontal, 14);
        top.set_margin_start(26);
        top.set_margin_end(26);
        top.set_margin_top(12);
        top.set_margin_bottom(10);
        top.set_size_request(-1, 48);
        top.style_context().add_class("topbar");
        let brand = Label::new(Some("◆  AURIX"));
        brand.style_context().add_class("brand");
        top.pack_start(&brand, false, false, 8);
        let workspace = Label::new(Some("  1     2     3     4  "));
        workspace.style_context().add_class("workspace-switcher");
        top.pack_start(&workspace, false, false, 12);
        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        top.pack_start(&spacer, true, true, 0);
        let system = Label::new(Some("●  SYSTEM READY     NET     AUDIO     BATTERY"));
        system.style_context().add_class("system-status");
        top.pack_end(&system, false, false, 12);
        let clock = Label::new(Some("AURIX"));
        clock.style_context().add_class("clock");
        top.pack_end(&clock, false, false, 8);
        root.pack_start(&top, false, false, 0);

        let content = GtkBox::new(Orientation::Vertical, 18);
        content.set_halign(gtk::Align::Center);
        content.set_valign(gtk::Align::Center);
        content.set_hexpand(true);
        content.set_vexpand(true);
        let eyebrow = Label::new(Some("YOUR SPACE. YOUR WORKFLOW."));
        eyebrow.style_context().add_class("eyebrow");
        content.pack_start(&eyebrow, false, false, 0);
        let heading = Label::new(Some("Welcome to AURIX"));
        heading.style_context().add_class("welcome-title");
        content.pack_start(&heading, false, false, 0);
        let subtitle = Label::new(Some("A lightweight desktop, built around the things you do."));
        subtitle.style_context().add_class("welcome-subtitle");
        content.pack_start(&subtitle, false, false, 4);

        let grid = Grid::new();
        grid.set_row_spacing(12);
        grid.set_column_spacing(12);
        grid.set_halign(gtk::Align::Center);
        let apps = [
            ("▰", "Files", "Browse your files"),
            ("◎", "Browser", "Explore the web"),
            (">_", "Terminal", "Command line"),
            ("⚙", "Settings", "Make it yours"),
            ("◈", "Network", "Connections"),
            ("▦", "Tasks", "System monitor"),
            ("⬡", "Store", "Get applications"),
            ("✦", "Games", "Your games"),
        ];
        for (index, (glyph, name, detail)) in apps.iter().enumerate() {
            let button = app_button(glyph, name, detail);
            grid.attach(&button, (index % 4) as i32, (index / 4) as i32, 1, 1);
        }
        content.pack_start(&grid, false, false, 18);
        let hint = Label::new(Some("Choose an app to open its own window"));
        hint.style_context().add_class("hint");
        content.pack_start(&hint, false, false, 0);
        root.pack_start(&content, true, true, 0);

        let footer = GtkBox::new(Orientation::Horizontal, 8);
        footer.set_halign(gtk::Align::Center);
        footer.set_margin_bottom(24);
        footer.style_context().add_class("dock");
        for (glyph, name) in [("⌂", "home"), ("▰", "files"), ("◎", "browser"), (">_", "terminal"), ("⚙", "settings")] {
            let button = Button::with_label(glyph);
            button.set_tooltip_text(Some(name));
            button.style_context().add_class("dock-button");
            button.connect_clicked(move |_| launch(name));
            footer.pack_start(&button, false, false, 0);
        }
        root.pack_end(&footer, false, false, 0);
        window.add(&root);

        let wallpaper = concat!(env!("CARGO_MANIFEST_DIR"), "/../aurix-ui/assets/aurix-wallpaper.svg");
        let css = format!(
            "window {{ background: {}; }} .aurix-root {{ background-image: linear-gradient(rgba(13,8,25,.24),rgba(13,8,25,.48)), url('{}'); background-size: cover; background-position: center; }} .topbar {{ background: {}; border: 1px solid {}; border-radius: 15px; }} .brand {{ color: {}; font-size: 17px; font-weight: 800; letter-spacing: 1px; }} .workspace-switcher {{ color: {}; font-size: 12px; }} .system-status {{ color: {}; font-size: 10px; }} .clock {{ color: {}; font-size: 13px; font-weight: 700; }} .eyebrow {{ color: {}; font-size: 11px; font-weight: 700; letter-spacing: 3px; }} .welcome-title {{ color: {}; font-size: 38px; font-weight: 800; }} .welcome-subtitle {{ color: {}; font-size: 15px; }} .app-card {{ background: {}; border: 1px solid {}; border-radius: 18px; min-width: 154px; min-height: 132px; }} .app-card:hover {{ background: {}; border: 1px solid {}; }} .app-icon {{ color: {}; font-size: 30px; }} .app-name {{ color: {}; font-size: 14px; font-weight: 700; }} .app-detail {{ color: {}; font-size: 10px; }} .hint {{ color: {}; font-size: 11px; }} .dock {{ background: {}; border: 1px solid {}; border-radius: 20px; padding: 9px; }} .dock-button {{ min-width: 54px; min-height: 48px; color: {}; background: {}; border: 1px solid {}; border-radius: 13px; font-size: 22px; }} .dock-button:hover {{ background: {}; }}",
            css_color(palette.background), wallpaper,
            css_color(palette.surface), css_color(palette.border),
            css_color(palette.accent_hover), css_color(palette.text_muted),
            css_color(palette.text_muted), css_color(palette.text),
            css_color(palette.accent), css_color(palette.text),
            css_color(palette.text_muted), css_color(palette.surface),
            css_color(palette.border), css_color(palette.surface_elevated),
            css_color(palette.accent), css_color(palette.accent_hover),
            css_color(palette.text), css_color(palette.text_muted),
            css_color(palette.text_muted), css_color(palette.surface),
            css_color(palette.border), css_color(palette.text),
            css_color(palette.surface_elevated), css_color(palette.border),
            css_color(palette.accent)
        );
        let provider = gtk::CssProvider::new();
        if let Err(error) = provider.load_from_data(css.as_bytes()) { eprintln!("AURIX CSS error: {error}"); }
        if let Some(screen) = gtk::gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(&screen, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        window.show_all();
    });
    app.run()
}
