//! Shared semantic theme tokens for every AURIX surface.
//!
//! Apps and shell components consume semantic roles rather than hard-coded
//! colors. A single ThemeManager owns the active theme and revision.

use std::sync::{Arc, RwLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl Color {
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue, alpha: 255 }
    }

    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self { red, green, blue, alpha }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub radius_small: u8,
    pub radius_medium: u8,
    pub radius_large: u8,
    pub spacing: u8,
    pub panel_height: u16,
    pub dock_height: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub palette: Palette,
    pub metrics: Metrics,
}

impl Theme {
    pub const fn aurix_midnight() -> Self {
        Self {
            name: "AURIX Midnight",
            palette: Palette {
                background: Color::rgb(12, 8, 25),
                surface: Color::rgba(30, 19, 47, 245),
                surface_elevated: Color::rgb(48, 31, 70),
                border: Color::rgb(91, 62, 119),
                text: Color::rgb(246, 237, 255),
                text_muted: Color::rgb(190, 169, 211),
                accent: Color::rgb(190, 126, 235),
                accent_hover: Color::rgb(216, 160, 255),
                success: Color::rgb(112, 207, 164),
                warning: Color::rgb(244, 190, 112),
                danger: Color::rgb(239, 112, 143),
            },
            metrics: Metrics {
                radius_small: 6,
                radius_medium: 10,
                radius_large: 16,
                spacing: 8,
                panel_height: 34,
                dock_height: 64,
            },
        }
    }

    pub const fn aurix_light() -> Self {
        Self {
            name: "AURIX Light",
            palette: Palette {
                background: Color::rgb(244, 239, 249),
                surface: Color::rgba(255, 252, 255, 245),
                surface_elevated: Color::rgb(235, 225, 245),
                border: Color::rgb(207, 190, 222),
                text: Color::rgb(43, 31, 55),
                text_muted: Color::rgb(105, 88, 120),
                accent: Color::rgb(126, 70, 166),
                accent_hover: Color::rgb(151, 91, 192),
                success: Color::rgb(42, 133, 93),
                warning: Color::rgb(165, 111, 30),
                danger: Color::rgb(178, 58, 86),
            },
            metrics: Metrics {
                radius_small: 6,
                radius_medium: 10,
                radius_large: 16,
                spacing: 8,
                panel_height: 34,
                dock_height: 64,
            },
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::aurix_midnight()
    }
}

#[derive(Clone, Debug)]
pub struct ThemeSnapshot {
    pub revision: u64,
    pub theme: Theme,
}

#[derive(Clone, Debug)]
pub struct ThemeManager {
    state: Arc<RwLock<ThemeSnapshot>>,
}

impl ThemeManager {
    pub fn new(theme: Theme) -> Self {
        Self {
            state: Arc::new(RwLock::new(ThemeSnapshot { revision: 0, theme })),
        }
    }

    pub fn snapshot(&self) -> ThemeSnapshot {
        self.state.read().expect("theme lock poisoned").clone()
    }

    pub fn set_theme(&self, theme: Theme) -> u64 {
        let mut state = self.state.write().expect("theme lock poisoned");
        if state.theme != theme {
            state.theme = theme;
            state.revision = state.revision.wrapping_add(1);
        }
        state.revision
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new(Theme::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_surfaces_share_one_theme_state() {
        let shell = ThemeManager::default();
        let app = shell.clone();
        let revision = shell.set_theme(Theme::aurix_light());
        assert_eq!(revision, 1);
        assert_eq!(app.snapshot().theme.name, "AURIX Light");
        assert_eq!(app.snapshot().revision, 1);
    }

    #[test]
    fn setting_identical_theme_does_not_emit_new_revision() {
        let manager = ThemeManager::default();
        assert_eq!(manager.set_theme(Theme::default()), 0);
    }
}
