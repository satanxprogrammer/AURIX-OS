use hex_toolkit::alignment::Alignment;
use hex_toolkit::application::{Application, ApplicationRuntime};
use hex_toolkit::box_layout::BoxOrientation;
use hex_toolkit::image::Image;
use hex_toolkit::overlay::Overlay;
use hex_toolkit::svg::SvgDocument;
use hex_toolkit::theme::{set_theme, AccentColor, Theme, ThemeDensity};
use hex_toolkit::widget::{Button, Label};
use hex_toolkit::widget_box::WidgetBox;
use hex_toolkit::widget_object::{OwnedWidget, WidgetObject};
use hex_toolkit::window::Window;
use std::env;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

fn error_text(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}

fn apps_binary() -> std::path::PathBuf {
    if let Some(path) = env::var_os("AURIX_APPS_BIN") {
        return path.into();
    }
    env::current_exe()
        .unwrap_or_default()
        .parent()
        .unwrap_or(Path::new("target/debug"))
        .join("aurix-apps")
}

fn launch(app: &'static str) {
    let binary = apps_binary();
    match Command::new(&binary)
        .args(["gui", app])
        .env("WINIT_UNIX_BACKEND", "x11")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .spawn()
    {
        Ok(_) => eprintln!("AURIX: opened {app}"),
        Err(error) => eprintln!(
            "AURIX: could not open {app} using {}: {error}",
            binary.display()
        ),
    }
}

fn pack(
    parent: &WidgetBox,
    child: impl WidgetObject + 'static,
    expand: bool,
    fill: bool,
    padding: u16,
) -> Result<(), String> {
    parent
        .pack_start(OwnedWidget::new(child), expand, fill, padding)
        .map(|_| ())
        .map_err(error_text)
}

fn app_button(glyph: &str, title: &str, description: &str, id: &'static str) -> Button {
    let button = Button::new(format!("{glyph}\n{title}\n{description}"));
    if let Err(error) = button.connect_clicked(move |_| launch(id)) {
        eprintln!("AURIX: could not connect {id} launcher: {error:?}");
    }
    button
}

fn build_desktop(
    app: &Application,
    runtime: &ApplicationRuntime,
) -> Result<(), String> {
    let window = Window::with_environment(&runtime.window_environment())
        .map_err(error_text)?;
    window.set_title(Some("AURIX Desktop")).map_err(error_text)?;
    window.set_default_size(1280, 800);

    let overlay = Overlay::new();
    let wallpaper = SvgDocument::parse(include_bytes!(
        "../../aurix-ui/assets/aurix-wallpaper.svg"
    ))
    .and_then(|svg| svg.render(1280, 800, None))
    .map(|pixels| Image::new_from_pixels(Arc::new(pixels)));

    match wallpaper {
        Ok(image) => {
            overlay
                .add(&OwnedWidget::new(image))
                .map_err(error_text)?;
        }
        Err(error) => {
            eprintln!("AURIX: wallpaper renderer fallback: {error:?}");
            overlay
                .add(&OwnedWidget::new(Label::new("AURIX")))
                .map_err(error_text)?;
        }
    }

    let shell = WidgetBox::new(BoxOrientation::Vertical, 12);
    shell.set_border_width(22);

    let top = WidgetBox::new(BoxOrientation::Horizontal, 14);
    top.set_border_width(12);
    pack(&top, Label::new("◆  AURIX"), false, false, 8)?;
    pack(&top, Label::new("   1     2     3     4   "), false, false, 8)?;
    pack(&top, Label::new("LIGHTWEIGHT  •  RUST  •  HEX TK"), true, false, 8)?;
    pack(&top, Label::new("NETWORK  •  AUDIO  •  14:49"), false, false, 8)?;
    pack(&shell, top, false, true, 4)?;

    let content = WidgetBox::new(BoxOrientation::Vertical, 16);
    pack(&content, Label::new("YOUR SPACE. YOUR WORKFLOW."), false, false, 0)?;
    pack(&content, Label::new("Welcome to AURIX"), false, false, 0)?;
    pack(
        &content,
        Label::new("A lightweight desktop, built around the things you do."),
        false,
        false,
        0,
    )?;

    let first_row = WidgetBox::new(BoxOrientation::Horizontal, 12);
    for (glyph, title, description, id) in [
        ("▰", "Files", "Browse your files", "files"),
        ("◎", "Browser", "Explore the web", "browser"),
        (">_", "Terminal", "Command line", "terminal"),
        ("⚙", "Settings", "Make it yours", "settings"),
    ] {
        pack(
            &first_row,
            app_button(glyph, title, description, id),
            true,
            true,
            4,
        )?;
    }
    pack(&content, first_row, false, true, 0)?;

    let second_row = WidgetBox::new(BoxOrientation::Horizontal, 12);
    for (glyph, title, description, id) in [
        ("◈", "Network", "Connections", "network"),
        ("▦", "Tasks", "System monitor", "tasks"),
        ("⬡", "Store", "Get applications", "store"),
        ("✦", "Games", "Your games", "games"),
    ] {
        pack(
            &second_row,
            app_button(glyph, title, description, id),
            true,
            true,
            4,
        )?;
    }
    pack(&content, second_row, false, true, 0)?;
    pack(
        &content,
        Label::new("Select an application to open it in its own window"),
        false,
        false,
        2,
    )?;

    let content_alignment = Alignment::new(0.5, 0.5, 0.0, 0.0)
        .map_err(error_text)?;
    content_alignment
        .set_child(Some(OwnedWidget::new(content)))
        .map_err(error_text)?;
    pack(&shell, content_alignment, true, true, 0)?;

    let dock = WidgetBox::new(BoxOrientation::Horizontal, 8);
    dock.set_border_width(10);
    for (glyph, id) in [
        ("⌂", "home"),
        ("▰", "files"),
        (">_", "terminal"),
        ("⚙", "settings"),
        ("⬡", "store"),
    ] {
        let button = Button::new(glyph);
        button.set_use_underline(false).ok();
        let app_id: &'static str = id;
        if let Err(error) = button.connect_clicked(move |_| launch(app_id)) {
            eprintln!("AURIX: could not connect dock launcher {app_id}: {error:?}");
        }
        pack(&dock, button, false, false, 2)?;
    }
    let dock_alignment = Alignment::new(0.5, 1.0, 0.0, 0.0)
        .map_err(error_text)?;
    dock_alignment.set_padding(0, 18, 0, 0);
    dock_alignment
        .set_child(Some(OwnedWidget::new(dock)))
        .map_err(error_text)?;
    pack(&shell, dock_alignment, false, true, 0)?;

    let shell_alignment = Alignment::new(0.0, 0.0, 1.0, 1.0)
        .map_err(error_text)?;
    shell_alignment
        .set_child(Some(OwnedWidget::new(shell)))
        .map_err(error_text)?;
    overlay
        .add_overlay(&OwnedWidget::new(shell_alignment))
        .map_err(error_text)?;

    window
        .set_child(Some(&OwnedWidget::new(overlay)))
        .map_err(error_text)?;
    app.add_window(&window).map_err(error_text)?;
    window.widget().show_all().map_err(error_text)?;
    eprintln!("AURIX: HexTk desktop window created");
    Ok(())
}

fn run() -> Result<(), String> {
    set_theme(
        Theme::dark()
            .with_accent(AccentColor::VIOLET)
            .with_density(ThemeDensity::Regular)
            .with_corner_radius(20.0),
    );

    let runtime = ApplicationRuntime::default();
    let app = Application::new(Some("org.aurix.desktop"), &runtime)
        .map_err(error_text)?;
    let callback_app = app.clone();
    let callback_runtime = runtime.clone();
    app.connect_activate(move |_| {
        if let Err(error) = build_desktop(&callback_app, &callback_runtime) {
            eprintln!("AURIX: HexTk desktop startup failed: {error}");
            callback_app.quit();
        }
    });

    let args = env::args().collect::<Vec<_>>();
    app.run(&args).map_err(error_text)?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("aurix-desktop: {error}");
        std::process::exit(1);
    }
}
