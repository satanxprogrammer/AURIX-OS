use aurix_core::AurixConfig;

/// Terminal layout preview for the planned desktop shell.
/// This is a development stub, not a graphical Wayland shell.
pub fn render_preview(config: &AurixConfig) {
    let width = 64;
    let line = "─".repeat(width - 2);

    println!("┌{line}┐");
    println!("│{:^62}│", "AURIX OS  •  DESKTOP PREVIEW");
    println!("├{line}┤");
    println!("│ {:<60}│", "Top bar: Applications   Search          Wi-Fi  Sound  Power");
    println!("├{line}┤");
    println!("│{:^62}│", "");
    println!("│{:^62}│", "Welcome to AURIX");
    println!("│{:^62}│", "A focused workspace with a hybrid desktop workflow.");
    println!("│{:^62}│", "");
    println!("│ {:<60}│", format!("Layout: {} | Theme: {}", config.desktop.layout, config.desktop.theme));
    println!("│ {:<60}│", format!("Workspaces: {}", config.desktop.workspaces));
    println!("│ {:<60}│", format!("Animations: {}", if config.desktop.animations { "enabled" } else { "disabled" }));
    println!("│{:^62}│", "");
    println!("├{line}┤");
    println!("│{:^62}│", "DOCK");
    println!("│{:^62}│", "Files   Terminal   Browser   Settings   App Library");
    println!("└{line}┘");
    println!("\nTerminal preview only; graphical shell implementation is a future milestone.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_runs_with_defaults() {
        render_preview(&AurixConfig::default());
    }
}
