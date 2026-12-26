//! Opens a real installed browser in its own top-level window.
//! AURIX does not embed a browser engine or proxy web content.

use std::process::Command;

const BROWSERS: &[&str] = &[
    "firefox", "firefox-esr", "chromium", "chromium-browser",
    "google-chrome", "epiphany",
];

fn find_browser() -> Option<String> {
    let paths = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&paths) {
        for browser in BROWSERS {
            let candidate = directory.join(browser);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }
    None
}

pub fn launch() -> Result<(), String> {
    let browser = find_browser().ok_or_else(|| {
        "No supported browser is installed. Open AuriStore and install Firefox, then retry.".to_owned()
    })?;
    Command::new(&browser)
        .arg("--new-window")
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not start browser {}: {error}", browser))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_candidates_are_unique() {
        for (index, candidate) in BROWSERS.iter().enumerate() {
            assert!(!candidate.is_empty());
            assert!(!BROWSERS[..index].contains(candidate));
        }
    }
}
