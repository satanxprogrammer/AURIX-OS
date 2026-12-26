use aurix_apps::{list_directory, system_snapshot, STORE_CATALOG};
use aurix_apps::network;
#[cfg(feature = "gui")]
use aurix_apps::package_store;
#[cfg(feature = "gui")]
use aurix_apps::files as file_ops;
#[cfg(feature = "gui")]
use aurix_apps::{default_settings, load_settings, render_app_lines, save_settings, AppPage, FileEntry};
#[cfg(feature = "gui")]
use aurix_apps::terminal::PtySession;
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
        "gui" => run_gui(args.next().as_deref()).map_err(|e| e.to_string()),
        "help" | "--help" | "-h" => {
            println!("AURIX standalone apps\n\nUsage: aurix-apps <gui|files|tasks|network|store> [args]\n  gui [app]     Open an app directly (home/files/terminal/settings/tasks/store/network)\n  files [path]  Browse a directory in the terminal\n  tasks         Inspect Linux processes and memory\n  network       Inspect and control NetworkManager Wi-Fi\n  store         View the offline app catalogue\n\nBuild the GUI with: cargo run -p aurix-apps --features gui -- gui\nInstall desktop launchers: bash scripts/install-native-apps.sh");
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
#[derive(Clone)]
struct GameEntry {
    name: String,
    exec: String,
    source: String,
}

#[cfg(feature = "gui")]
fn discover_games() -> Vec<GameEntry> {
    let mut directories = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
    ];
    if let Some(home) = env::var_os("HOME") {
        directories.push(PathBuf::from(home).join(".local/share/applications"));
    }
    let mut games = Vec::new();
    for directory in directories {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue; };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("desktop") { continue; }
            let Ok(contents) = std::fs::read_to_string(&path) else { continue; };
            let mut in_entry = false;
            let mut entry_type = None;
            let mut name = None;
            let mut exec = None;
            let mut categories = String::new();
            let mut hidden = false;
            for line in contents.lines() {
                let line = line.trim();
                if line.starts_with('[') { in_entry = line == "[Desktop Entry]"; continue; }
                if !in_entry || line.starts_with('#') { continue; }
                if let Some(value) = line.strip_prefix("Type=") { entry_type = Some(value.trim().to_owned()); }
                if let Some(value) = line.strip_prefix("Name=") { name = Some(value.trim().to_owned()); }
                if let Some(value) = line.strip_prefix("Exec=") { exec = Some(value.trim().to_owned()); }
                if let Some(value) = line.strip_prefix("Categories=") { categories = value.to_ascii_lowercase(); }
                if line == "Hidden=true" || line == "NoDisplay=true" { hidden = true; }
            }
            if hidden || entry_type.as_deref() != Some("Application")
                || !categories.split(';').any(|category| category.contains("game")) { continue; }
            let (Some(name), Some(exec)) = (name, exec) else { continue; };
            if parse_desktop_exec(&exec).is_none() { continue; }
            games.push(GameEntry { name, exec, source: path.display().to_string() });
        }
    }
    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    games.dedup_by(|a, b| a.name == b.name && a.exec == b.exec);
    games
}

#[cfg(feature = "gui")]
fn parse_desktop_exec(value: &str) -> Option<(String, Vec<String>)> {
    let mut tokens = Vec::new();
    let mut token = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for character in value.chars() {
        if escaped { token.push(character); escaped = false; continue; }
        match character {
            '\\' => escaped = true,
            '"' => quoted = !quoted,
            character if character.is_whitespace() && !quoted => {
                if !token.is_empty() { tokens.push(std::mem::take(&mut token)); }
            }
            character => token.push(character),
        }
    }
    if escaped { token.push('\\'); }
    if quoted { return None; }
    if !token.is_empty() { tokens.push(token); }
    let mut tokens = tokens.into_iter().filter(|part| {
        !(part.starts_with('%') && part.len() == 2)
    }).collect::<Vec<_>>();
    if tokens.is_empty() { return None; }
    let program = tokens.remove(0);
    Some((program, tokens))
}

#[cfg(feature = "gui")]
struct AppState {
    page: AppPage,
    network: Option<network::NetworkSnapshot>,
    games: Vec<GameEntry>,
    previous_page: AppPage,
    current_dir: PathBuf,
    files: Vec<FileEntry>,
    selected: usize,
    file_editor: Option<(PathBuf, String)>,
    file_editor_dirty: bool,
    file_cursor: usize,
    file_prompt: Option<FilePrompt>,
    file_input: String,
    search_results: Option<Vec<FileEntry>>,
    file_clipboard: Option<(PathBuf, bool)>,
    terminal: Option<PtySession>,
    terminal_screen: String,
    terminal_exit: Option<String>,
    modifiers: winit::keyboard::ModifiersState,
    config: AurixConfig,
    settings_path: PathBuf,
    notice: String,
}

#[cfg(feature = "gui")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum FilePrompt { NewFile, NewFolder, Rename, Search }

#[cfg(feature = "gui")]
impl AppState {
    fn new(start_page: AppPage) -> Self {
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let settings_path = home.join(".config/aurix/aurix.conf");
        let config = load_settings(&settings_path).unwrap_or_else(|_| default_settings());
        let current_dir = env::current_dir().unwrap_or(home);
        let mut state = Self {
            page: AppPage::Home,
            network: None,
            games: discover_games(),
            previous_page: AppPage::Home,
            current_dir,
            files: Vec::new(),
            selected: 0,
            file_editor: None,
            file_editor_dirty: false,
            file_cursor: 0,
            file_prompt: None,
            file_input: String::new(),
            search_results: None,
            file_clipboard: None,
            terminal: None,
            terminal_screen: String::new(),
            terminal_exit: None,
            modifiers: winit::keyboard::ModifiersState::empty(),
            config,
            settings_path,
            notice: "Ready".into(),
        };
        state.refresh_files();
        if start_page != AppPage::Home { state.open(start_page); }
        state
    }

    fn visible_files(&self) -> &[FileEntry] { self.search_results.as_deref().unwrap_or(&self.files) }

    fn selected_file_path(&self) -> Option<PathBuf> { self.visible_files().get(self.selected).map(|entry| entry.path.clone()) }

    fn refresh_files(&mut self) {
        self.search_results = None;
        match list_directory(&self.current_dir) {
            Ok(entries) => { self.files = entries; self.selected = self.selected.min(self.files.len().saturating_sub(1)); self.notice = format!("{} items", self.files.len()); }
            Err(error) => { self.files.clear(); self.notice = error; }
        }
    }

    fn open(&mut self, page: AppPage) {
        self.previous_page = self.page;
        self.page = page;
        self.selected = 0;
        if page == AppPage::Files { self.file_editor = None; self.file_prompt = None; self.search_results = None; }
        if page == AppPage::Terminal { self.start_terminal(); }
        if page == AppPage::Tasks { self.notice = "Live process snapshot".into(); }
        if page == AppPage::Files { self.refresh_files(); }
        if page == AppPage::Network { self.refresh_network(); }
        if page == AppPage::Games { self.refresh_games(); }
    }

    fn refresh_games(&mut self) {
        self.games = discover_games();
        self.selected = self.selected.min(self.games.len().saturating_sub(1));
        self.notice = format!("{} installed games found", self.games.len());
    }

    fn launch_selected_game(&mut self) {
        let Some(game) = self.games.get(self.selected).cloned() else {
            self.notice = "No game selected. Install a game with a desktop launcher first.".into();
            return;
        };
        let Some((program, args)) = parse_desktop_exec(&game.exec) else {
            self.notice = format!("Invalid launch command for {}", game.name);
            return;
        };
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        match std::process::Command::new(&program).args(&args).current_dir(home).spawn() {
            Ok(_) => self.notice = format!("Launching {}", game.name),
            Err(error) => self.notice = format!("Could not launch {}: {error}", game.name),
        }
    }

    fn refresh_network(&mut self) {
        match network::snapshot() { Ok(snapshot) => { self.network = Some(snapshot); self.notice = "Network status refreshed".into(); }, Err(error) => self.notice = error }
    }

    fn back(&mut self) {
        if self.file_prompt.is_some() { self.file_prompt = None; self.file_input.clear(); return; }
        if self.file_editor.is_some() { self.file_editor = None; self.file_editor_dirty = false; self.notice = "Editor closed".into(); return; }
        if self.search_results.is_some() { self.search_results = None; self.selected = 0; return; }
        if self.page == AppPage::Files {
            if let Some(parent) = self.current_dir.parent() { self.current_dir = parent.to_path_buf(); self.refresh_files(); return; }
        }
        self.page = AppPage::Home;
        self.selected = 0;
    }

    fn activate(&mut self) {
        match self.page {
            AppPage::Home => {
                let page = match self.selected { 0 => AppPage::Files, 1 => AppPage::Terminal, 2 => AppPage::Settings, 3 => AppPage::Tasks, 4 => AppPage::Store, 5 => AppPage::Network, _ => AppPage::Games };
                self.open(page);
            }
            AppPage::Files => {
                if self.file_prompt.is_some() { self.finish_file_prompt(); return; }
                if self.file_editor.is_some() { return; }
                if let Some(entry) = self.visible_files().get(self.selected).cloned() {
                    if entry.is_directory { self.current_dir = entry.path; self.refresh_files(); }
                    else {
                        match std::fs::read_to_string(&entry.path) {
                            Ok(contents) if contents.len() <= 2 * 1024 * 1024 => { self.file_cursor = contents.len(); self.file_editor = Some((entry.path, contents)); self.file_editor_dirty = false; },
                            Ok(_) => self.notice = "File is larger than the 2 MiB editor limit".into(),
                            Err(error) => self.notice = format!("Preview unavailable: {error}"),
                        }
                    }
                }
            }
            AppPage::Terminal => {}
            AppPage::Games => self.launch_selected_game(),
            AppPage::Settings => self.save_current_settings(),
            AppPage::Network => self.network_action(),
            AppPage::Store => {
                if let Some(package) = package_store::CATALOG.get(self.selected) {
                    let id = package.id;
                    self.notice = match package_store::installed(id) {
                        Ok(true) => format!("{} is already installed", package.name),
                        Ok(false) => match package_store::install(id) {
                            Ok(()) => format!("Installation started for {} — authorize the PolicyKit prompt", package.name),
                            Err(error) => error,
                        },
                        Err(error) => error,
                    };
                }
            }
            AppPage::Tasks => {}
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

    fn start_terminal(&mut self) {
        if self.terminal.is_some() && self.terminal_exit.is_none() { return; }
        self.terminal = None;
        let shell = env::var("SHELL").ok().filter(|value| !value.trim().is_empty()).unwrap_or_else(|| "/bin/sh".into());
        match PtySession::spawn(&shell, &self.current_dir, 28, 110) {
            Ok(session) => {
                self.terminal = Some(session);
                self.terminal_screen.clear();
                self.terminal_exit = None;
                self.notice = format!("Interactive shell: {shell}");
            }
            Err(error) => self.notice = error,
        }
    }

    fn poll_terminal(&mut self) -> bool {
        let Some(session) = self.terminal.as_mut() else { return false; };
        let changed = session.update_screen();
        if changed { self.terminal_screen = session.screen_contents(); }
        match session.try_wait() {
            Ok(Some(status)) if self.terminal_exit.is_none() => {
                self.terminal_exit = Some(status);
                self.notice = "Shell exited; reopen AuriTerm to start another session".into();
            }
            Err(error) => self.notice = error,
            _ => {}
        }
        changed
    }

    fn terminal_write(&mut self, bytes: &[u8]) {
        if let Some(session) = self.terminal.as_mut() {
            if let Err(error) = session.write(bytes) { self.notice = error; }
        }
    }

    fn move_editor_vertical(&mut self, down: bool) {
        let Some((_, contents)) = self.file_editor.as_ref() else { return; };
        let line_start = contents[..self.file_cursor].rfind('\n').map_or(0, |index| index + 1);
        let column = contents[line_start..self.file_cursor].chars().count();
        let target_start = if down {
            contents[self.file_cursor..].find('\n').map(|index| self.file_cursor + index + 1)
        } else if line_start > 0 {
            let previous_end = line_start - 1;
            Some(contents[..previous_end].rfind('\n').map_or(0, |index| index + 1))
        } else { None };
        if let Some(start) = target_start {
            let end = contents[start..].find('\n').map_or(contents.len(), |index| start + index);
            let target = &contents[start..end];
            self.file_cursor = target.char_indices().nth(column).map_or(end, |(index, _)| start + index);
        }
    }

    fn save_file_editor(&mut self) {
        if let Some((path, contents)) = &self.file_editor {
            match file_ops::write_text(path, contents) {
                Ok(()) => { self.file_editor_dirty = false; self.notice = format!("Saved {}", path.display()); }
                Err(error) => self.notice = error,
            }
        }
    }

    fn begin_file_prompt(&mut self, prompt: FilePrompt) {
        self.file_input.clear();
        if prompt == FilePrompt::Rename {
            if let Some(path) = self.selected_file_path() {
                self.file_input = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            }
        }
        self.file_prompt = Some(prompt);
    }

    fn finish_file_prompt(&mut self) {
        let Some(prompt) = self.file_prompt.take() else { return; };
        let value = self.file_input.trim().to_owned();
        self.file_input.clear();
        if value.is_empty() { return; }
        let result = match prompt {
            FilePrompt::NewFile => file_ops::create_file(&self.current_dir, &value).map(|_| "File created".to_owned()),
            FilePrompt::NewFolder => file_ops::create_directory(&self.current_dir, &value).map(|_| "Folder created".to_owned()),
            FilePrompt::Rename => self.selected_file_path().ok_or_else(|| "select an item first".to_owned())
                .and_then(|path| file_ops::rename_entry(&path, &value).map(|_| "Item renamed".to_owned())),
            FilePrompt::Search => file_ops::search(&self.current_dir, &value, 500).map(|paths| {
                self.search_results = Some(paths.into_iter().filter_map(|path| {
                    let metadata = std::fs::symlink_metadata(&path).ok()?;
                    let name = path.strip_prefix(&self.current_dir).unwrap_or(&path).display().to_string();
                    Some(FileEntry { name, path, is_directory: metadata.is_dir(), size_bytes: metadata.len() })
                }).collect());
                self.selected = 0;
                format!("{} search results", self.search_results.as_ref().map_or(0, Vec::len))
            }),
        };
        match result { Ok(message) => self.notice = message, Err(error) => self.notice = error }
        if prompt != FilePrompt::Search { self.refresh_files(); }
    }

    fn copy_selected(&mut self, cut: bool) {
        match self.selected_file_path() {
            Some(path) => { self.file_clipboard = Some((path, cut)); self.notice = if cut { "Cut: navigate to destination and press F4".into() } else { "Copied: navigate to destination and press F4".into() }; }
            None => self.notice = "Select a file or folder first".into(),
        }
    }

    fn paste_file(&mut self) {
        let Some((source, cut)) = self.file_clipboard.clone() else { self.notice = "Clipboard is empty".into(); return; };
        let result = if cut { file_ops::move_entry(&source, &self.current_dir) } else { file_ops::copy_entry(&source, &self.current_dir) };
        match result {
            Ok(path) => {
                self.notice = format!("{} {}", if cut { "Moved" } else { "Copied" }, path.display());
                if cut { self.file_clipboard = None; }
                self.refresh_files();
            }
            Err(error) => self.notice = error,
        }
    }

    fn delete_selected(&mut self) {
        let Some(path) = self.selected_file_path() else { self.notice = "Select an item first".into(); return; };
        match file_ops::delete_entry(&path) {
            Ok(()) => { self.notice = format!("Deleted {}", path.display()); self.refresh_files(); }
            Err(error) => self.notice = error,
        }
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
                    "AuriFiles     Manage local files and folders",
                    "AuriTerm      Interactive shell with PTY",
                    "AuriSettings  Change desktop preferences",
                    "AuriTask      Inspect processes and memory",
                    "AuriStore     Browse the built-in app catalogue",
                    "AuriNetwork   Manage Wi-Fi and connections",
                    "AuriGame      Launch installed games",
                ];
                let mut rows = apps.iter().enumerate().map(|(i, label)| format!("{} {}", if i == self.selected { ">" } else { " " }, label)).collect::<Vec<_>>();
                rows.push(String::new());
                rows.push("Use Up/Down + Enter, number keys 1–7, or click an app.".into());
                rows
            }
            AppPage::Files => {
                if let Some(prompt) = self.file_prompt {
                    let label = match prompt { FilePrompt::NewFile => "NEW FILE", FilePrompt::NewFolder => "NEW FOLDER", FilePrompt::Rename => "RENAME ITEM", FilePrompt::Search => "SEARCH RECURSIVELY" };
                    return vec![format!("AURIFILES / {label}"), format!("> {}", self.file_input), "Enter: confirm | Esc: cancel".into()];
                }
                if let Some((path, contents)) = &self.file_editor {
                    let mut result = vec![
                        format!("EDITING: {}{}", path.display(), if self.file_editor_dirty { "  * UNSAVED" } else { "" }),
                        "Ctrl+S: save | Esc: close editor | Enter: new line".into(),
                        String::new(),
                    ];
                    let mut shown = contents.clone();
                    shown.insert(self.file_cursor.min(shown.len()), '|');
                    result.extend(shown.lines().take(32).map(str::to_owned));
                    return result;
                }
                let heading = if self.search_results.is_some() { "SEARCH RESULTS" } else { "FILES & FOLDERS" };
                let mut result = vec![format!("AURIFILES / {heading} — {}", self.current_dir.display()),
                    "Enter: open/edit | F2 rename | F3 copy | F4 paste | Del delete".into(),
                    "F6 new file | F7 new folder | F8 search | Backspace parent | F5 refresh".into()];
                let entries = self.visible_files();
                if entries.is_empty() { result.push("(no matching items)".into()); }
                for (index, entry) in entries.iter().enumerate().take(180) {
                    result.push(format!("{} {} {}", if index == self.selected { ">" } else { " " }, if entry.is_directory { "[DIR] " } else { "[FILE]" }, entry.name));
                }
                result
            }
            AppPage::Terminal => {
                let mut result = vec!["AURITERM — interactive PTY shell (VT100 screen)".into(),
                    format!("Shell: {} | Ctrl+C interrupts | Ctrl+D exits", env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into())),
                    String::new()];
                result.extend(self.terminal_screen.lines().take(30).map(str::to_owned));
                if let Some(status) = &self.terminal_exit { result.push(format!("Shell exited: {status}")); }
                result
            }
            AppPage::Games => {
                let mut result = vec![
                    "GAME LIBRARY — installed desktop game launchers".into(),
                    "Enter: launch selected | F5: rescan | Esc: back".into(),
                ];
                if self.games.is_empty() {
                    result.push("No games detected. Install games that provide .desktop launchers.".into());
                    result.push("Searched: /usr/share/applications, /usr/local/share/applications and ~/.local/share/applications".into());
                } else {
                    result.extend(self.games.iter().enumerate().take(160).map(|(index, game)| {
                        format!("{} {}  ({})", if index == self.selected { ">" } else { " " }, game.name, game.source)
                    }));
                }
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
                            format!("Memory: {} MiB total / {} MiB available", snapshot.total_memory_kib.unwrap_or(0) / 1024, snapshot.available_memory_kib.unwrap_or(0) / 1024),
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
                let mut result = vec![
                    "SYSTEM PACKAGES — Enter installs the selected package using PolicyKit.".into(),
                    "Packages are obtained from your distribution's configured repositories.".into(),
                ];
                result.extend(package_store::CATALOG.iter().enumerate().map(|(index, item)| {
                    let status = match package_store::installed(item.id) {
                        Ok(true) => "[INSTALLED]",
                        Ok(false) => "[AVAILABLE]",
                        Err(_) => "[UNAVAILABLE]",
                    };
                    format!("{} {}  {} — {}", if index == self.selected { ">" } else { " " }, status, item.name, item.description)
                }));
                result
            }
        }
    }

    fn open_file_location(&mut self, index: usize) {
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
        let path = match index {
            0 => home,
            1 => home.join("Desktop"),
            2 => home.join("Documents"),
            3 => home.join("Downloads"),
            4 => home.join("Pictures"),
            5 => home.join("Music"),
            6 => home.join("Videos"),
            7 => PathBuf::from("/"),
            _ => return,
        };
        if path.is_dir() {
            self.current_dir = path;
            self.refresh_files();
        } else {
            self.notice = format!("{} is not available", path.display());
        }
    }

    fn click_at(&mut self, x: f64, y: f64, window_width: u32) {
        if self.page == AppPage::Files && self.file_editor.is_none() && self.file_prompt.is_none() {
            if x < 188.0 && y >= 110.0 && y < 280.0 {
                self.open_file_location(((y - 110.0) / 24.0) as usize);
                return;
            }
            if x < 188.0 && y >= 315.0 && y < 350.0 {
                self.open_file_location(7);
                return;
            }
            if y >= 28.0 && y < 74.0 {
                if x < 46.0 || (x >= 82.0 && x < 122.0) {
                    self.back();
                } else if x >= 122.0 && x < 160.0 {
                    self.open_file_location(0);
                } else if x >= 160.0 && x < 194.0 {
                    self.refresh_files();
                } else if x >= window_width.saturating_sub(175) as f64
                    && x < window_width.saturating_sub(122) as f64
                {
                    self.begin_file_prompt(FilePrompt::NewFolder);
                } else if x >= window_width.saturating_sub(121) as f64
                    && x < window_width.saturating_sub(72) as f64
                {
                    self.begin_file_prompt(FilePrompt::NewFile);
                } else if x >= window_width.saturating_sub(71) as f64 {
                    self.begin_file_prompt(FilePrompt::Search);
                }
                return;
            }
            if x >= 190.0 && y >= 122.0 {
                let tile_width = 124.0;
                let columns = ((window_width.saturating_sub(210) / 124).max(1)) as usize;
                let column = ((x - 198.0) / tile_width).floor().max(0.0) as usize;
                let row = ((y - 122.0) / 106.0).floor().max(0.0) as usize;
                let index = row.saturating_mul(columns).saturating_add(column);
                if index < self.visible_files().len() {
                    self.selected = index;
                    self.activate();
                }
                return;
            }
            return;
        }

        if window_width >= 760 && x < 196.0 && y >= 115.0 && y < 115.0 + AppPage::ALL.len() as f64 * 46.0 {
            let index = ((y - 115.0) / 46.0) as usize;
            if let Some(page) = AppPage::ALL.get(index).copied() {
                self.open(page);
            }
            return;
        }
        if y < 128.0 { return; }
        let row = ((y - 128.0) / 24.0) as usize;
        match self.page {
            AppPage::Home if row < 7 => { self.selected = row; self.activate(); }
            AppPage::Games if row >= 2 && row - 2 < self.games.len() => { self.selected = row - 2; self.activate(); }
            AppPage::Files if self.file_editor.is_none() && self.file_prompt.is_none() && row >= 3 => {
                let index = row - 3;
                if index < self.visible_files().len() { self.selected = index; self.activate(); }
            }
            AppPage::Settings if row < 5 => { self.selected = row; }
            AppPage::Store if row >= 2 && row - 2 < package_store::CATALOG.len() => {
                self.selected = row - 2;
                self.activate();
            }
            AppPage::Network if row < 3 + self.network.as_ref().map_or(0, |n| n.networks.len()) => { self.selected = row; self.activate(); }
            _ => {}
        }
    }

    fn handle_key(&mut self, key: winit::keyboard::KeyCode, text: Option<&str>) {
        use winit::keyboard::KeyCode as K;
        if self.page == AppPage::Files && self.file_prompt.is_some() {
            match key {
                K::Escape => { self.file_prompt = None; self.file_input.clear(); }
                K::Enter => self.finish_file_prompt(),
                K::Backspace => { self.file_input.pop(); }
                _ => if let Some(value) = text { self.file_input.push_str(&value.chars().filter(|c| !c.is_control()).collect::<String>()); }
            }
            return;
        }
        if self.page == AppPage::Files && self.file_editor.is_some() {
            if self.modifiers.control_key() && key == K::KeyS { self.save_file_editor(); return; }
            match key {
                K::Escape => self.back(),
                K::Backspace => if let Some((_, contents)) = self.file_editor.as_mut() {
                    if self.file_cursor > 0 {
                        if let Some((index, _)) = contents[..self.file_cursor].char_indices().last() {
                            contents.replace_range(index..self.file_cursor, "");
                            self.file_cursor = index;
                            self.file_editor_dirty = true;
                        }
                    }
                },
                K::Enter => if let Some((_, contents)) = self.file_editor.as_mut() { contents.insert(self.file_cursor, '\n'); self.file_cursor += 1; self.file_editor_dirty = true; },
                K::ArrowLeft => if let Some((_, contents)) = self.file_editor.as_ref() { if let Some((index, _)) = contents[..self.file_cursor].char_indices().last() { self.file_cursor = index; } },
                K::ArrowUp => self.move_editor_vertical(false),
                K::ArrowDown => self.move_editor_vertical(true),
                K::ArrowRight => if let Some((_, contents)) = self.file_editor.as_ref() { if self.file_cursor < contents.len() { self.file_cursor += contents[self.file_cursor..].chars().next().map_or(0, char::len_utf8); } },
                K::Home => if let Some((_, contents)) = self.file_editor.as_ref() { self.file_cursor = contents[..self.file_cursor].rfind('\n').map_or(0, |index| index + 1); },
                K::End => if let Some((_, contents)) = self.file_editor.as_ref() { self.file_cursor = contents[self.file_cursor..].find('\n').map_or(contents.len(), |index| self.file_cursor + index); },
                _ => if let Some(value) = text {
                    if let Some((_, contents)) = self.file_editor.as_mut() {
                        let filtered = value.chars().filter(|c| !c.is_control()).collect::<String>();
                        if !filtered.is_empty() { contents.insert_str(self.file_cursor, &filtered); self.file_cursor += filtered.len(); self.file_editor_dirty = true; }
                    }
                }
            }
            return;
        }
        if self.page == AppPage::Terminal {
            let bytes: &[u8] = match key {
                K::Enter => b"\r",
                K::Backspace => b"\x7f",
                K::Tab => b"\t",
                K::ArrowUp => b"\x1b[A",
                K::ArrowDown => b"\x1b[B",
                K::ArrowRight => b"\x1b[C",
                K::ArrowLeft => b"\x1b[D",
                K::Home => b"\x1b[H",
                K::End => b"\x1b[F",
                K::Delete => b"\x1b[3~",
                K::KeyC if self.modifiers.control_key() => b"\x03",
                K::KeyD if self.modifiers.control_key() => b"\x04",
                K::KeyL if self.modifiers.control_key() => b"\x0c",
                K::Escape => { self.back(); return; }
                _ => &[],
            };
            if !bytes.is_empty() { self.terminal_write(bytes); }
            else if let Some(value) = text { self.terminal_write(value.as_bytes()); }
            return;
        }
        match key {
            K::Escape => self.back(),
            K::ArrowDown => {
                let max = match self.page {
                    AppPage::Home => 6,
                    AppPage::Games => self.games.len().saturating_sub(1),
                    AppPage::Network => 2 + self.network.as_ref().map_or(0, |n| n.networks.len()),
                    AppPage::Files => self.visible_files().len().saturating_sub(1),
                    AppPage::Settings => 4,
                    AppPage::Store => package_store::CATALOG.len().saturating_sub(1),
                    _ => 0
                };
                self.selected = (self.selected + 1).min(max);
            }
            K::ArrowUp => self.selected = self.selected.saturating_sub(1),
            K::Enter => self.activate(),
            K::F5 => match self.page {
                AppPage::Files => self.refresh_files(),
                AppPage::Network => { let _ = network::rescan(); self.refresh_network(); }
                AppPage::Games => self.refresh_games(),
                AppPage::Tasks => self.notice = "Process list refreshed".into(),
                AppPage::Store => self.notice = "Package status refreshed".into(),
                _ => {}
            },
            K::F2 if self.page == AppPage::Files => self.begin_file_prompt(FilePrompt::Rename),
            K::F3 if self.page == AppPage::Files => self.copy_selected(false),
            K::F4 if self.page == AppPage::Files => self.paste_file(),
            K::F6 if self.page == AppPage::Files => self.begin_file_prompt(FilePrompt::NewFile),
            K::F7 if self.page == AppPage::Files => self.begin_file_prompt(FilePrompt::NewFolder),
            K::F8 if self.page == AppPage::Files => self.begin_file_prompt(FilePrompt::Search),
            K::Delete if self.page == AppPage::Files => self.delete_selected(),
            K::KeyC if self.page == AppPage::Files && self.modifiers.control_key() => self.copy_selected(false),
            K::KeyX if self.page == AppPage::Files && self.modifiers.control_key() => self.copy_selected(true),
            K::KeyV if self.page == AppPage::Files && self.modifiers.control_key() => self.paste_file(),
            K::Backspace if self.page == AppPage::Files => {
                if self.search_results.is_some() { self.search_results = None; self.selected = 0; }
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
            K::Digit7 => self.open(AppPage::Games),
            _ => {}
        }
    }

}

#[cfg(feature = "gui")]
struct NativeApp {
    start_page: AppPage,
    state: Option<AppState>,
    window: Option<std::sync::Arc<winit::window::Window>>,
    context: Option<softbuffer::Context<std::sync::Arc<winit::window::Window>>>,
    surface: Option<softbuffer::Surface<std::sync::Arc<winit::window::Window>, std::sync::Arc<winit::window::Window>>>,
    cursor_x: f64,
    cursor_y: f64,
    startup_error: Option<String>,
}

#[cfg(feature = "gui")]
impl NativeApp {
    fn new(start_page: AppPage) -> Self {
        Self {
            start_page,
            state: None,
            window: None,
            context: None,
            surface: None,
            cursor_x: 0.0,
            cursor_y: 0.0,
            startup_error: None,
        }
    }

    fn resize_surface(&mut self, width: u32, height: u32) {
        use std::num::NonZeroU32;
        let (Some(width), Some(height)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            return;
        };
        if let Some(surface) = self.surface.as_mut() {
            if let Err(error) = surface.resize(width, height) {
                self.startup_error = Some(format!("cannot resize app surface: {error}"));
            }
        }
    }

    fn redraw(&mut self) {
        let (Some(window), Some(surface), Some(state)) =
            (self.window.as_ref(), self.surface.as_mut(), self.state.as_mut())
        else {
            return;
        };
        let size = window.inner_size();
        let (Some(width), Some(height)) =
            (std::num::NonZeroU32::new(size.width), std::num::NonZeroU32::new(size.height))
        else {
            return;
        };
        if let Err(error) = surface.resize(width, height) {
            self.startup_error = Some(format!("cannot resize app surface: {error}"));
            return;
        }
        let rows = state.lines();
        window.set_title(&format!("{} — AURIX OS", state.page.title()));
        let footer = format!(
            "{}  |  1–6 OPEN  |  ↑/↓ SELECT  |  ENTER  |  ESC BACK  |  F5 REFRESH",
            state.notice
        );
        if let Ok(mut buffer) = surface.buffer_mut() {
            render_app_lines(width.get(), height.get(), &mut buffer, state.page, &rows, &footer);
            let _ = buffer.present();
        }
    }
}

#[cfg(feature = "gui")]
impl winit::application::ApplicationHandler for NativeApp {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = winit::window::Window::default_attributes()
            .with_title("AURIX Applications")
            .with_inner_size(winit::dpi::LogicalSize::new(1000.0, 680.0))
            .with_min_inner_size(winit::dpi::LogicalSize::new(640.0, 420.0));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => std::sync::Arc::new(window),
            Err(error) => {
                self.startup_error = Some(format!("cannot create AURIX window: {error}"));
                event_loop.exit();
                return;
            }
        };
        let context = match softbuffer::Context::new(window.clone()) {
            Ok(context) => context,
            Err(error) => {
                self.startup_error = Some(format!("cannot create softbuffer context: {error}"));
                event_loop.exit();
                return;
            }
        };
        let surface = match softbuffer::Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(error) => {
                self.startup_error = Some(format!("cannot create app surface: {error}"));
                event_loop.exit();
                return;
            }
        };
        self.state = Some(AppState::new(self.start_page));
        self.context = Some(context);
        self.surface = Some(surface);
        self.window = Some(window.clone());
        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        use winit::event::{ElementState, MouseButton, WindowEvent};
        use winit::keyboard::PhysicalKey;

        if self.window.as_ref().map_or(true, |window| window.id() != window_id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.resize_surface(size.width, size.height);
                if let Some(state) = self.state.as_ref() {
                    if let Some(session) = state.terminal.as_ref() {
                        let cols = (size.width / 8).clamp(20, u16::MAX as u32) as u16;
                        let rows = (size.height / 19).clamp(5, u16::MAX as u32) as u16;
                        let _ = session.resize(rows, cols);
                    }
                }
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(size) = self.window.as_ref().map(|window| window.inner_size()) {
                    self.resize_surface(size.width, size.height);
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                if let Some(state) = self.state.as_mut() {
                    state.modifiers = modifiers.state();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_x = position.x;
                self.cursor_y = position.y;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let (Some(state), Some(window)) = (self.state.as_mut(), self.window.as_ref()) {
                    state.click_at(self.cursor_x, self.cursor_y, window.inner_size().width);
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if let Some(state) = self.state.as_mut() {
                        state.handle_key(key, event.text.as_deref());
                    }
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let terminal_active = self.state.as_mut().is_some_and(|state| {
            if state.page == AppPage::Terminal {
                let changed = state.poll_terminal();
                if changed {
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                }
            }
            state.page == AppPage::Terminal && state.terminal_exit.is_none()
        });
        if terminal_active {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                std::time::Instant::now() + std::time::Duration::from_millis(33),
            ));
        } else {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
        }
        if let Some(error) = self.startup_error.take() {
            eprintln!("aurix-apps: {error}");
            event_loop.exit();
        }
    }
}

#[cfg(feature = "gui")]
fn run_gui(app: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    if env::var_os("WAYLAND_DISPLAY").is_none()
        && env::var_os("WAYLAND_SOCKET").is_none()
        && env::var_os("DISPLAY").is_none()
    {
        return Err("no graphical display is available; in GitHub Codespaces run AURIX_GUI_APP=home ./scripts/codespaces-gui.sh and open forwarded port 6080".into());
    }
    let app_name = app.unwrap_or("home").to_ascii_lowercase();
    if app_name == "browser" || app_name == "web" {
        return aurix_apps::browser::launch().map_err(|error| error.into());
    }
    let start_page = match app_name.as_str() {
        "home" => AppPage::Home,
        "files" | "aurifiles" => AppPage::Files,
        "terminal" | "term" | "auriterm" => AppPage::Terminal,
        "settings" | "aurisettings" => AppPage::Settings,
        "tasks" | "task" | "auritask" => AppPage::Tasks,
        "store" | "auristore" => AppPage::Store,
        "network" | "aurinetwork" => AppPage::Network,
        "games" | "gamecenter" | "aurigame" => AppPage::Games,
        other => return Err(format!("unknown GUI app '{other}'; choose home, files, terminal, settings, tasks, store, network, games, or browser").into()),
    };
    let event_loop = winit::event_loop::EventLoop::new()?;
    let mut app = NativeApp::new(start_page);
    event_loop.run_app(&mut app)?;
    if let Some(error) = app.startup_error {
        return Err(error.into());
    }
    Ok(())
}


#[cfg(all(test, feature = "gui"))]
mod game_center_tests {
    use super::*;

    #[test]
    fn parses_quoted_game_commands_without_a_shell() {
        let (program, args) = parse_desktop_exec(r#""/opt/My Games/game" --fullscreen %U"#).unwrap();
        assert_eq!(program, "/opt/My Games/game");
        assert_eq!(args, vec!["--fullscreen"]);
    }

    #[test]
    fn rejects_unclosed_desktop_exec_quotes() {
        assert!(parse_desktop_exec(r#""/opt/game --fullscreen"#).is_none());
    }
}
