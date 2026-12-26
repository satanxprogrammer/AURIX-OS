use aurix_apps::{list_directory, system_snapshot, STORE_CATALOG};
use aurix_apps::network;
#[cfg(feature = "gui")]
use aurix_apps::{default_settings, load_settings, render_app_lines, run_program, save_settings, AppPage, FileEntry};
#[cfg(feature = "gui")]
use aurix_core::{AurixConfig, LayoutMode};
use std::{env, path::PathBuf, process};

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    let result = match command.as_str() {
        "files" => {
            let path = args.next().map(PathBuf::from).unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            match list_directory(&path) {
                Ok(entries) => {
                    println!("AuriFiles — {}", path.display());
                    for entry in entries {
                        println!("{:<6} {:<36} {:>10} bytes", if entry.is_directory { "[DIR]" } else { "[FILE]" }, entry.name, entry.size_bytes);
                    }
                    Ok(())
                }
                Err(error) => Err(error),
            }
        }
        "tasks" => match system_snapshot() {
            Ok(snapshot) => {
                println!("AuriTask — {} processes", snapshot.processes.len());
                if let Some(total) = snapshot.total_memory_kib { println!("Memory: {} MiB total, {} MiB available", total / 1024, snapshot.available_memory_kib.unwrap_or(0) / 1024); }
                if let Some(uptime) = snapshot.uptime_seconds { println!("Uptime: {}h {}m", uptime / 3600, (uptime % 3600) / 60); }
                println!("{:>7}  {:>10}  NAME", "PID", "RSS KiB");
                for item in snapshot.processes.iter().take(30) { println!("{:>7}  {:>10}  {}", item.pid, item.memory_kib, item.name); }
                Ok(())
            }
            Err(error) => Err(error),
        },
        "network" => network_cli(args.collect()),
        "store" => {
            println!("AuriStore — offline catalogue");
            for item in STORE_CATALOG { println!("{:<18} installed — {}", item.id, item.description); }
            println!("Package installation and repository sync are not implemented yet.");
            Ok(())
        }
        #[cfg(feature = "gui")]
        "gui" => run_gui().map_err(|e| e.to_string()),
        "help" | "--help" | "-h" => {
            println!("AURIX standalone apps\n\nUsage: aurix-apps <gui|files|tasks|network|store> [args]\n  gui           Open the native graphical app hub\n  files [path]  Browse a directory in the terminal\n  tasks         Inspect Linux processes and memory\n  network       Inspect and control NetworkManager Wi-Fi\n  store         View the offline app catalogue\n\nBuild the GUI with: cargo run -p aurix-apps --features gui -- gui");
            Ok(())
        }
        other => Err(format!("unknown app command: {other}")),
    };
    if let Err(error) = result { eprintln!("aurix-apps: {error}"); process::exit(1); }
}

fn network_cli(args: Vec<String>) -> Result<(), String> {
    match args.first().map(String::as_str).unwrap_or("status") {
        "status" => {
            let snapshot = network::snapshot()?;
            println!("Wi-Fi: {}", if snapshot.wifi_enabled { "enabled" } else { "disabled" });
            println!("Interface: {}", snapshot.interface.as_deref().unwrap_or("none"));
            println!("State: {}", snapshot.state);
            println!("Active profile: {}", snapshot.active_connection.as_deref().unwrap_or("none"));
            println!("IPv4: {}", if snapshot.ipv4_addresses.is_empty() { "none".to_owned() } else { snapshot.ipv4_addresses.join(", ") });
            println!("Gateway: {}", snapshot.gateway.as_deref().unwrap_or("none"));
            println!("DNS: {}", if snapshot.dns_servers.is_empty() { "none".to_owned() } else { snapshot.dns_servers.join(", ") });
            println!("Nearby networks:");
            for item in snapshot.networks {
                println!("{} {:>3}%  {:<24} {}", if item.in_use { "*" } else { " " }, item.signal, item.ssid, item.security);
            }
        }
        "on" => network::set_wifi_enabled(true)?,
        "off" => network::set_wifi_enabled(false)?,
        "scan" => { network::rescan()?; println!("Wi-Fi scan requested."); }
        "disconnect" => network::disconnect_wifi()?,
        "connect" => {
            let profile = args.get(1).ok_or("usage: aurix-apps network connect <saved-profile-name>")?;
            network::connect_saved_profile(profile)?;
        }
        _ => return Err("usage: aurix-apps network [status|on|off|scan|disconnect|connect <saved-profile>]".into()),
    }
    Ok(())
}

#[cfg(feature = "gui")]
#[derive(Debug)]
struct AppState {
    page: AppPage,
    network: Option<network::NetworkSnapshot>,
    previous_page: AppPage,
    current_dir: PathBuf,
    files: Vec<FileEntry>,
    selected: usize,
    preview: Option<Vec<String>>,
    config: AurixConfig,
    settings_path: PathBuf,
    terminal_input: String,
    terminal_output: Vec<String>,
    notice: String,
}

#[cfg(feature = "gui")]
impl AppState {
    fn new() -> Self {
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let settings_path = home.join(".config/aurix/aurix.conf");
        let config = load_settings(&settings_path).unwrap_or_else(|_| default_settings());
        let current_dir = env::current_dir().unwrap_or(home);
        let mut state = Self {
            page: AppPage::Home,
            network: None,
            previous_page: AppPage::Home,
            current_dir,
            files: Vec::new(),
            selected: 0,
            preview: None,
            config,
            settings_path,
            terminal_input: String::new(),
            terminal_output: vec!["AuriTerm — direct process runner".into(), "Enter: run program + arguments; no shell expansion.".into()],
            notice: "Ready".into(),
        };
        state.refresh_files();
        state
    }

    fn refresh_files(&mut self) {
        match list_directory(&self.current_dir) {
            Ok(entries) => { self.files = entries; self.selected = self.selected.min(self.files.len().saturating_sub(1)); self.notice = format!("{} items", self.files.len()); }
            Err(error) => { self.files.clear(); self.notice = error; }
        }
    }

    fn open(&mut self, page: AppPage) {
        self.previous_page = self.page;
        self.page = page;
        self.selected = 0;
        self.preview = None;
        if page == AppPage::Tasks { self.notice = "Live process snapshot".into(); }
        if page == AppPage::Files { self.refresh_files(); }
        if page == AppPage::Network { self.refresh_network(); }
    }

    fn refresh_network(&mut self) {
        match network::snapshot() { Ok(snapshot) => { self.network = Some(snapshot); self.notice = "Network status refreshed".into(); }, Err(error) => self.notice = error }
    }

    fn back(&mut self) {
        if self.preview.is_some() { self.preview = None; return; }
        if self.page == AppPage::Files {
            if let Some(parent) = self.current_dir.parent() { self.current_dir = parent.to_path_buf(); self.refresh_files(); return; }
        }
        self.page = AppPage::Home;
        self.selected = 0;
    }

    fn activate(&mut self) {
        match self.page {
            AppPage::Home => {
                let page = match self.selected { 0 => AppPage::Files, 1 => AppPage::Terminal, 2 => AppPage::Settings, 3 => AppPage::Tasks, 4 => AppPage::Store, _ => AppPage::Network };
                self.open(page);
            }
            AppPage::Files => {
                if self.preview.is_some() { return; }
                if let Some(entry) = self.files.get(self.selected).cloned() {
                    if entry.is_directory { self.current_dir = entry.path; self.refresh_files(); }
                    else {
                        match std::fs::read_to_string(&entry.path) {
                            Ok(contents) => self.preview = Some(contents.lines().take(80).map(str::to_owned).collect()),
                            Err(error) => self.notice = format!("Preview unavailable: {error}"),
                        }
                    }
                }
            }
            AppPage::Terminal => self.run_terminal_command(),
            AppPage::Settings => self.save_current_settings(),
            AppPage::Network => self.network_action(),
            AppPage::Tasks | AppPage::Store => {}
        }
    }

    fn network_action(&mut self) {
        let Some(snapshot) = self.network.clone() else { self.refresh_network(); return; };
        let result = match self.selected {
            0 => network::set_wifi_enabled(!snapshot.wifi_enabled),
            1 => network::rescan(),
            2 => network::disconnect_wifi(),
            index => snapshot.networks.get(index.saturating_sub(3))
                .ok_or_else(|| "select a listed Wi-Fi network".to_owned())
                .and_then(|item| network::connect_saved_profile(&item.ssid)),
        };
        self.notice = match result { Ok(()) => "Network command completed".into(), Err(error) => error };
        self.refresh_network();
    }

    fn run_terminal_command(&mut self) {
        let command = self.terminal_input.trim().to_owned();
        self.terminal_input.clear();
        if command.is_empty() { return; }
        let mut parts = command.split_whitespace();
        let program = parts.next().unwrap_or("");
        let args = parts.map(str::to_owned).collect::<Vec<_>>();
        self.terminal_output.push(format!("$ {command}"));
        match run_program(program, &args, None) {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                self.terminal_output.extend(stdout.lines().chain(stderr.lines()).take(120).map(str::to_owned));
                self.terminal_output.push(format!("exit status: {}", output.status));
            }
            Err(error) => self.terminal_output.push(error),
        }
        if self.terminal_output.len() > 300 { let excess = self.terminal_output.len() - 300; self.terminal_output.drain(0..excess); }
    }

    fn save_current_settings(&mut self) {
        match save_settings(&self.settings_path, &self.config) {
            Ok(()) => self.notice = format!("Saved {}", self.settings_path.display()),
            Err(error) => self.notice = error,
        }
    }

    fn lines(&mut self) -> Vec<String> {
        match self.page {
            AppPage::Home => {
                let apps = [
                    "AuriFiles     Browse folders and preview text files",
                    "AuriTerm      Run programs with arguments",
                    "AuriSettings  Change desktop preferences",
                    "AuriTask      Inspect processes and memory",
                    "AuriStore     Browse the built-in app catalogue",
                    "AuriNetwork   Manage Wi-Fi and connections",
                ];
                let mut rows = apps.iter().enumerate().map(|(i, label)| format!("{} {}", if i == self.selected { ">" } else { " " }, label)).collect::<Vec<_>>();
                rows.push(String::new());
                rows.push("Use Up/Down and Enter, number keys 1–5, or click an app.".into());
                rows
            },
            AppPage::Files => {
                if let Some(lines) = &self.preview {
                    let mut result = vec!["FILE PREVIEW (UTF-8 text, first 80 lines)".into()];
                    result.extend(lines.clone());
                    return result;
                }
                let mut result = vec![format!("PATH: {}", self.current_dir.display()), "Backspace: parent folder | Enter: open/preview | F5: refresh".into()];
                if self.files.is_empty() { result.push("(empty directory)".into()); }
                for (index, entry) in self.files.iter().enumerate().take(200) {
                    result.push(format!("{} {} {}", if index == self.selected { ">" } else { " " }, if entry.is_directory { "[DIR] " } else { "[FILE]" }, entry.name));
                }
                result
            }
            AppPage::Terminal => {
                let mut result = vec!["Enter a program followed by arguments. Commands are launched directly; pipes and shell syntax are not interpreted.".into(), String::new()];
                result.extend(self.terminal_output.iter().rev().take(14).cloned().collect::<Vec<_>>().into_iter().rev());
                result.push(format!("> {}", self.terminal_input));
                result
            }
            AppPage::Network => {
                let mut result = vec![
                    "NETWORKMANAGER / NMCLI".into(),
                    format!("{} Wi-Fi: {}", if self.selected == 0 { ">" } else { " " }, self.network.as_ref().is_some_and(|n| n.wifi_enabled).then_some("enabled").unwrap_or("disabled")),
                    format!("{} Rescan nearby networks", if self.selected == 1 { ">" } else { " " }),
                    format!("{} Disconnect Wi-Fi", if self.selected == 2 { ">" } else { " " }),
                ];
                if let Some(snapshot) = &self.network {
                    result.push(format!("Interface: {} | state: {}", snapshot.interface.as_deref().unwrap_or("none"), snapshot.state));
                    result.push(format!("Active profile: {}", snapshot.active_connection.as_deref().unwrap_or("none")));
                    result.push(format!("IPv4: {}", if snapshot.ipv4_addresses.is_empty() { "none".to_owned() } else { snapshot.ipv4_addresses.join(", ") }));
                    result.push(format!("Gateway: {}", snapshot.gateway.as_deref().unwrap_or("none")));
                    result.push(format!("DNS: {}", if snapshot.dns_servers.is_empty() { "none".to_owned() } else { snapshot.dns_servers.join(", ") }));
                    result.push("Nearby networks (Enter activates a saved profile with matching SSID):".into());
                    result.extend(snapshot.networks.iter().enumerate().take(30).map(|(i, n)| format!("{} {}  {}%  {}", if self.selected == i + 3 { ">" } else if n.in_use { "*" } else { " " }, n.ssid, n.signal, n.security)));
                } else { result.push("Network status unavailable; install NetworkManager and nmcli.".into()); }
                result.push("Enter: activate selected row | F5: rescan".into());
                result
            }
            AppPage::Settings => vec![
                format!("{} Theme: {}", if self.selected == 0 { ">" } else { " " }, self.config.desktop.theme),
                format!("{} Layout: {}", if self.selected == 1 { ">" } else { " " }, self.config.desktop.layout),
                format!("{} Animations: {}", if self.selected == 2 { ">" } else { " " }, self.config.desktop.animations),
                format!("{} Workspaces: {}", if self.selected == 3 { ">" } else { " " }, self.config.desktop.workspaces),
                format!("{} Show favorites: {}", if self.selected == 4 { ">" } else { " " }, self.config.launcher.show_favorites),
                String::new(),
                "Up/Down select | Left/Right change | Enter save".into(),
                format!("Config: {}", self.settings_path.display()),
            ],
            AppPage::Tasks => {
                let mut result = match system_snapshot() {
                    Ok(snapshot) => {
                        let mut rows = vec![
                            format!("Processes: {}", snapshot.processes.len()),
                            format!("Memory: {} MiB total / {} MiB available",
                                snapshot.total_memory_kib.unwrap_or(0) / 1024,
                                snapshot.available_memory_kib.unwrap_or(0) / 1024),
                            format!("Uptime: {} seconds", snapshot.uptime_seconds.unwrap_or(0)),
                            "PID       RSS KiB   PROCESS".into(),
                        ];
                        rows.extend(snapshot.processes.iter().take(80).map(|p| format!("{:<9} {:<9} {}", p.pid, p.memory_kib, p.name)));
                        rows
                    }
                    Err(error) => vec![error],
                };
                result.insert(0, "F5 refreshes this process snapshot.".into());
                result
            }
            AppPage::Store => {
                let mut result = vec!["OFFLINE CATALOGUE — package installation is not available yet.".into(), String::new()];
                result.extend(STORE_CATALOG.iter().map(|item| format!("{}  {} — {}", if item.installed { "[INSTALLED]" } else { "[AVAILABLE]" }, item.name, item.description)));
                result
            }
        }
    }

    fn click_at(&mut self, y: f64) {
        if y < 120.0 { return; }
        let row = ((y - 120.0) / 19.0) as usize;
        match self.page {
            AppPage::Home if row < 6 => { self.selected = row; self.activate(); }
            AppPage::Files if self.preview.is_none() && row >= 2 => {
                let index = row - 2;
                if index < self.files.len() { self.selected = index; self.activate(); }
            }
            AppPage::Settings if row < 5 => { self.selected = row; }
            AppPage::Network if row < 3 + self.network.as_ref().map_or(0, |n| n.networks.len()) => { self.selected = row; self.activate(); }
            _ => {}
        }
    }

    fn handle_key(&mut self, key: winit::keyboard::KeyCode, text: Option<&str>) {
        use winit::keyboard::KeyCode as K;
        match key {
            K::Escape => self.back(),
            K::ArrowDown => {
                let max = match self.page { AppPage::Home => 5, AppPage::Network => 2 + self.network.as_ref().map_or(0, |n| n.networks.len()), AppPage::Files => self.files.len().saturating_sub(1), AppPage::Settings => 4, _ => 0 };
                self.selected = (self.selected + 1).min(max);
            }
            K::ArrowUp => self.selected = self.selected.saturating_sub(1),
            K::Enter => self.activate(),
            K::F5 => match self.page { AppPage::Files => self.refresh_files(), AppPage::Network => { let _ = network::rescan(); self.refresh_network(); }, AppPage::Tasks => self.notice = "Process list refreshed".into(), _ => {} },
            K::Backspace if self.page == AppPage::Files => {
                if self.preview.is_some() { self.preview = None; }
                else if let Some(parent) = self.current_dir.parent() { self.current_dir = parent.to_path_buf(); self.refresh_files(); }
            }
            K::ArrowLeft | K::ArrowRight if self.page == AppPage::Settings => {
                let direction = if key == K::ArrowRight { 1_i8 } else { -1_i8 };
                match self.selected {
                    0 => self.config.desktop.theme = if self.config.desktop.theme == "midnight" { "light".into() } else { "midnight".into() },
                    1 => self.config.desktop.layout = match (self.config.desktop.layout, direction) {
                        (LayoutMode::Hybrid, 1) => LayoutMode::Tiling,
                        (LayoutMode::Tiling, 1) => LayoutMode::Floating,
                        (LayoutMode::Floating, 1) => LayoutMode::Hybrid,
                        (LayoutMode::Hybrid, -1) => LayoutMode::Floating,
                        (LayoutMode::Floating, -1) => LayoutMode::Tiling,
                        _ => LayoutMode::Hybrid,
                    },
                    2 => self.config.desktop.animations = !self.config.desktop.animations,
                    3 => self.config.desktop.workspaces = (self.config.desktop.workspaces as i16 + direction as i16).clamp(1, 10) as u8,
                    4 => self.config.launcher.show_favorites = !self.config.launcher.show_favorites,
                    _ => {}
                }
            }
            K::Digit1 => self.open(AppPage::Files),
            K::Digit2 => self.open(AppPage::Terminal),
            K::Digit3 => self.open(AppPage::Settings),
            K::Digit4 => self.open(AppPage::Tasks),
            K::Digit5 => self.open(AppPage::Store),
            K::Digit6 => self.open(AppPage::Network),
            _ => {
                if self.page == AppPage::Terminal {
                    if key == K::Backspace { self.terminal_input.pop(); }
                    else if let Some(value) = text {
                        for ch in value.chars().filter(|c| !c.is_control()) { self.terminal_input.push(ch); }
                    }
                }
            }
        }
    }
}

#[cfg(feature = "gui")]
fn run_gui() -> Result<(), Box<dyn std::error::Error>> {
    use std::num::NonZeroU32;
    use std::sync::Arc;
    use winit::{
        event::{ElementState, Event, MouseButton, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        keyboard::PhysicalKey,
        window::Window,
    };

    let event_loop = EventLoop::new()?;
    let window = Arc::new(event_loop.create_window(
        Window::default_attributes()
            .with_title("AURIX Applications")
            .with_inner_size(winit::dpi::LogicalSize::new(1000.0, 680.0))
            .with_min_inner_size(winit::dpi::LogicalSize::new(640.0, 420.0)),
    )?);
    let context = softbuffer::Context::new(window.clone())?;
    let mut surface = softbuffer::Surface::new(&context, window.clone())?;
    let mut state = AppState::new();
    let mut cursor_y = 0.0_f64;
    window.request_redraw();

    event_loop.run(move |event, target| {
        target.set_control_flow(ControlFlow::Wait);
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => target.exit(),
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
                    if surface.resize(w, h).is_ok() { window.request_redraw(); }
                }
            }
            Event::WindowEvent { event: WindowEvent::ScaleFactorChanged { .. }, .. } => {
                let size = window.inner_size();
                if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
                    if surface.resize(w, h).is_ok() { window.request_redraw(); }
                }
            }
            Event::WindowEvent { event: WindowEvent::CursorMoved { position, .. }, .. } => {
                cursor_y = position.y;
            }
            Event::WindowEvent { event: WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. }, .. } => {
                state.click_at(cursor_y);
                window.request_redraw();
            }
            Event::WindowEvent { event: WindowEvent::KeyboardInput { event, .. }, .. } if event.state == ElementState::Pressed => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    state.handle_key(key, event.text.as_deref());
                    window.request_redraw();
                }
            }
            Event::WindowEvent { event: WindowEvent::RedrawRequested, .. } => {
                let size = window.inner_size();
                let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return };
                if surface.resize(w, h).is_err() { return; }
                let rows = state.lines();
                if let Ok(mut buffer) = surface.buffer_mut() {
                    render_app_lines(w.get(), h.get(), &mut buffer, state.page, &rows,
                        "1–5 OPEN  |  ↑/↓ SELECT  |  ENTER ACTIVATE  |  ESC BACK  |  F5 REFRESH");
                    let _ = buffer.present();
                }
            }
            _ => {}
        }
    })?;
    Ok(())
}
