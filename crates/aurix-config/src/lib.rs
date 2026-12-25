use aurix_core::{AurixConfig, LayoutMode};
use std::{fs, path::Path};

pub fn load(path: &Path) -> Result<AurixConfig, String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    parse(&contents)
}

/// Parse the supported INI-like AURIX configuration subset.
/// Unknown sections, keys, and invalid values are reported as errors.
pub fn parse(contents: &str) -> Result<AurixConfig, String> {
    let mut config = AurixConfig::default();
    let mut section = String::new();

    for (index, raw_line) in contents.lines().enumerate() {
        let line_no = index + 1;
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_owned();
            if section != "desktop" && section != "launcher" {
                return Err(format!("line {line_no}: unknown section [{section}]"));
            }
            continue;
        }

        let (key, value) = line.split_once('=')
            .ok_or_else(|| format!("line {line_no}: expected key = value"))?;
        let key = key.trim();
        let value = value.trim().trim_matches('"');

        match (section.as_str(), key) {
            ("desktop", "theme") if value == "midnight" || value == "light" => {
                config.desktop.theme = value.to_owned();
            }
            ("desktop", "theme") => {
                return Err(format!("line {line_no}: theme must be midnight or light"));
            }
            ("desktop", "layout") => {
                config.desktop.layout = value.parse::<LayoutMode>()
                    .map_err(|error| format!("line {line_no}: {error}"))?;
            }
            ("desktop", "animations") => {
                config.desktop.animations = parse_bool(value, line_no)?;
            }
            ("desktop", "workspaces") => {
                let count: u8 = value.parse()
                    .map_err(|_| format!("line {line_no}: workspaces must be an integer"))?;
                if !(1..=10).contains(&count) {
                    return Err(format!("line {line_no}: workspaces must be between 1 and 10"));
                }
                config.desktop.workspaces = count;
            }
            ("launcher", "show_favorites") => {
                config.launcher.show_favorites = parse_bool(value, line_no)?;
            }
            _ => return Err(format!("line {line_no}: unknown setting [{section}] {key}")),
        }
    }

    Ok(config)
}

fn parse_bool(value: &str, line: usize) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("line {line}: expected true or false")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_configuration() {
        let config = parse("[desktop]\ntheme = \"light\"\nlayout = \"tiling\"\nanimations = false\nworkspaces = 6\n[launcher]\nshow_favorites = true")
            .expect("valid config");
        assert_eq!(config.desktop.theme, "light");
        assert_eq!(config.desktop.layout, LayoutMode::Tiling);
        assert_eq!(config.desktop.workspaces, 6);
        assert!(!config.desktop.animations);
        assert!(config.launcher.show_favorites);
    }

    #[test]
    fn rejects_invalid_workspace_count() {
        assert!(parse("[desktop]\nworkspaces = 99").is_err());
    }

    #[test]
    fn rejects_unknown_keys() {
        assert!(parse("[desktop]\nwallpaper = \"x\"").is_err());
    }
}
