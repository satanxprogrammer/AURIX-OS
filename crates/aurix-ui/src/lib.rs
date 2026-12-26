//! AURIX desktop shell. The shell is a launcher and desktop surface;
//! real application windows are separate processes managed by the X11 window manager.

#[cfg(feature = "slint-ui")]
slint::slint! {
    component AppTile inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        width: 94px;
        height: 88px;
        background: #ffffff08;
        border-radius: 12px;
        border-width: 1px;
        border-color: #ffffff12;
        VerticalLayout {
            alignment: center;
            spacing: 7px;
            Text { text: root.glyph; color: #f3ddff; font-size: 27px; horizontal-alignment: center; }
            Text { text: root.caption; color: #e9def2; font-size: 11px; horizontal-alignment: center; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    component DockItem inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        width: 52px;
        height: 54px;
        background: #ffffff0a;
        border-radius: 12px;
        VerticalLayout {
            alignment: center;
            spacing: 1px;
            Text { text: root.glyph; color: #f5e9ff; font-size: 23px; horizontal-alignment: center; }
            Text { text: root.caption; color: #d8c8e8; font-size: 8px; horizontal-alignment: center; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    component PanelAction inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        height: 38px;
        background: #ffffff0a;
        border-radius: 9px;
        HorizontalLayout {
            padding-left: 10px; padding-right: 10px; spacing: 9px; alignment: center;
            Text { text: root.glyph; color: #ead8fa; font-size: 15px; }
            Text { text: root.caption; color: #eee5f5; font-size: 11px; }
            Rectangle { }
            Text { text: "›"; color: #a993b9; font-size: 16px; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    export component AurixDesktop inherits Window {
        title: "AURIX OS";
        width: 1280px;
        height: 800px;
        full-screen: true;
        background: #100b1b;

        callback launch_app(string);
        callback switch_workspace(int);
        in-out property <string> status_text: "AURIX desktop ready";
        in-out property <string> clock_text: "--:--";
        in-out property <int> active_workspace: 0;
        in-out property <bool> launcher_open: false;
        in-out property <bool> control_center_open: false;

        Rectangle {
            width: 100%; height: 100%;
            background: #171020;

            // Layered dusk wallpaper with a restrained, high-contrast palette.
            Rectangle { width: 100%; height: 72%; background: #241631; }
            Rectangle { x: parent.width * 0.56; y: parent.height * 0.12; width: 190px; height: 190px; border-radius: 95px; background: #efb5df; opacity: 0.88; }
            Rectangle { x: -parent.width * 0.08; y: parent.height * 0.57; width: parent.width * 0.78; height: parent.height * 0.52; border-radius: 220px; background: #4b2857; }
            Rectangle { x: parent.width * 0.30; y: parent.height * 0.64; width: parent.width * 0.82; height: parent.height * 0.46; border-radius: 220px; background: #30203f; }
            Rectangle { x: -parent.width * 0.12; y: parent.height * 0.77; width: parent.width * 0.88; height: parent.height * 0.35; border-radius: 180px; background: #20162f; }
            Rectangle { x: parent.width * 0.42; y: parent.height * 0.80; width: parent.width * 0.80; height: parent.height * 0.30; border-radius: 180px; background: #171020; }

            // Desktop shortcuts launch the real standalone app processes.
            VerticalLayout {
                x: 18px; y: 58px; width: 92px; spacing: 9px;
                AppTile { glyph: "▰"; caption: "Files"; activated => { root.launch_app("files"); } }
                AppTile { glyph: ">_"; caption: "Terminal"; activated => { root.launch_app("terminal"); } }
                AppTile { glyph: "⚙"; caption: "Settings"; activated => { root.launch_app("settings"); } }
                AppTile { glyph: "◈"; caption: "Network"; activated => { root.launch_app("network"); } }
                AppTile { glyph: "▦"; caption: "Tasks"; activated => { root.launch_app("tasks"); } }
            }

            // Top panel: launcher, workspaces, clock and control-center entry.
            Rectangle {
                x: 0px; y: 0px; width: 100%; height: 42px;
                background: #130f1d; opacity: 0.94;
                HorizontalLayout {
                    padding-left: 17px; padding-right: 17px; spacing: 12px; alignment: center;
                    Rectangle {
                        width: 92px; height: 29px; background: #ffffff12; border-radius: 8px;
                        HorizontalLayout {
                            alignment: center; spacing: 7px;
                            Text { text: "◈"; color: #f1d9ff; font-size: 15px; }
                            Text { text: "AURIX"; color: #f7effb; font-size: 10px; font-weight: 700; }
                        }
                        TouchArea { clicked => { root.launcher_open = !root.launcher_open; root.control_center_open = false; } }
                    }
                    Rectangle { width: 1px; height: 18px; background: #ffffff24; }
                    for index in 0..4 : Rectangle {
                        width: 25px; height: 24px;
                        background: root.active_workspace == index ? #b987d8 : #ffffff0c;
                        border-radius: 6px;
                        Text { text: "{index + 1}"; color: root.active_workspace == index ? #20132b : #d8cde2; font-size: 10px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.active_workspace = index; root.switch_workspace(index); } }
                    }
                    Rectangle { }
                    Text { text: root.status_text; color: #bcaec9; font-size: 9px; }
                    Rectangle { width: 1px; height: 18px; background: #ffffff24; }
                    Text { text: root.clock_text; color: #f5edf9; font-size: 12px; }
                    Rectangle {
                        width: 34px; height: 28px; background: root.control_center_open ? #79518f : #ffffff12; border-radius: 7px;
                        Text { text: "☷"; color: #f6eafa; font-size: 16px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.control_center_open = !root.control_center_open; root.launcher_open = false; } }
                    }
                }
            }

            // App launcher. Every tile starts the corresponding real app.
            Rectangle {
                x: 18px; y: 50px; width: 360px; height: 390px;
                visible: root.launcher_open;
                background: #1c1728f5; border-color: #ffffff28; border-width: 1px; border-radius: 16px;
                VerticalLayout {
                    padding: 16px; spacing: 12px;
                    Text { text: "Applications"; color: #f6effb; font-size: 19px; font-weight: 700; }
                    Text { text: "Launch an AURIX application"; color: #bbaec8; font-size: 10px; }
                    HorizontalLayout {
                        spacing: 8px;
                        AppTile { glyph: "▰"; caption: "Files"; activated => { root.launcher_open = false; root.launch_app("files"); } }
                        AppTile { glyph: ">_"; caption: "Terminal"; activated => { root.launcher_open = false; root.launch_app("terminal"); } }
                        AppTile { glyph: "⚙"; caption: "Settings"; activated => { root.launcher_open = false; root.launch_app("settings"); } }
                    }
                    HorizontalLayout {
                        spacing: 8px;
                        AppTile { glyph: "◈"; caption: "Network"; activated => { root.launcher_open = false; root.launch_app("network"); } }
                        AppTile { glyph: "▦"; caption: "Tasks"; activated => { root.launcher_open = false; root.launch_app("tasks"); } }
                        AppTile { glyph: "⬡"; caption: "Store"; activated => { root.launcher_open = false; root.launch_app("store"); } }
                    }
                    Rectangle { }
                    Text { text: "Click outside the launcher by selecting AURIX to close it."; color: #9d8eaa; font-size: 9px; }
                }
            }

            // Control center contains working entry points, not fake hardware toggles.
            Rectangle {
                x: parent.width - 286px; y: 50px; width: 268px; height: 236px;
                visible: root.control_center_open;
                background: #1c1728f5; border-color: #ffffff28; border-width: 1px; border-radius: 15px;
                VerticalLayout {
                    padding: 14px; spacing: 8px;
                    Text { text: "Control center"; color: #f6effb; font-size: 17px; font-weight: 700; }
                    Text { text: "System tools"; color: #bbaec8; font-size: 10px; }
                    PanelAction { glyph: "◈"; caption: "Network settings"; activated => { root.control_center_open = false; root.launch_app("network"); } }
                    PanelAction { glyph: "⚙"; caption: "System settings"; activated => { root.control_center_open = false; root.launch_app("settings"); } }
                    PanelAction { glyph: "▦"; caption: "Running tasks"; activated => { root.control_center_open = false; root.launch_app("tasks"); } }
                    Text { text: "Window controls are provided by the desktop window manager."; color: #9d8eaa; font-size: 9px; }
                }
            }

            // Centered dock with app launchers. App windows are independent X11 windows.
            Rectangle {
                x: (parent.width - 492px) / 2; y: parent.height - 76px;
                width: 492px; height: 62px;
                background: #191426; opacity: 0.94; border-color: #ffffff30; border-width: 1px; border-radius: 17px;
                HorizontalLayout {
                    padding: 5px; spacing: 5px; alignment: center;
                    DockItem { glyph: "⌂"; caption: "Home"; activated => { root.launch_app("home"); } }
                    DockItem { glyph: "▰"; caption: "Files"; activated => { root.launch_app("files"); } }
                    DockItem { glyph: ">_"; caption: "Term"; activated => { root.launch_app("terminal"); } }
                    DockItem { glyph: "⚙"; caption: "Settings"; activated => { root.launch_app("settings"); } }
                    DockItem { glyph: "◈"; caption: "Network"; activated => { root.launch_app("network"); } }
                    DockItem { glyph: "▦"; caption: "Tasks"; activated => { root.launch_app("tasks"); } }
                    DockItem { glyph: "⬡"; caption: "Store"; activated => { root.launch_app("store"); } }
                }
            }
        }
    }
}

#[cfg(feature = "slint-ui")]
pub fn run_aurishell() -> Result<(), slint::PlatformError> {
    use std::{process::Command, time::Duration};
    use slint::{Timer, TimerMode};

    let ui = AurixDesktop::new()?;
    ui.window().set_fullscreen(true);
    let weak = ui.as_weak();

    ui.on_launch_app(move |app| {
        let app_name = app.to_string();
        let result = Command::new("aurix-apps").args(["gui", app_name.as_str()]).spawn();
        if let Some(ui) = weak.upgrade() {
            let message = match result {
                Ok(_) => format!("Opening {app_name}"),
                Err(error) => format!("Cannot start {app_name}: {error}"),
            };
            ui.set_status_text(message.into());
        }
    });

    let weak = ui.as_weak();
    ui.on_switch_workspace(move |workspace| {
        let _ = Command::new("wmctrl").args(["-s", &workspace.to_string()]).status();
        if let Some(ui) = weak.upgrade() {
            ui.set_status_text(format!("Workspace {}", workspace + 1).into());
        }
    });

    let initial_clock = Command::new("date")
        .arg("+%H:%M")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_else(|| "--:--".to_owned());
    ui.set_clock_text(initial_clock.into());

    let clock = Timer::default();
    let weak = ui.as_weak();
    clock.start(TimerMode::Repeated, Duration::from_secs(15), move || {
        if let Some(ui) = weak.upgrade() {
            let value = Command::new("date").arg("+%H:%M").output()
                .ok().filter(|output| output.status.success())
                .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
                .unwrap_or_else(|| "--:--".to_owned());
            ui.set_clock_text(value.into());
        }
    });

    ui.run()
}

pub const fn slint_enabled() -> bool {
    cfg!(feature = "slint-ui")
}
