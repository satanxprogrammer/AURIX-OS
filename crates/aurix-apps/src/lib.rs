//! Shared services and lightweight UI primitives for standalone AURIX applications.
//! This crate is deliberately independent of AuriShell.

pub mod network;
pub mod files;
#[cfg(feature = "gui")]
pub mod terminal;

use aurix_core::AurixConfig;
use font8x8::{UnicodeFonts, BASIC_FONTS};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_directory: bool,
    pub size_bytes: u64,
}

pub fn list_directory(path: &Path) -> Result<Vec<FileEntry>, String> {
    let mut entries = Vec::new();
    let reader = std::fs::read_dir(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    for item in reader {
        let item = item.map_err(|e| format!("cannot read directory entry: {e}"))?;
        let metadata = item.metadata()
            .map_err(|e| format!("cannot inspect {}: {e}", item.path().display()))?;
        entries.push(FileEntry {
            name: item.file_name().to_string_lossy().into_owned(),
            path: item.path(),
            is_directory: metadata.is_dir(),
            size_bytes: metadata.len(),
        });
    }
    entries.sort_by(|a, b| b.is_directory.cmp(&a.is_directory).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub memory_kib: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemSnapshot {
    pub processes: Vec<ProcessInfo>,
    pub total_memory_kib: Option<u64>,
    pub available_memory_kib: Option<u64>,
    pub uptime_seconds: Option<u64>,
}

pub fn system_snapshot() -> Result<SystemSnapshot, String> {
    #[cfg(target_os = "linux")]
    {
        let mut processes = Vec::new();
        for entry in std::fs::read_dir("/proc").map_err(|e| format!("cannot read /proc: {e}"))? {
            let Ok(entry) = entry else { continue };
            let name = entry.file_name();
            let Some(pid_text) = name.to_str() else { continue };
            let Ok(pid) = pid_text.parse::<u32>() else { continue };
            let status = match std::fs::read_to_string(entry.path().join("status")) {
                Ok(value) => value,
                Err(_) => continue,
            };
            let mut process_name = String::from("unknown");
            let mut memory_kib = 0;
            for line in status.lines() {
                if let Some(value) = line.strip_prefix("Name:") { process_name = value.trim().to_owned(); }
                if let Some(value) = line.strip_prefix("VmRSS:") {
                    memory_kib = value.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
                }
            }
            processes.push(ProcessInfo { pid, name: process_name, memory_kib });
        }
        processes.sort_by(|a, b| b.memory_kib.cmp(&a.memory_kib));
        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let memory_value = |key: &str| -> Option<u64> {
            meminfo.lines().find_map(|line| line.strip_prefix(key)
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|value| value.parse().ok()))
        };
        let uptime_seconds = std::fs::read_to_string("/proc/uptime").ok()
            .and_then(|v| v.split_whitespace().next()?.split('.').next()?.parse().ok());
        Ok(SystemSnapshot {
            processes,
            total_memory_kib: memory_value("MemTotal:"),
            available_memory_kib: memory_value("MemAvailable:"),
            uptime_seconds,
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err("AuriTask currently requires Linux /proc.".into())
    }
}

pub fn load_settings(path: &Path) -> Result<AurixConfig, String> {
    aurix_config::load(path)
}

pub fn save_settings(path: &Path, config: &AurixConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot create config directory: {e}"))?;
    }
    let layout = config.desktop.layout.to_string();
    let contents = format!(
        "[desktop]\ntheme = \"{}\"\nlayout = \"{}\"\nanimations = {}\nworkspaces = {}\n\n[launcher]\nshow_favorites = {}\n",
        config.desktop.theme, layout, config.desktop.animations, config.desktop.workspaces, config.launcher.show_favorites
    );
    let temp = path.with_extension("conf.tmp");
    std::fs::write(&temp, contents).map_err(|e| format!("cannot write settings: {e}"))?;
    std::fs::rename(&temp, path).map_err(|e| format!("cannot replace settings: {e}"))
}

pub fn default_settings() -> AurixConfig { AurixConfig::default() }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreItem {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub installed: bool,
}

/// Initial offline catalogue. Package installation is intentionally not claimed yet.
pub const STORE_CATALOG: &[StoreItem] = &[
    StoreItem { id: "aurix-files", name: "AuriFiles", description: "Browse local files and folders", installed: true },
    StoreItem { id: "aurix-term", name: "AuriTerm", description: "Run programs and inspect command output", installed: true },
    StoreItem { id: "aurix-settings", name: "AuriSettings", description: "View and edit desktop preferences", installed: true },
    StoreItem { id: "aurix-task", name: "AuriTask", description: "Inspect running processes and memory", installed: true },
];

/// Execute a program directly (without a command shell or shell-string interpolation).
pub fn run_program(program: &str, args: &[String], cwd: Option<&Path>) -> Result<Output, String> {
    let mut command = Command::new(program);
    command.args(args);
    if let Some(directory) = cwd { command.current_dir(directory); }
    command.output().map_err(|e| format!("could not start {program}: {e}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPage { Home, Files, Terminal, Settings, Tasks, Store, Network }

impl AppPage {
    pub const ALL: [Self; 6] = [Self::Files, Self::Terminal, Self::Settings, Self::Tasks, Self::Store, Self::Network];
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "AURIX APPLICATIONS",
            Self::Files => "AURIFILES",
            Self::Terminal => "AURITERM",
            Self::Settings => "AURISETTINGS",
            Self::Tasks => "AURITASK",
            Self::Store => "AURISTORE",
            Self::Network => "AURINETWORK",
        }
    }
}

/// Render a page with caller-provided live rows. Used by the standalone native app host.
pub fn render_app_lines(width: u32, height: u32, pixels: &mut [u32], page: AppPage, lines: &[String], footer: &str) {
    let len = width as usize * height as usize;
    if width == 0 || height == 0 || pixels.len() < len { return; }

    let compact = width < 760;
    let sidebar = if compact { 0 } else { 196 };
    let content_x = sidebar + if compact { 18 } else { 28 };
    let content_w = width.saturating_sub(content_x + 24);
    let accent = 0x006EA8FE;
    let bg_top = 0x00101927;
    let bg_bottom = 0x000D1420;

    // Low-cost layered desktop backdrop: deliberately no blur or GPU dependency.
    for y in 0..height {
        let t = y.saturating_mul(255) / height.max(1);
        let mix = |a: u32, b: u32| ((a * (255 - t) + b * t) / 255) & 0xff;
        let color = (mix((bg_top >> 16) & 255, (bg_bottom >> 16) & 255) << 16)
            | (mix((bg_top >> 8) & 255, (bg_bottom >> 8) & 255) << 8)
            | mix(bg_top & 255, bg_bottom & 255);
        rect(pixels, width, height, 0, y, width, 1, color);
    }

    // Native workspace header.
    rect(pixels, width, height, 0, 0, width, 62, 0x00172231);
    rect(pixels, width, height, 0, 61, width, 1, 0x002B3B50);
    rect(pixels, width, height, 22, 19, 5, 24, accent);
    rect(pixels, width, height, 31, 19, 5, 24, 0x004A7FC0);
    text_scaled(pixels, width, height, 46, 20, "AURIX", 0x00F3F6FB, 2);
    text(pixels, width, height, 132, 27, "NATIVE WORKSPACE", 0x008FA3BC);
    let ready_x = width.saturating_sub(132);
    rect(pixels, width, height, ready_x, 25, 7, 7, 0x0046C28A);
    text(pixels, width, height, ready_x + 14, 24, "LOCAL SESSION", 0x00A7B8CA);

    // App rail belongs to this native app host, not AuriShell.
    if !compact {
        rect(pixels, width, height, 0, 62, sidebar, height.saturating_sub(108), 0x00131D2A);
        text(pixels, width, height, 22, 86, "YOUR WORKSPACE", 0x006F829B);
        for (index, item) in AppPage::ALL.iter().enumerate() {
            let y = 124 + index as u32 * 46;
            let active = *item == page;
            if active {
                rounded_panel(pixels, width, height, 12, y - 9, sidebar - 24, 36, 0x00283D55);
                rect(pixels, width, height, 12, y - 9, 3, 36, accent);
            }
            let (glyph, label) = match item {
                AppPage::Files => ("F", "Files"),
                AppPage::Terminal => ("_", "Terminal"),
                AppPage::Settings => ("S", "Settings"),
                AppPage::Tasks => ("T", "Task Manager"),
                AppPage::Store => ("A", "App Store"),
                AppPage::Network => ("N", "Network"),
                AppPage::Home => ("H", "Home"),
            };
            rounded_panel(pixels, width, height, 24, y - 5, 25, 25, if active { 0x003D5B7C } else { 0x00243141 });
            text(pixels, width, height, 32, y + 3, glyph, if active { 0x00FFFFFF } else { 0x0097A9BD });
            text(pixels, width, height, 60, y + 3, label, if active { 0x00F2F5FA } else { 0x0099A9BC });
        }
        rect(pixels, width, height, sidebar - 1, 82, 1, height.saturating_sub(142), 0x002A394B);
        let bottom = height.saturating_sub(82);
        text(pixels, width, height, 22, bottom, "AURIX OS", 0x008FA3BC);
        text(pixels, width, height, 22, bottom + 17, "RUST-FIRST USERSPACE", 0x005F7188);
    }

    // Page heading and contextual subtitle.
    text(pixels, width, height, content_x, 88, "APPLICATIONS  /  WORKSPACE", 0x007D91AA);
    text_scaled(pixels, width, height, content_x, 108, page.title(), 0x00F2F5FA, 2);
    let subtitle = match page {
        AppPage::Home => "Your native tools, together in one place",
        AppPage::Files => "Browse, organize and edit local files",
        AppPage::Terminal => "A persistent shell session on your system",
        AppPage::Settings => "Configure your AURIX desktop preferences",
        AppPage::Tasks => "Live view of processes and system memory",
        AppPage::Store => "First-party applications catalogue",
        AppPage::Network => "Network interfaces and Wi-Fi connections",
    };
    text(pixels, width, height, content_x, 132, subtitle, 0x008FA3BC);

    // Content card with a quiet border and inset highlight.
    let panel_y = 164;
    let panel_h = height.saturating_sub(222);
    rounded_panel(pixels, width, height, content_x, panel_y, content_w, panel_h, 0x00192331);
    rect(pixels, width, height, content_x + 1, panel_y + 1, content_w.saturating_sub(2), 1, 0x002F435A);

    if page == AppPage::Home {
        // Overview banner and six app rows. Row geometry stays aligned with click_at().
        rounded_panel(pixels, width, height, content_x + 18, panel_y + 16, content_w.saturating_sub(36), 70, 0x00213144);
        rect(pixels, width, height, content_x + 18, panel_y + 16, 3, 70, accent);
        text(pixels, width, height, content_x + 34, panel_y + 31, "WELCOME TO AURIX", 0x00EAF1F9);
        text(pixels, width, height, content_x + 34, panel_y + 52, "A lightweight native environment for everyday work.", 0x0097A9BD);
    }

    let row_start = if page == AppPage::Home { panel_y + 108 } else { panel_y + 18 };
    let row_height = if page == AppPage::Home { 39 } else { 27 };
    let visible = height.saturating_sub(row_start + 66) / row_height;
    for (index, line) in lines.iter().take(visible as usize).enumerate() {
        let y = row_start + index as u32 * row_height;
        let selected = line.starts_with("> ");
        let is_heading = index == 0 && page != AppPage::Home;
        if selected {
            rounded_panel(pixels, width, height, content_x + 12, y - 4, content_w.saturating_sub(24), row_height.saturating_sub(1), 0x00283D55);
            rect(pixels, width, height, content_x + 12, y - 4, 3, row_height.saturating_sub(1), accent);
        } else if page == AppPage::Home && index < 6 {
            rounded_panel(pixels, width, height, content_x + 12, y - 4, content_w.saturating_sub(24), row_height.saturating_sub(1), 0x001E2B3B);
            rounded_panel(pixels, width, height, content_x + 22, y + 1, 25, 25, 0x00304762);
            let icon = ["F", "_", "S", "T", "A", "N"][index];
            text(pixels, width, height, content_x + 31, y + 9, icon, 0x00E4EDF8);
        }
        if is_heading {
            text(pixels, width, height, content_x + 22, y + 3, line, 0x00EAF1F9);
        } else {
            let text_x = if page == AppPage::Home && index < 6 { content_x + 58 } else { content_x + 22 };
            let color = if selected { 0x00F4F7FC } else if line.is_empty() { 0x007D91AA } else { 0x00B8C5D6 };
            text(pixels, width, height, text_x, y + 5, line, color);
        }
        if !selected && page != AppPage::Home && !line.is_empty() {
            rect(pixels, width, height, content_x + 20, y + row_height - 2, content_w.saturating_sub(40), 1, 0x001F2C3B);
        }
    }

    // Footer is always visible and reports real app state supplied by the host.
    let footer_y = height.saturating_sub(46);
    rect(pixels, width, height, 0, footer_y, width, 46, 0x00131C28);
    rect(pixels, width, height, 0, footer_y, width, 1, 0x002A394B);
    rect(pixels, width, height, 20, footer_y + 19, 6, 6, 0x0046C28A);
    text(pixels, width, height, 34, footer_y + 16, "AURIX OS", 0x008FA3BC);
    text(pixels, width, height, 116, footer_y + 16, footer, 0x0096A8BD);
}

fn rounded_panel(p: &mut [u32], w: u32, h: u32, x: u32, y: u32, rw: u32, rh: u32, color: u32) {
    if rw < 3 || rh < 3 { rect(p, w, h, x, y, rw, rh, color); return; }
    rect(p, w, h, x + 1, y, rw - 2, rh, color);
    rect(p, w, h, x, y + 1, 1, rh - 2, color);
    rect(p, w, h, x + rw - 1, y + 1, 1, rh - 2, color);
}

/// Draw a compact app-hub screen into an RGB 0x00RRGGBB framebuffer.
/// The host window/event loop is kept outside this crate and outside AuriShell.
pub fn render_app_page(width: u32, height: u32, pixels: &mut [u32], page: AppPage) {
    let len = width as usize * height as usize;
    if width == 0 || height == 0 || pixels.len() < len { return; }
    pixels[..len].fill(0x00111620);
    rect(pixels, width, height, 0, 0, width, 52, 0x001D2635);
    rect(pixels, width, height, 22, 17, 4, 20, 0x006EA8FE);
    text(pixels, width, height, 38, 18, "AURIX / APPS", 0x00F2F5FA);
    text(pixels, width, height, 24, 76, page.title(), 0x00F2F5FA);
    match page {
        AppPage::Home => {
            for (i, app) in AppPage::ALL.iter().enumerate() {
                let col = i % 2;
                let row = i / 2;
                let x = 24 + col as u32 * (width.saturating_sub(60) / 2);
                let y = 112 + row as u32 * 104;
                rect(pixels, width, height, x, y, (width / 2).saturating_sub(38), 82, 0x00232E3E);
                rect(pixels, width, height, x + 14, y + 14, 34, 34, 0x003B5575);
                text(pixels, width, height, x + 60, y + 22, app.title(), 0x00E7EDF6);
                text(pixels, width, height, x + 60, y + 44, "OPEN APP", 0x008FA9C8);
            }
        }
        AppPage::Files => text(pixels, width, height, 24, 116, "LOCAL FILE BROWSER SERVICE READY", 0x00A9B8CB),
        AppPage::Terminal => text(pixels, width, height, 24, 116, "DIRECT PROCESS EXECUTION SERVICE READY", 0x00A9B8CB),
        AppPage::Settings => text(pixels, width, height, 24, 116, "CONFIGURATION EDITOR SERVICE READY", 0x00A9B8CB),
        AppPage::Tasks => text(pixels, width, height, 24, 116, "LINUX PROCESS MONITOR SERVICE READY", 0x00A9B8CB),
        AppPage::Store => text(pixels, width, height, 24, 116, "OFFLINE APPLICATION CATALOG READY", 0x00A9B8CB),
        AppPage::Network => text(pixels, width, height, 24, 116, "NETWORKMANAGER WIFI SERVICE READY", 0x00A9B8CB),
    }
    text(pixels, width, height, 24, height.saturating_sub(28), "AURIX APPS  |  ESC: BACK  |  LOW-OVERHEAD UI", 0x007C8DA4);
}

fn text_scaled(p: &mut [u32], w: u32, h: u32, x: u32, y: u32, value: &str, color: u32, scale: u32) {
    let mut cursor = x;
    for ch in value.chars() {
        let glyph = BASIC_FONTS.get(ch).or_else(|| BASIC_FONTS.get('?'));
        if let Some(glyph) = glyph {
            for (gy, bits) in glyph.iter().enumerate() {
                for gx in 0..8 {
                    if *bits & (1 << gx) != 0 {
                        rect(p, w, h, cursor + gx * scale, y + gy as u32 * scale, scale, scale, color);
                    }
                }
            }
        }
        cursor = cursor.saturating_add(8 * scale);
        if cursor >= w { break; }
    }
}

fn alpha_blend(background: u32, foreground: u32, alpha: u32) -> u32 {
    let inverse = 255 - alpha.min(255);
    let channel = |shift: u32| {
        ((((background >> shift) & 0xff) * inverse
            + ((foreground >> shift) & 0xff) * alpha.min(255)) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

fn rect(p: &mut [u32], w: u32, h: u32, x: u32, y: u32, rw: u32, rh: u32, color: u32) {
    let xe = x.saturating_add(rw).min(w);
    let ye = y.saturating_add(rh).min(h);
    for row in y.min(h)..ye {
        let start = row as usize * w as usize + x.min(w) as usize;
        let end = row as usize * w as usize + xe as usize;
        p[start..end].fill(color);
    }
}

fn text(p: &mut [u32], w: u32, h: u32, x: u32, y: u32, value: &str, color: u32) {
    let mut cursor = x;
    for ch in value.chars() {
        let glyph = BASIC_FONTS.get(ch).or_else(|| BASIC_FONTS.get('?'));
        if let Some(glyph) = glyph {
            for (gy, bits) in glyph.iter().enumerate() {
                for gx in 0..8 {
                    if *bits & (1 << gx) != 0 {
                        let px = cursor + gx;
                        let py = y + gy as u32;
                        if px < w && py < h { p[py as usize * w as usize + px as usize] = color; }
                    }
                }
            }
        }
        cursor = cursor.saturating_add(8);
        if cursor >= w { break; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aurix_core::LayoutMode;
    #[test]
    fn app_ui_renders_inside_framebuffer() {
        let mut pixels = vec![0; 640 * 400];
        render_app_page(640, 400, &mut pixels, AppPage::Home);
        assert_eq!(pixels.len(), 640 * 400);
        assert_ne!(pixels[0], 0);
    }
    #[test]
    fn store_catalog_contains_the_first_party_apps() {
        assert!(STORE_CATALOG.iter().any(|item| item.id == "aurix-files"));
        assert!(STORE_CATALOG.iter().any(|item| item.id == "aurix-task"));
    }
    #[test]
    fn settings_round_trip() {
        let mut config = default_settings();
        config.desktop.theme = "light".into();
        config.desktop.layout = LayoutMode::Tiling;
        let encoded = format!("[desktop]\ntheme = \"{}\"\nlayout = \"{}\"\nanimations = {}\nworkspaces = {}\n\n[launcher]\nshow_favorites = {}\n",
            config.desktop.theme, config.desktop.layout, config.desktop.animations, config.desktop.workspaces, config.launcher.show_favorites);
        let parsed = aurix_config::parse(&encoded).expect("serialized config parses");
        assert_eq!(parsed, config);
    }
}
