//! Shared native UI framework boundary for AURIX first-party applications.
//!
//! Slint is opt-in so console-first and lightweight CLI builds do not pull a
//! desktop windowing stack into their dependency graph.

#[cfg(feature = "slint-ui")]
slint::slint! {
    import { Button } from "std-widgets.slint";

    export component AurixDesktop inherits Window {
        title: "AuriShell — AURIX OS";
        width: 960px;
        height: 640px;
        min-width: 640px;
        min-height: 420px;
        background: #101927;

        in-out property <string> active_app: "Home";
        in-out property <string> status_text: "AURIX native desktop session";

        VerticalLayout {
            spacing: 0px;

            Rectangle {
                background: #172231;
                min-height: 54px;
                HorizontalLayout {
                    padding-left: 22px;
                    padding-right: 22px;
                    alignment: center;
                    spacing: 12px;
                    Text {
                        text: "AURIX";
                        color: #f2f6fc;
                        font-size: 22px;
                        font-weight: 700;
                    }
                    Text {
                        text: "AURISHELL";
                        color: #8fa3bc;
                        font-size: 12px;
                    }
                    Rectangle { }
                    Text {
                        text: "NATIVE SESSION";
                        color: #9aacc2;
                        font-size: 11px;
                    }
                }
            }

            HorizontalLayout {
                spacing: 0px;

                Rectangle {
                    background: #131d2a;
                    width: 190px;
                    VerticalLayout {
                        padding: 18px;
                        spacing: 10px;
                        Text {
                            text: "WORKSPACE";
                            color: #71839b;
                            font-size: 11px;
                        }
                        Button { text: "⌂  Home"; clicked => { root.active_app = "Home"; root.status_text = "Desktop overview"; } }
                        Button { text: "▣  Files"; clicked => { root.active_app = "Files"; root.status_text = "Files app integration is being connected"; } }
                        Button { text: ">_  Terminal"; clicked => { root.active_app = "Terminal"; root.status_text = "Terminal app integration is being connected"; } }
                        Button { text: "⚙  Settings"; clicked => { root.active_app = "Settings"; root.status_text = "Settings app integration is being connected"; } }
                        Button { text: "◈  Network"; clicked => { root.active_app = "Network"; root.status_text = "Network status is provided by AuriNetwork"; } }
                        Rectangle { }
                        Text {
                            text: "RUST-FIRST USERSPACE";
                            color: #5f7188;
                            font-size: 10px;
                        }
                    }
                }

                Rectangle {
                    background: #101927;
                    VerticalLayout {
                        padding: 28px;
                        spacing: 16px;
                        Text {
                            text: "AURIX OS  /  DESKTOP";
                            color: #7d91aa;
                            font-size: 11px;
                        }
                        Text {
                            text: root.active_app == "Home" ? "Welcome to AURIX" : root.active_app;
                            color: #f2f5fa;
                            font-size: 30px;
                            font-weight: 700;
                        }
                        Text {
                            text: root.status_text;
                            color: #9aacc2;
                            font-size: 14px;
                        }
                        Rectangle {
                            background: #192331;
                            border-color: #2f435a;
                            border-width: 1px;
                            border-radius: 12px;
                            VerticalLayout {
                                padding: 22px;
                                spacing: 12px;
                                Text {
                                    text: "Native desktop foundation";
                                    color: #eaf1f9;
                                    font-size: 18px;
                                }
                                Text {
                                    text: "Slint frontend  •  Rust userspace  •  Smithay Wayland compositor";
                                    color: #9aacc2;
                                    wrap: word-wrap;
                                }
                                Text {
                                    text: "This is the first integrated shell frontend. App process hosting, window management, and direct DRM/KMS presentation remain separate integration milestones.";
                                    color: #8fa3bc;
                                    wrap: word-wrap;
                                }
                            }
                        }
                        Rectangle { }
                        Text {
                            text: "AURIX OS  •  Lightweight native desktop";
                            color: #5f7188;
                            font-size: 11px;
                        }
                    }
                }
            }
        }
    }
}

/// Start the Slint-backed AuriShell desktop window.
#[cfg(feature = "slint-ui")]
pub fn run_aurishell() -> Result<(), slint::PlatformError> {
    AurixDesktop::new()?.run()
}

/// Reports whether this build includes the optional Slint frontend.
pub const fn slint_enabled() -> bool {
    cfg!(feature = "slint-ui")
}
