//! Shared native UI framework boundary for AURIX first-party applications.
//!
//! Slint is opt-in so console-first and lightweight CLI builds do not pull a
//! desktop windowing stack into their dependency graph.

#[cfg(feature = "slint-ui")]
slint::slint! {
    import { Button } from "std-widgets.slint";

    export component AurixDesktop inherits Window {
        title: "AuriShell — AURIX OS";
        width: 1120px;
        height: 720px;
        background: #0b1220;

        in-out property <string> status_text: "AURIX desktop ready";
        callback launch_app(string);

        VerticalLayout {
            spacing: 0px;

            Rectangle {
                background: #111c2d;
                min-height: 56px;
                HorizontalLayout {
                    padding-left: 24px;
                    padding-right: 24px;
                    alignment: center;
                    spacing: 14px;
                    Text {
                        text: "AURIX";
                        color: #f3f7ff;
                        font-size: 23px;
                        font-weight: 800;
                    }
                    Text {
                        text: "AURISHELL";
                        color: #7e9cbd;
                        font-size: 11px;
                        letter-spacing: 2px;
                    }
                    Rectangle { }
                    Text {
                        text: "LIGHTWEIGHT RUST DESKTOP";
                        color: #91a8c4;
                        font-size: 10px;
                        letter-spacing: 1px;
                    }
                }
            }

            HorizontalLayout {
                spacing: 0px;

                Rectangle {
                    background: #0e1929;
                    width: 218px;
                    VerticalLayout {
                        padding: 18px;
                        spacing: 9px;
                        Text {
                            text: "WORKSPACE";
                            color: #617d9d;
                            font-size: 10px;
                            letter-spacing: 1px;
                        }
                        Button { text: "⌂   Home"; clicked => { root.status_text = "AURIX desktop overview"; } }
                        Button { text: "▣   Files"; clicked => { root.launch_app("files"); } }
                        Button { text: ">_   Terminal"; clicked => { root.launch_app("terminal"); } }
                        Button { text: "⚙   Settings"; clicked => { root.launch_app("settings"); } }
                        Button { text: "◈   Network"; clicked => { root.launch_app("network"); } }
                        Button { text: "▤   Tasks"; clicked => { root.launch_app("tasks"); } }
                        Button { text: "⬡   App Store"; clicked => { root.launch_app("store"); } }
                        Rectangle { }
                        Text {
                            text: "SYSTEM";
                            color: #617d9d;
                            font-size: 10px;
                            letter-spacing: 1px;
                        }
                        Text {
                            text: "Alpine Linux base";
                            color: #9db0c7;
                            font-size: 12px;
                        }
                        Text {
                            text: "musl  •  OpenRC  •  Rust";
                            color: #617d9d;
                            font-size: 10px;
                        }
                    }
                }

                Rectangle {
                    background: #0b1220;
                    VerticalLayout {
                        padding: 30px;
                        spacing: 18px;
                        Text {
                            text: "AURIX OS  /  DESKTOP";
                            color: #6d8baa;
                            font-size: 10px;
                            letter-spacing: 2px;
                        }
                        Text {
                            text: "Your workspace.";
                            color: #f1f6ff;
                            font-size: 34px;
                            font-weight: 700;
                        }
                        Text {
                            text: "A lean Linux foundation with a native Rust desktop.";
                            color: #9aafc8;
                            font-size: 14px;
                        }

                        GridLayout {
                            spacing: 12px;
                            Row {
                                Rectangle {
                                    background: #14243a;
                                    border-color: #294461;
                                    border-width: 1px;
                                    border-radius: 12px;
                                    min-height: 128px;
                                    VerticalLayout {
                                        padding: 18px;
                                        spacing: 8px;
                                        Text { text: "▣  Files"; color: #e9f2ff; font-size: 19px; font-weight: 650; }
                                        Text { text: "Browse, open and manage your files."; color: #91a8c4; wrap: word-wrap; }
                                        Button { text: "Open Files"; clicked => { root.launch_app("files"); } }
                                    }
                                }
                                Rectangle {
                                    background: #14243a;
                                    border-color: #294461;
                                    border-width: 1px;
                                    border-radius: 12px;
                                    min-height: 128px;
                                    VerticalLayout {
                                        padding: 18px;
                                        spacing: 8px;
                                        Text { text: ">_  Terminal"; color: #e9f2ff; font-size: 19px; font-weight: 650; }
                                        Text { text: "Run commands in a native terminal window."; color: #91a8c4; wrap: word-wrap; }
                                        Button { text: "Open Terminal"; clicked => { root.launch_app("terminal"); } }
                                    }
                                }
                            }
                            Row {
                                Rectangle {
                                    background: #14243a;
                                    border-color: #294461;
                                    border-width: 1px;
                                    border-radius: 12px;
                                    min-height: 128px;
                                    VerticalLayout {
                                        padding: 18px;
                                        spacing: 8px;
                                        Text { text: "⚙  Settings"; color: #e9f2ff; font-size: 19px; font-weight: 650; }
                                        Text { text: "Desktop theme and workspace preferences."; color: #91a8c4; wrap: word-wrap; }
                                        Button { text: "Open Settings"; clicked => { root.launch_app("settings"); } }
                                    }
                                }
                                Rectangle {
                                    background: #14243a;
                                    border-color: #294461;
                                    border-width: 1px;
                                    border-radius: 12px;
                                    min-height: 128px;
                                    VerticalLayout {
                                        padding: 18px;
                                        spacing: 8px;
                                        Text { text: "◈  Network"; color: #e9f2ff; font-size: 19px; font-weight: 650; }
                                        Text { text: "Inspect interfaces and manage connections."; color: #91a8c4; wrap: word-wrap; }
                                        Button { text: "Open Network"; clicked => { root.launch_app("network"); } }
                                    }
                                }
                            }
                        }

                        Rectangle {
                            background: #111d2e;
                            border-color: #263c56;
                            border-width: 1px;
                            border-radius: 10px;
                            min-height: 76px;
                            VerticalLayout {
                                padding: 16px;
                                spacing: 6px;
                                Text { text: "SESSION STATUS"; color: #6d8baa; font-size: 10px; letter-spacing: 1px; }
                                Text { text: root.status_text; color: #d8e7f8; font-size: 13px; }
                            }
                        }
                        Rectangle { }
                        Text {
                            text: "AURIX OS  •  Alpine base  •  Native Rust applications";
                            color: #526b88;
                            font-size: 10px;
                        }
                    }
                }
            }
        }
    }
}

/// Start the Slint-backed AuriShell and connect launcher actions to app windows.
#[cfg(feature = "slint-ui")]
pub fn run_aurishell() -> Result<(), slint::PlatformError> {
    use std::process::Command;

    let ui = AurixDesktop::new()?;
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
