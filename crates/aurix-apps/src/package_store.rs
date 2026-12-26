//! Lightweight distro package-manager bridge used by AuriStore.
//! Only fixed catalogue entries can be installed; no shell is involved.

use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy)]
pub struct Package {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    apt: &'static str,
    dnf: &'static str,
    pacman: &'static str,
}

pub const CATALOG: &[Package] = &[
    Package { id: "firefox", name: "Firefox", description: "Web browser", apt: "firefox-esr", dnf: "firefox", pacman: "firefox" },
    Package { id: "geany", name: "Geany", description: "Lightweight code editor", apt: "geany", dnf: "geany", pacman: "geany" },
    Package { id: "python", name: "Python 3", description: "Python runtime and tools", apt: "python3", dnf: "python3", pacman: "python" },
    Package { id: "java", name: "OpenJDK", description: "Java development kit", apt: "default-jdk", dnf: "java-latest-openjdk-devel", pacman: " jdk-openjdk" },
    Package { id: "git", name: "Git", description: "Version control", apt: "git", dnf: "git", pacman: "git" },
    Package { id: "htop", name: "Htop", description: "Interactive process monitor", apt: "htop", dnf: "htop", pacman: "htop" },
];

#[derive(Debug, Clone, Copy)]
enum Manager { Apt, Dnf, Pacman }

fn executable(name: &str) -> bool {
    std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p))
        .any(|dir| dir.join(name).is_file())
}

fn manager() -> Result<Manager, String> {
    if executable("apt-get") { Ok(Manager::Apt) }
    else if executable("dnf") { Ok(Manager::Dnf) }
    else if executable("pacman") { Ok(Manager::Pacman) }
    else { Err("No supported package manager found (apt, dnf or pacman).".into()) }
}

fn package_name(package: &Package, manager: Manager) -> &'static str {
    match manager { Manager::Apt => package.apt, Manager::Dnf => package.dnf, Manager::Pacman => package.pacman.trim() }
}

pub fn installed(id: &str) -> Result<bool, String> {
    let package = CATALOG.iter().find(|item| item.id == id).ok_or("Unknown catalogue item")?;
    let manager = manager()?;
    let name = package_name(package, manager);
    let status = match manager {
        Manager::Apt => Command::new("dpkg-query").args(["-W", "-f=${Status}", name]).stderr(Stdio::null()).output().map(|output| {
            if !output.status.success() { return false; }
            String::from_utf8_lossy(&output.stdout).trim() == "install ok installed"
        }),
        Manager::Dnf => Command::new("rpm").args(["-q", name]).stdout(Stdio::null()).stderr(Stdio::null()).status(),
        Manager::Pacman => Command::new("pacman").args(["-Q", name]).stdout(Stdio::null()).stderr(Stdio::null()).status(),
    }.map_err(|error| format!("Cannot query installed packages: {error}"))?;
    match status {
        Ok(installed) => Ok(installed),
        Err(error) => Err(format!("Cannot query installed packages: {error}")),
    }
}

/// Starts a privileged package-manager operation through PolicyKit. The caller
/// never passes arbitrary commands or package names to a shell.
pub fn install(id: &str) -> Result<(), String> {
    let package = CATALOG.iter().find(|item| item.id == id).ok_or("Unknown catalogue item")?;
    let manager = manager()?;
    let name = package_name(package, manager);
    if !executable("pkexec") {
        return Err("PolicyKit (pkexec) is unavailable; install packages with your system package manager.".into());
    }
    let (program, args): (&str, Vec<&str>) = match manager {
        Manager::Apt => ("apt-get", vec!["install", "-y", name]),
        Manager::Dnf => ("dnf", vec!["install", "-y", name]),
        Manager::Pacman => ("pacman", vec!["-S", "--noconfirm", name]),
    };
    Command::new("pkexec").arg(program).args(args).stdin(Stdio::null())
        .spawn().map(|_| ()).map_err(|error| format!("Could not start package installation: {error}"))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_ids_are_unique_and_commands_are_fixed() {
        for (index, package) in CATALOG.iter().enumerate() {
            assert!(!package.id.is_empty());
            assert!(!package.apt.is_empty());
            assert!(!package.dnf.is_empty());
            assert!(!package.pacman.trim().is_empty());
            assert!(!CATALOG[..index].iter().any(|prior| prior.id == package.id));
        }
    }

    #[test]
    fn unknown_package_ids_are_rejected_before_execution() {
        assert!(installed("not-in-catalogue").is_err());
        assert!(install("not-in-catalogue").is_err());
    }
}
