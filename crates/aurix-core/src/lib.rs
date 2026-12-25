use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    Hybrid,
    Tiling,
    Floating,
}

impl fmt::Display for LayoutMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hybrid => write!(f, "hybrid"),
            Self::Tiling => write!(f, "tiling"),
            Self::Floating => write!(f, "floating"),
        }
    }
}

impl std::str::FromStr for LayoutMode {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "hybrid" => Ok(Self::Hybrid),
            "tiling" => Ok(Self::Tiling),
            "floating" => Ok(Self::Floating),
            other => Err(format!("unsupported desktop layout: {other}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopConfig {
    pub theme: String,
    pub layout: LayoutMode,
    pub animations: bool,
    pub workspaces: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LauncherConfig {
    pub show_favorites: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AurixConfig {
    pub desktop: DesktopConfig,
    pub launcher: LauncherConfig,
}

impl Default for AurixConfig {
    fn default() -> Self {
        Self {
            desktop: DesktopConfig {
                theme: "midnight".into(),
                layout: LayoutMode::Hybrid,
                animations: true,
                workspaces: 4,
            },
            launcher: LauncherConfig { show_favorites: true },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_hybrid_layout() {
        let config = AurixConfig::default();
        assert_eq!(config.desktop.layout, LayoutMode::Hybrid);
        assert_eq!(config.desktop.workspaces, 4);
    }

    #[test]
    fn layout_mode_parses_and_displays() {
        let mode: LayoutMode = "tiling".parse().expect("valid layout");
        assert_eq!(mode, LayoutMode::Tiling);
        assert_eq!(mode.to_string(), "tiling");
    }
}
