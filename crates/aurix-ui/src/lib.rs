//! AURIX desktop shell UI. Slint is optional so headless/core builds stay small.

#[cfg(feature = "slint-ui")]
slint::slint! {
    component DockItem inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        width: 54px;
        height: 58px;
        background: #ffffff12;
        border-radius: 13px;
        border-width: 1px;
        border-color: #ffffff20;
        VerticalLayout {
            alignment: center;
            spacing: 1px;
            Text {
                text: root.glyph;
                color: #f5e9ff;
                font-size: 23px;
                horizontal-alignment: center;
            }
            Text {
                text: root.caption;
                color: #d8c8e8;
                font-size: 8px;
                horizontal-alignment: center;
            }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    component FolderTile inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        width: 80px;
        height: 72px;
        background: #ffffff08;
        border-radius: 9px;
        VerticalLayout {
            alignment: center;
            spacing: 4px;
            Text { text: root.glyph; color: #d8c1ff; font-size: 24px; horizontal-alignment: center; }
            Text { text: root.caption; color: #e9def3; font-size: 10px; horizontal-alignment: center; }
        }
    }

    component DesktopShortcut inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        width: 76px;
        height: 68px;
        background: #ffffff08;
        border-radius: 10px;
        VerticalLayout {
            alignment: center;
            spacing: 3px;
            Text { text: root.glyph; color: #f2dfff; font-size: 25px; horizontal-alignment: center; }
            Text { text: root.caption; color: #f0e6f8; font-size: 9px; horizontal-alignment: center; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    export component AurixDesktop inherits Window {
        title: "AURIX OS";
        width: 1280px;
        height: 800px;
        full-screen: true;
        background: #160d27;

        callback launch_app(string);
        in-out property <string> status_text: "AURIX session ready";

        // Desktop wallpaper: layered violet night sky, moon and distant terrain.
        Rectangle {
            width: 100%;
            height: 100%;
            background: #1a0d2d;
            Rectangle { x: 0px; y: 0px; width: 100%; height: 62%; background: #241039; opacity: 0.65; }
            Rectangle { x: parent.width * 0.16; y: parent.height * 0.09; width: 260px; height: 260px; border-radius: 130px; background: #e9a1e8; opacity: 0.92; }
            Rectangle { x: parent.width * 0.18; y: parent.height * 0.11; width: 250px; height: 250px; border-radius: 125px; background: #b96acb; opacity: 0.42; }
            Rectangle { x: 0px; y: parent.height * 0.57; width: 100%; height: 43%; background: #32134a; border-radius: 180px; }
            Rectangle { x: 0px; y: parent.height * 0.69; width: 100%; height: 31%; background: #1b102e; border-radius: 180px; }
            Rectangle { x: 0px; y: parent.height * 0.82; width: 100%; height: 18%; background: #100b20; border-radius: 180px; }
            // Desktop shortcuts remain outside the main window surface.
            DesktopShortcut {
                x: 20px; y: 58px; glyph: "▰"; caption: "Files";
                activated => { root.launch_app("files"); }
            }
            DesktopShortcut {
                x: 20px; y: 138px; glyph: ">_"; caption: "Terminal";
                activated => { root.launch_app("terminal"); }
            }
            DesktopShortcut {
                x: 20px; y: 218px; glyph: "⚙"; caption: "Settings";
                activated => { root.launch_app("settings"); }
            }
            DesktopShortcut {
                x: 20px; y: 298px; glyph: "◈"; caption: "Network";
                activated => { root.launch_app("network"); }
            }
            // Top system panel
            Rectangle {
                x: 0px; y: 0px; width: 100%; height: 34px;
                background: #171323e8;
                HorizontalLayout {
                    padding-left: 13px; padding-right: 13px; spacing: 10px; alignment: center;
                    Text { text: "◢"; color: #f2eaff; font-size: 13px; }
                    Text { text: "AURIX"; color: #f4eaff; font-size: 10px; font-weight: 700; }
                    Rectangle { }
                    Text { text: "19:13   ☼"; color: #f0e9f7; font-size: 11px; }
                    Rectangle { }
                    Text { text: "◆   ▣   ◖))   ⚙   ▣   ▾"; color: #eee4f6; font-size: 12px; }
                }
            }
            // Floating file manager window
            Rectangle {
                x: parent.width * 0.14; y: parent.height * 0.10; width: 72%; height: 78%;
                background: #241b31f2;
                border-color: #a88bbd80; border-width: 1px; border-radius: 11px;
                VerticalLayout {
                    spacing: 0px;
                    Rectangle {
                        height: 34px; background: #1b1726;
                        HorizontalLayout {
                            padding-left: 12px; padding-right: 12px; alignment: center; spacing: 7px;
                            Text { text: "●"; color: #d9c4ed; font-size: 12px; }
                            Text { text: "●"; color: #a98abf; font-size: 12px; }
                            Text { text: "Files — AURIX"; color: #e9def3; font-size: 11px; }
                            Rectangle { }
                            Text { text: "●  ●  ●"; color: #d5a6d6; font-size: 11px; }
                        }
                    }
                    Rectangle {
                        height: 28px; background: #21192d;
                        HorizontalLayout {
                            padding-left: 12px; padding-right: 12px; alignment: center; spacing: 15px;
                            Text { text: "File    Edit    View    Go    Tools"; color: #cdbbdc; font-size: 10px; }
                            Rectangle { }
                            Text { text: "⌕    ▦    ⋮"; color: #dfd0eb; font-size: 12px; }
                        }
                    }
                    HorizontalLayout {
                        spacing: 0px;
                        Rectangle {
                            width: 22%; background: #32213c;
                            VerticalLayout {
                                padding: 10px; spacing: 9px;
                                Text { text: "PLACES"; color: #a98abf; font-size: 9px; }
                                Text { text: "⌂  Home"; color: #f1e6f8; font-size: 11px; }
                                Text { text: "▣  Desktop"; color: #d6c5e2; font-size: 10px; }
                                Text { text: "▤  Documents"; color: #d6c5e2; font-size: 10px; }
                                Text { text: "⇩  Downloads"; color: #d6c5e2; font-size: 10px; }
                                Text { text: "♫  Music"; color: #d6c5e2; font-size: 10px; }
                                Text { text: "▧  Pictures"; color: #d6c5e2; font-size: 10px; }
                                Text { text: "▸  Videos"; color: #d6c5e2; font-size: 10px; }
                                Text { text: "NETWORK"; color: #a98abf; font-size: 9px; }
                                Text { text: "◈  Network"; color: #d6c5e2; font-size: 10px; }
                                Rectangle { }
                            }
                        }
                        Rectangle {
                            background: #281d35;
                            VerticalLayout {
                                padding: 12px; spacing: 10px;
                                Text { text: "⌂   Home"; color: #f2e8f8; font-size: 11px; }
                                HorizontalLayout {
                                    spacing: 8px;
                                    FolderTile { glyph: "▰"; caption: "Desktop"; }
                                    FolderTile { glyph: "▰"; caption: "Documents"; }
                                    FolderTile { glyph: "▰"; caption: "Downloads"; }
                                    FolderTile { glyph: "▰"; caption: "Pictures"; }
                                }
                                HorizontalLayout {
                                    spacing: 10px;
                                    FolderTile { glyph: "♫"; caption: "Music"; }
                                    FolderTile { glyph: "▧"; caption: "Public"; }
                                    FolderTile { glyph: "▷"; caption: "Videos"; }
                                    FolderTile { glyph: "▰"; caption: "Templates"; }
                                }
                                Rectangle { }
                                Text { text: root.status_text; color: #bba7ca; font-size: 9px; }
                            }
                        }
                    }
                }
            }
            // Centered translucent dock
            Rectangle {
                x: (parent.width - 430px) / 2; y: parent.height - 72px; width: 430px; height: 60px;
                background: #211a35d9;
                border-color: #ffffff24; border-width: 1px; border-radius: 17px;
                HorizontalLayout {
                    padding: 5px; spacing: 6px; alignment: center;
                    DockItem { glyph: ">_"; caption: "Term"; activated => { root.launch_app("terminal"); } }
                    DockItem { glyph: "▰"; caption: "Files"; activated => { root.launch_app("files"); } }
                    DockItem { glyph: "⌂"; caption: "Home"; activated => { root.launch_app("home"); } }
                    DockItem { glyph: "▦"; caption: "Tasks"; activated => { root.launch_app("tasks"); } }
                    DockItem { glyph: "◈"; caption: "Network"; activated => { root.launch_app("network"); } }
                    DockItem { glyph: "⚙"; caption: "Settings"; activated => { root.launch_app("settings"); } }
                    DockItem { glyph: "⬡"; caption: "Store"; activated => { root.launch_app("store"); } }
                    DockItem { glyph: "◉"; caption: "Games"; activated => { root.launch_app("games"); } }
                }
            }
        }
    }
}

#[cfg(feature = "slint-ui")]
pub fn run_aurishell() -> Result<(), slint::PlatformError> {
    use std::process::Command;

    let ui = AurixDesktop::new()?;
    ui.window().set_fullscreen(true);
    let weak = ui.as_weak();
    ui.on_launch_app(move |app| {
        let app_name = app.to_string();
        let result = Command::new("aurix-apps").args(["gui", app_name.as_str()]).spawn();
        if let Some(ui) = weak.upgrade() {
            let message = match result {
                Ok(_) => format!("Launching {app_name}…"),
                Err(error) => format!("Could not launch {app_name}: {error}"),
            };
            ui.set_status_text(message.into());
        }
    });
    ui.run()
}

pub const fn slint_enabled() -> bool {
    cfg!(feature = "slint-ui")
}
