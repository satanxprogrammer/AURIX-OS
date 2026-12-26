//! AURIX desktop shell. The shell is a launcher and desktop surface;
//! real application windows are separate processes managed by the X11 window manager.

#[cfg(feature = "slint-ui")]
slint::slint! {
    #[edition = "1.19"]
    component AppTile inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        width: 104px;
        height: 92px;
        background: #ffffff08;
        border-radius: 12px;
        border-width: 1px;
        border-color: #ffffff12;
        VerticalLayout {
            alignment: center;
            spacing: 7px;
            Text { text: root.glyph; color: #f1d7ff; font-size: 27px; horizontal-alignment: center; }
            Text { text: root.caption; color: #f0e7fa; font-size: 11px; horizontal-alignment: center; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    component DesktopShortcut inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        width: 82px;
        height: 76px;
        background: #ffffff00;
        border-width: 0px;
        VerticalLayout {
            alignment: center;
            spacing: 2px;
            Text { text: root.glyph; color: #f7eaff; font-size: 31px; horizontal-alignment: center; }
            Text { text: root.caption; color: #f7eaff; font-size: 10px; horizontal-alignment: center; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    component DockItem inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        in property <bool> running: false;
        callback activated();
        width: 68px;
        height: 60px;
        background: #38244b;
        border-radius: 12px;
        VerticalLayout {
            alignment: center;
            spacing: 1px;
            Text { text: root.glyph; color: #e4c8ff; font-size: 27px; horizontal-alignment: center; }
            Text { text: root.caption; color: #d0b7e5; font-size: 9px; horizontal-alignment: center; }
        }
        Rectangle {
            x: (root.width - 7px) / 2; y: root.height - 5px;
            width: 7px; height: 3px; border-radius: 2px;
            background: root.running ? #d28aff : #6c527d;
        }
        TouchArea { clicked => { root.activated(); } }
    }

    component PanelAction inherits Rectangle {
        in property <string> glyph;
        in property <string> caption;
        callback activated();
        height: 38px;
        background: #eaddec;
        border-radius: 9px;
        HorizontalLayout {
            padding-left: 10px; padding-right: 10px; spacing: 9px; alignment: center;
            Text { text: root.glyph; color: #80568a; font-size: 15px; }
            Text { text: root.caption; color: #584260; font-size: 11px; }
            Rectangle { }
            Text { text: "›"; color: #9a7ba2; font-size: 16px; }
        }
        TouchArea { clicked => { root.activated(); } }
    }

    export component AurixDesktop inherits Window {
        title: "AURIX OS";
        width: 1280px;
        height: 800px;
        full-screen: true;
        background: #10091d;

        callback launch_app(string);
        callback switch_workspace(int);
        callback lock_session();
        callback adjust_volume(int);
        callback toggle_mute();
        in-out property <string> status_text: "AURIX desktop ready";
        in-out property <string> clock_text: "--:--";
        in-out property <string> system_text: "Loading system status";
        in-out property <string> audio_text: "Default output · unavailable";
        in-out property <bool> home_running: false;
        in-out property <bool> files_running: false;
        in-out property <bool> terminal_running: false;
        in-out property <bool> settings_running: false;
        in-out property <bool> network_running: false;
        in-out property <bool> tasks_running: false;
        in-out property <bool> store_running: false;
        in-out property <bool> games_running: false;
        in-out property <int> active_workspace: 0;
        in-out property <bool> launcher_open: false;
        in-out property <string> launcher_query: "";
        in-out property <bool> control_center_open: false;
        in-out property <bool> notification_center_open: false;
        in-out property <string> notification_text: "No new notifications";

        Rectangle {
            width: 100%; height: 100%;
            Image {
                source: @image-url("../assets/aurix-wallpaper.svg");
                width: 100%; height: 100%;
                image-fit: cover;
            }

            // Desktop shortcuts launch the real standalone app processes.
            VerticalLayout {
                x: 18px; y: 64px; width: 104px; spacing: 9px;
                DesktopShortcut { glyph: "▰"; caption: "Files"; activated => { root.launch_app("files"); } }
                DesktopShortcut { glyph: ">_"; caption: "Terminal"; activated => { root.launch_app("terminal"); } }
                DesktopShortcut { glyph: "⚙"; caption: "Settings"; activated => { root.launch_app("settings"); } }
                DesktopShortcut { glyph: "◈"; caption: "Network"; activated => { root.launch_app("network"); } }
                DesktopShortcut { glyph: "▦"; caption: "Tasks"; activated => { root.launch_app("tasks"); } }
            }

            // Top panel: launcher, workspaces, clock and control-center entry.
            Rectangle {
                x: 0px; y: 0px; width: 100%; height: 48px;
                background: #160d27; opacity: 0.94;
                HorizontalLayout {
                    padding-left: 17px; padding-right: 17px; spacing: 12px; alignment: center;
                    Rectangle {
                        width: 92px; height: 29px; background: #30203f; border-radius: 8px;
                        HorizontalLayout {
                            alignment: center; spacing: 7px;
                            Text { text: "◈"; color: #d9b5ff; font-size: 15px; }
                            Text { text: "AURIX"; color: #f1e8ff; font-size: 10px; font-weight: 700; }
                        }
                        TouchArea { clicked => { root.launcher_open = !root.launcher_open; root.control_center_open = false; root.notification_center_open = false; } }
                    }
                    Rectangle { width: 1px; height: 18px; background: #9f8aa3; }
                    Rectangle {
                        width: 25px; height: 24px;
                        background: root.active_workspace == 0 ? #915c94 : #ffffff80;
                        border-radius: 6px;
                        Text { text: "1"; color: root.active_workspace == 0 ? #ffffff : #65536c; font-size: 10px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.active_workspace = 0; root.switch_workspace(0); } }
                    }
                    Rectangle {
                        width: 25px; height: 24px;
                        background: root.active_workspace == 1 ? #915c94 : #ffffff80;
                        border-radius: 6px;
                        Text { text: "2"; color: root.active_workspace == 1 ? #ffffff : #65536c; font-size: 10px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.active_workspace = 1; root.switch_workspace(1); } }
                    }
                    Rectangle {
                        width: 25px; height: 24px;
                        background: root.active_workspace == 2 ? #915c94 : #ffffff80;
                        border-radius: 6px;
                        Text { text: "3"; color: root.active_workspace == 2 ? #ffffff : #65536c; font-size: 10px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.active_workspace = 2; root.switch_workspace(2); } }
                    }
                    Rectangle {
                        width: 25px; height: 24px;
                        background: root.active_workspace == 3 ? #915c94 : #ffffff80;
                        border-radius: 6px;
                        Text { text: "4"; color: root.active_workspace == 3 ? #ffffff : #65536c; font-size: 10px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.active_workspace = 3; root.switch_workspace(3); } }
                    }
                    Rectangle { }
                    Text { text: root.system_text; color: #cbb9dd; font-size: 9px; }
                    Rectangle { width: 1px; height: 18px; background: #9f8aa3; }
                    Text { text: root.clock_text; color: #f6edff; font-size: 12px; font-weight: 700; }
                    Rectangle {
                        width: 34px; height: 28px; background: root.notification_center_open ? #a76be0 : #30203f; border-radius: 7px;
                        Text { text: "◉"; color: #eadbff; font-size: 14px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.notification_center_open = !root.notification_center_open; root.control_center_open = false; root.launcher_open = false; } }
                    }
                    Rectangle {
                        width: 34px; height: 28px; background: root.control_center_open ? #a76be0 : #30203f; border-radius: 7px;
                        Text { text: "☷"; color: #eadbff; font-size: 16px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.control_center_open = !root.control_center_open; root.notification_center_open = false; root.launcher_open = false; } }
                    }
                }
            }

            // App launcher. Every tile starts the corresponding real app.
            Rectangle {
                x: 18px; y: 50px; width: 440px; height: 390px;
                visible: root.launcher_open;
                background: #f8eef5f5; border-color: #dfcfe0; border-width: 1px; border-radius: 16px;
                VerticalLayout {
                    padding: 16px; spacing: 12px;
                    Text { text: "Applications"; color: #3f2e47; font-size: 19px; font-weight: 700; }
                    Text { text: "Search and launch"; color: #88758f; font-size: 10px; }
                    Rectangle {
                        height: 36px; background: #ffffff; border-radius: 8px;
                        border-width: 1px; border-color: #c6a9ca;
                        Text {
                            x: 11px; y: 10px;
                            text: "Search apps…";
                            color: #9989a0; font-size: 11px;
                            visible: root.launcher_query == "";
                        }
                        TextInput {
                            x: 11px; y: 2px; width: parent.width - 22px; height: 32px;
                            vertical-alignment: center;
                            text <=> root.launcher_query;
                            color: #493951; font-size: 12px;
                            input-type: search;
                            accepted => {
                                if root.launcher_query != "" {
                                    root.launch_app(root.launcher_query);
                                    root.launcher_query = "";
                                    root.launcher_open = false;
                                }
                            }
                        }
                    }
                    Text { text: "Type an app name and press Enter, or choose below."; color: #8d7b94; font-size: 9px; }
                    HorizontalLayout {
                        spacing: 8px;
                        AppTile { glyph: "▰"; caption: "Files"; activated => { root.launcher_open = false; root.launch_app("files"); } }
                        AppTile { glyph: ">_"; caption: "Terminal"; activated => { root.launcher_open = false; root.launch_app("terminal"); } }
                        AppTile { glyph: "⚙"; caption: "Settings"; activated => { root.launcher_open = false; root.launch_app("settings"); } }
                        AppTile { glyph: "◈"; caption: "Network"; activated => { root.launcher_open = false; root.launch_app("network"); } }
                    }
                    HorizontalLayout {
                        spacing: 8px;
                        AppTile { glyph: "▦"; caption: "Tasks"; activated => { root.launcher_open = false; root.launch_app("tasks"); } }
                        AppTile { glyph: "⬡"; caption: "Store"; activated => { root.launcher_open = false; root.launch_app("store"); } }
                        AppTile { glyph: "✦"; caption: "Games"; activated => { root.launcher_open = false; root.launch_app("games"); } }
                        AppTile { glyph: "⌂"; caption: "Home"; activated => { root.launcher_open = false; root.launch_app("home"); } }
                    }
                    Rectangle { }
                    Text { text: "Click outside the launcher by selecting AURIX to close it."; color: #8d7b94; font-size: 9px; }
                }
            }

            // Control center contains working entry points, not fake hardware toggles.
            Rectangle {
                x: parent.width - 310px; y: 58px; width: 292px; height: 420px;
                visible: root.control_center_open;
                background: #f8eef5f5; border-color: #dfcfe0; border-width: 1px; border-radius: 15px;
                VerticalLayout {
                    padding: 14px; spacing: 8px;
                    Text { text: "Sound mixer & system"; color: #493951; font-size: 17px; font-weight: 700; }
                    Text { text: root.audio_text; color: #66566f; font-size: 11px; }
                    Text { text: root.system_text; color: #76677e; font-size: 9px; }
                    Text { text: "Output controls"; color: #88758f; font-size: 10px; }
                    PanelAction { glyph: "◈"; caption: "Network settings"; activated => { root.control_center_open = false; root.launch_app("network"); } }
                    PanelAction { glyph: "⚙"; caption: "System settings"; activated => { root.control_center_open = false; root.launch_app("settings"); } }
                    PanelAction { glyph: "▦"; caption: "Running tasks"; activated => { root.control_center_open = false; root.launch_app("tasks"); } }
                    PanelAction { glyph: "−"; caption: "Volume down"; activated => { root.adjust_volume(-5); } }
                    PanelAction { glyph: "+"; caption: "Volume up"; activated => { root.adjust_volume(5); } }
                    PanelAction { glyph: "◖"; caption: "Mute / unmute audio"; activated => { root.toggle_mute(); } }
                    PanelAction { glyph: "⌑"; caption: "Lock session"; activated => { root.control_center_open = false; root.lock_session(); } }
                    Text { text: "Window controls: drag title bars, resize edges, minimize or maximize."; color: #8d7b94; font-size: 9px; }
                }
            }

            // Notification center: exposes recent shell actions without pretending to be a D-Bus daemon.
            Rectangle {
                x: parent.width - 320px; y: 58px; width: 300px; height: 190px;
                visible: root.notification_center_open;
                background: #f8eef5f5; border-color: #dfcfe0; border-width: 1px; border-radius: 15px;
                VerticalLayout {
                    padding: 15px; spacing: 9px;
                    Text { text: "Notifications"; color: #493951; font-size: 17px; font-weight: 700; }
                    Text { text: "Recent AURIX activity"; color: #88758f; font-size: 10px; }
                    Rectangle { height: 1px; background: #ffffff20; }
                    Text { text: root.notification_text; color: #5f4e69; font-size: 12px; wrap: word-wrap; }
                    Rectangle { }
                    Rectangle {
                        width: 74px; height: 27px; background: #ffffff80; border-radius: 7px;
                        Text { text: "Clear"; color: #5f4e69; font-size: 10px; horizontal-alignment: center; vertical-alignment: center; }
                        TouchArea { clicked => { root.notification_text = "No new notifications"; } }
                    }
                }
            }

            // Centered dock with app launchers. App windows are independent X11 windows.
            Rectangle {
                x: (parent.width - 620px) / 2; y: parent.height - 78px;
                width: 620px; height: 70px;
                background: #21142f; opacity: 0.94; border-color: #76538e; border-width: 1px; border-radius: 17px;
                HorizontalLayout {
                    padding: 5px; spacing: 5px; alignment: center;
                    DockItem { glyph: "⌂"; caption: "Home"; running: root.home_running; activated => { root.launch_app("home"); } }
                    DockItem { glyph: "▰"; caption: "Files"; running: root.files_running; activated => { root.launch_app("files"); } }
                    DockItem { glyph: ">_"; caption: "Term"; running: root.terminal_running; activated => { root.launch_app("terminal"); } }
                    DockItem { glyph: "⚙"; caption: "Settings"; running: root.settings_running; activated => { root.launch_app("settings"); } }
                    DockItem { glyph: "◈"; caption: "Network"; running: root.network_running; activated => { root.launch_app("network"); } }
                    DockItem { glyph: "▦"; caption: "Tasks"; running: root.tasks_running; activated => { root.launch_app("tasks"); } }
                    DockItem { glyph: "⬡"; caption: "Store"; running: root.store_running; activated => { root.launch_app("store"); } }
                    DockItem { glyph: "✦"; caption: "Games"; running: root.games_running; activated => { root.launch_app("games"); } }
                }
            }
        }
    }
}

#[cfg(feature = "slint-ui")]
fn audio_status_summary() -> String {
    let summary = system_status_summary();
    summary
        .split_once("  VOL ")
        .map(|(_, value)| format!("Default output · {value}"))
        .unwrap_or_else(|| "Default output · unavailable".to_owned())
}

#[cfg(feature = "slint-ui")]
fn system_status_summary() -> String {
    use std::fs;

    let load = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|value| value.split_whitespace().next().map(str::to_owned))
        .unwrap_or_else(|| "n/a".to_owned());

    let memory_label = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|contents| {
            let field = |name: &str| -> Option<u64> {
                contents
                    .lines()
                    .find(|line| line.starts_with(name))?
                    .split_whitespace()
                    .nth(1)?
                    .parse()
                    .ok()
            };
            let total = field("MemTotal:")?;
            let available = field("MemAvailable:")?;
            let used_percent = total.saturating_sub(available).saturating_mul(100)
                / total.max(1);
            Some(format!("RAM {used_percent}%"))
        })
        .unwrap_or_else(|| "RAM n/a".to_owned());

    let network_up = fs::read_dir("/sys/class/net")
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name() != "lo")
        .any(|entry| fs::read_to_string(entry.path().join("operstate"))
            .map(|state| state.trim() == "up")
            .unwrap_or(false));
    let network_label = if network_up { "NET UP" } else { "NET DOWN" };
    let battery_label = fs::read_dir("/sys/class/power_supply")
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .find_map(|entry| {
            let path = entry.path();
            if fs::read_to_string(path.join("type")).ok()?.trim() != "Battery" {
                return None;
            }
            let percent = fs::read_to_string(path.join("capacity")).ok()?
                .trim().parse::<u8>().ok()?;
            Some(format!("BAT {percent}%"))
        })
        .unwrap_or_else(|| "BAT n/a".to_owned());
    let volume_label = std::process::Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            let value = String::from_utf8_lossy(&output.stdout).to_string();
            let volume = value.split_whitespace().nth(1)?.parse::<f32>().ok()?;
            let suffix = if value.contains("[MUTED]") { " MUTE" } else { "" };
            Some(format!("VOL {}%{suffix}", (volume * 100.0).round() as u32))
        })
        .or_else(|| {
            let output = std::process::Command::new("pactl")
                .args(["get-sink-volume", "@DEFAULT_SINK@"])
                .output()
                .ok()
                .filter(|output| output.status.success())?;
            let value = String::from_utf8_lossy(&output.stdout);
            let percent = value.split_whitespace()
                .find_map(|field| field.strip_suffix('%')?.parse::<u32>().ok())?;
            let muted = std::process::Command::new("pactl")
                .args(["get-sink-mute", "@DEFAULT_SINK@"])
                .output()
                .ok()
                .is_some_and(|output| String::from_utf8_lossy(&output.stdout).contains("yes"));
            Some(format!("VOL {percent}%{}", if muted { " MUTE" } else { "" }))
        })
        .unwrap_or_else(|| "VOL n/a".to_owned());
    format!("LOAD {load}  {memory_label}  {network_label}  {battery_label}  {volume_label}")
}

#[cfg(feature = "slint-ui")]
fn push_notification(ui: &AurixDesktop, message: &str) {
    let previous = ui.get_notification_text().to_string();
    let history = if previous == "No new notifications" {
        message.to_owned()
    } else {
        format!("{message}\n{previous}")
    };
    let trimmed = history.lines().take(5).collect::<Vec<_>>().join("\n");
    ui.set_notification_text(trimmed.into());
}

#[cfg(feature = "slint-ui")]
fn send_system_notification(summary: &str, body: &str) {
    let _ = std::process::Command::new("notify-send")
        .args(["--app-name=AURIX OS", summary, body])
        .spawn();
}

#[cfg(feature = "slint-ui")]
fn run_audio_command(wpctl_args: &[&str], pactl_args: &[&str]) -> Result<(), String> {
    use std::process::Command;

    let mut failures = Vec::new();
    for (program, args) in [("wpctl", wpctl_args), ("pactl", pactl_args)] {
        match Command::new(program).args(args).status() {
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => failures.push(format!("{program} exited with {status}")),
            Err(error) => failures.push(format!("{program}: {error}")),
        }
    }
    Err(format!("Audio control unavailable ({})", failures.join("; ")))
}

#[cfg(feature = "slint-ui")]
pub fn run_aurishell() -> Result<(), slint::PlatformError> {
    use std::{process::Command, time::Duration};
    use slint::{Timer, TimerMode};

    let ui = AurixDesktop::new()?;
    ui.window().set_fullscreen(true);
    let weak = ui.as_weak();

    ui.on_launch_app(move |app| {
        let requested = app.to_string();
        let normalized = requested.trim().to_ascii_lowercase();
        let app_name = match normalized.as_str() {
            "file" | "files" | "file manager" | "explorer" => "files".to_owned(),
            "term" | "terminal" | "console" => "terminal".to_owned(),
            "settings" | "preferences" | "control panel" => "settings".to_owned(),
            "task" | "tasks" | "task manager" => "tasks".to_owned(),
            "store" | "app store" | "software" => "store".to_owned(),
            "network" | "wifi" | "internet" => "network".to_owned(),
            "game" | "games" | "game center" => "games".to_owned(),
            "home" | "applications" | "app launcher" => "home".to_owned(),
            _ => normalized,
        };
        let window_title = match app_name.as_str() {
            "files" => "AURIFILES",
            "terminal" => "AURITERM",
            "settings" => "AURISETTINGS",
            "tasks" => "AURITASK",
            "store" => "AURISTORE",
            "network" => "AURINETWORK",
            "games" => "AURIGAME CENTER",
            _ => "AURIX APPLICATIONS",
        };
        let existing_windows = Command::new("wmctrl")
            .arg("-l")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
            .unwrap_or_default();
        let focused = existing_windows.lines().any(|line| line.contains(window_title))
            && Command::new("wmctrl")
                .args(["-a", window_title])
                .status()
                .map(|status| status.success())
                .unwrap_or(false);
        let message = if focused {
            format!("Focused {app_name}")
        } else {
            let app_binary = std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(|parent| parent.join("aurix-apps")))
                .filter(|path| path.is_file())
                .unwrap_or_else(|| std::path::PathBuf::from("aurix-apps"));
            match Command::new(&app_binary)
                .args(["gui", app_name.as_str()])
                .spawn()
            {
                Ok(child) => {
                    let title = window_title.to_owned();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(700));
                        let _ = Command::new("wmctrl").args(["-a", &title]).status();
                        drop(child);
                    });
                    format!("Opening {app_name}")
                }
                Err(error) => format!("Cannot start {app_name} using {}: {error}", app_binary.display()),
            }
        };
        send_system_notification("AURIX application", &message);
        if let Some(ui) = weak.upgrade() {
            push_notification(&ui, &message);
            ui.set_status_text(message.into());
        }
    });

    let weak = ui.as_weak();
    ui.on_switch_workspace(move |workspace| {
        let _ = Command::new("wmctrl").args(["-s", &workspace.to_string()]).status();
        if let Some(ui) = weak.upgrade() {
            let message = format!("Workspace {}", workspace + 1);
            send_system_notification("Workspace changed", &message);
            push_notification(&ui, &message);
            ui.set_status_text(message.into());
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

    ui.set_system_text(system_status_summary().into());
    ui.set_audio_text(audio_status_summary().into());

    let volume_weak = ui.as_weak();
    ui.on_adjust_volume(move |delta| {
        let amount = if delta >= 0 { "5%+" } else { "5%-" };
        let result = run_audio_command(
            &["set-volume", "@DEFAULT_AUDIO_SINK@", amount],
            &["set-sink-volume", "@DEFAULT_SINK@", amount],
        );
        let message = match result {
            Ok(()) => format!("Audio volume adjusted {amount}"),
            Err(error) => error,
        };
        send_system_notification("Audio", &message);
        if let Some(ui) = volume_weak.upgrade() {
            ui.set_system_text(system_status_summary().into());
            ui.set_audio_text(audio_status_summary().into());
            push_notification(&ui, &message);
            ui.set_status_text(message.into());
        }
    });

    let mute_weak = ui.as_weak();
    ui.on_toggle_mute(move || {
        let result = run_audio_command(
            &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"],
            &["set-sink-mute", "@DEFAULT_SINK@", "toggle"],
        );
        let message = match result {
            Ok(()) => "Audio mute toggled".to_owned(),
            Err(error) => error,
        };
        send_system_notification("Audio", &message);
        if let Some(ui) = mute_weak.upgrade() {
            ui.set_system_text(system_status_summary().into());
            ui.set_audio_text(audio_status_summary().into());
            push_notification(&ui, &message);
            ui.set_status_text(message.into());
        }
    });

    let lock_weak = ui.as_weak();
    ui.on_lock_session(move || {
        let result = Command::new("loginctl").args(["lock-session"]).status();
        if let Some(ui) = lock_weak.upgrade() {
            let message = match result {
                Ok(status) if status.success() => "Lock request sent to the session manager".to_owned(),
                Ok(status) => format!("Session lock unavailable (exit {})", status),
                Err(error) => format!("Cannot request session lock: {error}"),
            };
            send_system_notification("Session", &message);
            push_notification(&ui, &message);
            ui.set_status_text(message.into());
        }
    });

    let clock = Timer::default();
    let weak = ui.as_weak();
    clock.start(TimerMode::Repeated, Duration::from_secs(15), move || {
        if let Some(ui) = weak.upgrade() {
            let value = Command::new("date").arg("+%H:%M").output()
                .ok().filter(|output| output.status.success())
                .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
                .unwrap_or_else(|| "--:--".to_owned());
            ui.set_clock_text(value.into());
            ui.set_system_text(system_status_summary().into());
            ui.set_audio_text(audio_status_summary().into());
        }
    });

    let window_timer = Timer::default();
    let weak = ui.as_weak();
    window_timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        if let Some(ui) = weak.upgrade() {
            poll_window_state(&ui);
        }
    });

    ui.run()
}

#[cfg(feature = "slint-ui")]
fn poll_window_state(ui: &AurixDesktop) {
    use std::process::Command;

    let windows = Command::new("wmctrl").arg("-l").output().ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    let is_open = |title: &str| windows.lines().any(|line| line.contains(title));
    ui.set_home_running(is_open("AURIX APPLICATIONS"));
    ui.set_files_running(is_open("AURIFILES"));
    ui.set_terminal_running(is_open("AURITERM"));
    ui.set_settings_running(is_open("AURISETTINGS"));
    ui.set_network_running(is_open("AURINETWORK"));
    ui.set_tasks_running(is_open("AURITASK"));
    ui.set_store_running(is_open("AURISTORE"));
    ui.set_games_running(is_open("AURIGAME CENTER"));

    if let Some(workspace) = Command::new("wmctrl").arg("-d").output().ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .and_then(|output| output.lines()
            .find(|line| line.split_whitespace().nth(1) == Some("*"))
            .and_then(|line| line.split_whitespace().next()?.parse::<i32>().ok()))
    {
        ui.set_active_workspace(workspace.clamp(0, 3));
    }
}

pub const fn slint_enabled() -> bool {
    cfg!(feature = "slint-ui")
}
