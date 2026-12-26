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

    // Low-cost native desktop frame: no blur, GPU dependency, or per-frame assets.
    for y in 0..height {
        let t = y.saturating_mul(10) / height.max(1);
        let shade = 0x00101825_u32.saturating_add((t << 16) | (t << 8));
        rect(pixels, width, height, 0, y, width, 1, shade);
    }

    let compact = width < 620;
    let sidebar = if compact { 0 } else { 176 };
    let content_x = sidebar + 20;
    let content_w = width.saturating_sub(content_x + 20);
    let accent = 0x006EA8FE;

    // Top system strip.
    rect(pixels, width, height, 0, 0, width, 54, 0x00192331);
    rect(pixels, width, height, 20, 17, 4, 20, accent);
    text_scaled(pixels, width, height, 34, 14, "AURIX", 0x00F2F5FA, 2);
    text(pixels, width, height, 92, 18, "NATIVE WORKSPACE", 0x008FA3BC);
    rect(pixels, width, height, width.saturating_sub(112), 17, 7, 7, 0x0046C28A);
    text(pixels, width, height, width.saturating_sub(98), 17, "SYSTEM READY", 0x0099B9AA);

    // App navigation rail is part of the native app host, not AuriShell.
    if !compact {
        rect(pixels, width, height, 0, 54, sidebar, height.saturating_sub(96), 0x00151E2B);
        text(pixels, width, height, 18, 76, "WORKSPACE", 0x006F829B);
        for (index, item) in AppPage::ALL.iter().enumerate() {
            let y = 100 + index as u32 * 38;
            if *item == page {
                rect(pixels, width, height, 10, y.saturating_sub(7), sidebar - 20, 30, 0x00283D55);
                rect(pixels, width, height, 10, y.saturating_sub(7), 3, 30, accent);
            }
            let label = match item {
                AppPage::Files => "FILES",
                AppPage::Terminal => "TERMINAL",
                AppPage::Settings => "SETTINGS",
                AppPage::Tasks => "TASK MANAGER",
                AppPage::Store => "APP STORE",
                AppPage::Network => "NETWORK",
                AppPage::Home => "HOME",
            };
            text(pixels, width, height, 24, y, label,
                if *item == page { 0x00F2F5FA } else { 0x0099A9BC });
        }
        rect(pixels, width, height, sidebar - 1, 70, 1, height.saturating_sub(120), 0x002A394B);
        text(pixels, width, height, 18, height.saturating_sub(64), "AURIX OS", 0x008FA3BC);
        text(pixels, width, height, 18, height.saturating_sub(48), "RUST NATIVE", 0x005F7188);
    }

    // Main content surface.
    text(pixels, width, height, content_x, 78, "APPLICATION", 0x007D91AA);
    text_scaled(pixels, width, height, content_x, 91, page.title(), 0x00F2F5FA, 2);
    rect(pixels, width, height, content_x, 116, content_w, 1, 0x00303F52);

    let panel_y = 128;
    let panel_h = height.saturating_sub(182);
    if page == AppPage::Terminal {
        // Subtle glass-tinted terminal surface. XRGB backends cannot provide
        // real compositor transparency, so blend against this desktop backdrop.
        rect(pixels, width, height, content_x, panel_y, content_w, panel_h, 0x00131D2A);
        for y in panel_y..panel_y.saturating_add(panel_h).min(height) {
            for x in content_x..content_x.saturating_add(content_w).min(width) {
                let index = y as usize * width as usize + x as usize;
                pixels[index] = alpha_blend(pixels[index], 0x00D9E8F8, 18);
            }
        }
        rect(pixels, width, height, content_x, panel_y, content_w, 1, 0x00435D78);
        rect(pixels, width, height, content_x, panel_y.saturating_add(panel_h).saturating_sub(1), content_w, 1, 0x002B4057);
        rect(pixels, width, height, content_x, panel_y, 1, panel_h, 0x002B4057);
        rect(pixels, width, height, content_x.saturating_add(content_w).saturating_sub(1), panel_y, 1, panel_h, 0x002B4057);
    } else {
        rect(pixels, width, height, content_x, panel_y, content_w, panel_h, 0x00192331);
        rect(pixels, width, height, content_x, panel_y, content_w, 1, 0x002A3A4E);
        rect(pixels, width, height, content_x, panel_y, 1, panel_h, 0x002A3A4E);
    }

    let visible = height.saturating_sub(182) / 24;
    for (index, line) in lines.iter().take(visible as usize).enumerate() {
        let y = 141 + index as u32 * 24;
        if line.starts_with("> ") {
            rect(pixels, width, height, content_x + 8, y.saturating_sub(5), content_w.saturating_sub(16), 21, 0x00283D55);
            rect(pixels, width, height, content_x + 8, y.saturating_sub(5), 2, 21, accent);
            text(pixels, width, height, content_x + 18, y, line, 0x00F4F7FC);
        } else {
            if !line.is_empty() {
                rect(pixels, width, height, content_x + 10, y + 20, content_w.saturating_sub(20), 1, 0x001F2C3B);
            }
            text(pixels, width, height, content_x + 18, y, line, 0x00B8C5D6);
        }
    }

    // Persistent status/footer bar.
    rect(pixels, width, height, 0, height.saturating_sub(42), width, 42, 0x00141D29);
    rect(pixels, width, height, 0, height.saturating_sub(42), width, 1, 0x002A394B);
    text(pixels, width, height, 20, height.saturating_sub(26), "AURIX OS", 0x007F93AB);
    text(pixels, width, height, 112, height.saturating_sub(26), footer, 0x0096A8BD);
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
