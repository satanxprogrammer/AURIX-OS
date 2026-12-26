//! Shared native UI framework boundary for AURIX first-party applications.
//!
//! Slint is opt-in so console-first and lightweight CLI builds do not pull a
//! desktop windowing stack into their dependency graph.

#[cfg(feature = "slint-ui")]
slint::slint! {
    component AurixButton inherits Rectangle {
        in property <string> text;
        callback clicked();
        height: 34px;
        background: #1b2d49;
        border-color: #35577e;
        border-width: 1px;
        border-radius: 8px;
        Text {
            text: root.text;
            color: #e7f0ff;
            font-size: 12px;
            font-weight: 600;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
        TouchArea { clicked => { root.clicked(); } }
    }

    component AppTile inherits Rectangle {
        in property <string> glyph;
        in property <string> app_name;
        in property <string> detail;
        callback open();
        background: #17243a;
        border-color: #293e5c;
        border-width: 1px;
        border-radius: 12px;
        min-height: 142px;
        VerticalLayout {
            padding: 15px;
            spacing: 7px;
            Text { text: root.glyph; color: #82b9ff; font-size: 24px; }
            Text { text: root.app_name; color: #edf4ff; font-size: 16px; font-weight: 700; }
            Text { text: root.detail; color: rgb(142, 165, 194); font-size: 11px; wrap: word-wrap; }
            AurixAurixButton { text: "Open application"; clicked => { root.open(); } }
        }
    }

    export component AurixDesktop inherits Window {
        title: "AuriShell — AURIX OS";
        width: 1180px;
        height: 760px;
        full-screen: true;
        background: #0a101b;

        in-out property <string> status_text: "All systems ready";
        in-out property <string> active_section: "Overview";
        callback launch_app(string);

        VerticalLayout {
            spacing: 0px;

            // System bar
            Rectangle {
                background: #111c2b;
                min-height: 54px;
                HorizontalLayout {
                    padding-left: 22px;
                    padding-right: 22px;
                    alignment: center;
                    spacing: 12px;
                    Rectangle { width: 27px; height: 27px; background: #438de8; border-radius: 8px;
                        Text { text: "A"; color: #ffffff; font-size: 17px; font-weight: 800; horizontal-alignment: center; vertical-alignment: center; }
                    }
                    Text { text: "AURIX"; color: #f3f7ff; font-size: 19px; font-weight: 800; }
                    Text { text: "OS"; color: #7fa7d4; font-size: 11px; }
                    Rectangle { }
                    Text { text: "WORKSPACE  01"; color: #829ab8; font-size: 10px; letter-spacing: 1px; }
                    Rectangle { width: 1px; height: 20px; background: #2b3a50; }
                    Text { text: "●  SYSTEM ONLINE"; color: #83d6b0; font-size: 10px; }
                }
            }

            HorizontalLayout {
                spacing: 0px;

                // Navigation rail
                Rectangle {
                    background: #0e1827;
                    width: 208px;
                    VerticalLayout {
                        padding: 15px;
                        spacing: 8px;
                        Text { text: "YOUR SPACE"; color: #607b9b; font-size: 10px; letter-spacing: 1px; }
                        Button { text: "⌂   Overview"; clicked => { root.active_section = "Overview"; root.status_text = "Desktop overview"; } }
                        Button { text: "▣   Files"; clicked => { root.launch_app("files"); } }
                        Button { text: ">_   Terminal"; clicked => { root.launch_app("terminal"); } }
                        Button { text: "⌘   Tasks"; clicked => { root.launch_app("tasks"); } }
                        Button { text: "◈   Network"; clicked => { root.launch_app("network"); } }
                        Button { text: "⚙   Settings"; clicked => { root.launch_app("settings"); } }
                        Rectangle { height: 1px; background: #26364b; }
                        Text { text: "DISCOVER"; color: #607b9b; font-size: 10px; letter-spacing: 1px; }
                        Button { text: "⬡   App Store"; clicked => { root.launch_app("store"); } }
                        Button { text: "▸   Game Center"; clicked => { root.launch_app("games"); } }
                        Rectangle { }
                        Rectangle {
                            background: #14243a;
                            border-radius: 10px;
                            min-height: 88px;
                            VerticalLayout {
                                padding: 11px;
                                spacing: 5px;
                                Text { text: "AURIX CORE"; color: #8dbaff; font-size: 10px; font-weight: 700; }
                                Text { text: "Alpine Linux"; color: #e0eafa; font-size: 12px; }
                                Text { text: "musl  ·  OpenRC  ·  Rust"; color: #8299b6; font-size: 9px; }
                            }
                        }
                    }
                }

                // Main dashboard
                Rectangle {
                    background: #0b1425;
                    Rectangle { x: 360px; y: 80px; width: 560px; height: 560px; background: #142b4c; border-radius: 280px; opacity: 0.38; }
                    Rectangle { x: 620px; y: 220px; width: 340px; height: 340px; background: #20345a; border-radius: 170px; opacity: 0.32; }
                    VerticalLayout {
                        padding: 26px;
                        spacing: 17px;

                        Text { text: "AURIX OS   /   DESKTOP"; color: #6e8baa; font-size: 10px; letter-spacing: 2px; }
                        HorizontalLayout {
                            alignment: center;
                            spacing: 10px;
                            VerticalLayout {
                                spacing: 4px;
                                Text { text: "A desktop that stays out of your way."; color: #f0f5ff; font-size: 28px; font-weight: 750; }
                                Text { text: "AURIX workspace  /  Lightweight by design"; color: #91a6c0; font-size: 13px; }
                            }
                            Rectangle { }
                            Button { text: "Open Terminal"; clicked => { root.launch_app("terminal"); } }
                        }

                        // Workspace status cards
                        GridLayout {
                            spacing: 10px;
                            Row {
                                Rectangle {
                                    background: #12253a; border-color: #244363; border-width: 1px; border-radius: 10px; min-height: 68px;
                                    VerticalLayout { padding: 12px; spacing: 4px;
                                        Text { text: "DESKTOP"; color: #7f9bb9; font-size: 9px; letter-spacing: 1px; }
                                        Text { text: "AuriShell"; color: #eaf2ff; font-size: 16px; font-weight: 700; }
                                    }
                                }
                                Rectangle {
                                    background: #122b2a; border-color: #24504a; border-width: 1px; border-radius: 10px; min-height: 68px;
                                    VerticalLayout { padding: 12px; spacing: 4px;
                                        Text { text: "SESSION"; color: #82b9a9; font-size: 9px; letter-spacing: 1px; }
                                        Text { text: "Running"; color: #c5f3df; font-size: 16px; font-weight: 700; }
                                    }
                                }
                                Rectangle {
                                    background: #202039; border-color: #3c3d66; border-width: 1px; border-radius: 10px; min-height: 68px;
                                    VerticalLayout { padding: 12px; spacing: 4px;
                                        Text { text: "APP LAYER"; color: #a4a1d8; font-size: 9px; letter-spacing: 1px; }
                                        Text { text: "Native Rust"; color: #e4e1ff; font-size: 16px; font-weight: 700; }
                                    }
                                }
                            }
                        }

                        Text { text: "PINNED APPLICATIONS"; color: #6e8baa; font-size: 10px; letter-spacing: 1px; }
                        GridLayout {
                            spacing: 11px;
                            Row {
                                AppTile { glyph: "▣"; app_name: "Files"; detail: "Browse folders and manage documents."; open => { root.launch_app("files"); } }
                                AppTile { glyph: ">_"; app_name: "Terminal"; detail: "A native shell with interactive commands."; open => { root.launch_app("terminal"); } }
                                AppTile { glyph: "⚙"; app_name: "Settings"; detail: "Personalize your desktop and workspaces."; open => { root.launch_app("settings"); } }
                            }
                            Row {
                                AppTile { glyph: "◈"; app_name: "Network"; detail: "Inspect connections and Wi-Fi status."; open => { root.launch_app("network"); } }
                                AppTile { glyph: "▤"; app_name: "Tasks"; detail: "View processes, memory and uptime."; open => { root.launch_app("tasks"); } }
                                AppTile { glyph: "⬡"; app_name: "App Store"; detail: "Explore the AURIX application catalogue."; open => { root.launch_app("store"); } }
                            }
                        }

                        Rectangle {
                            background: #111d2c;
                            border-color: #293c54;
                            border-width: 1px;
                            border-radius: 10px;
                            min-height: 58px;
                            HorizontalLayout {
                                padding-left: 14px; padding-right: 14px; alignment: center; spacing: 10px;
                                Rectangle { width: 7px; height: 7px; background: #78d6aa; border-radius: 4px; }
                                VerticalLayout {
                                    spacing: 3px;
                                    Text { text: "ACTIVITY"; color: #718ba9; font-size: 9px; letter-spacing: 1px; }
                                    Text { text: root.status_text; color: #d6e4f5; font-size: 12px; }
                                }
                                Rectangle { }
                                Button { text: "Game Center"; clicked => { root.launch_app("games"); } }
                            }
                        }
                        Rectangle { }
                        HorizontalLayout {
                            Text { text: "AURIX OS  ·  Alpine base  ·  Lightweight Rust desktop"; color: #526983; font-size: 9px; }
                            Rectangle { }
                            Text { text: "AURIX DESKTOP"; color: #526983; font-size: 9px; letter-spacing: 1px; }
                        }
                    }
                }
            }
        }
    }
}

/// Start AuriShell and connect launcher actions to independent first-party app windows.
#[cfg(feature = "slint-ui")]
pub fn run_aurishell() -> Result<(), slint::PlatformError> {
    use std::process::Command;

    let ui = AurixDesktop::new()?;
    ui.window().set_fullscreen(true);
    let weak = ui.as_weak();
    ui.on_launch_app(move |app| {
        let app_name = app.to_string();
        let result = Command::new("aurix-apps")
            .args(["gui", app_name.as_str()])
            .spawn();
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

/// Reports whether this build includes the optional Slint frontend.
pub const fn slint_enabled() -> bool {
    cfg!(feature = "slint-ui")
}
