//! Linux networking integration through NetworkManager's nmcli client.
//! All arguments are passed directly to the process; no shell is involved.
use std::process::{Command, Output};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub in_use: bool,
    pub ssid: String,
    pub signal: u8,
    pub security: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSnapshot {
    pub wifi_enabled: bool,
    pub active_connection: Option<String>,
    pub interface: Option<String>,
    pub state: String,
    pub ipv4_addresses: Vec<String>,
    pub gateway: Option<String>,
    pub dns_servers: Vec<String>,
    pub networks: Vec<WifiNetwork>,
}

fn nmcli(args: &[&str]) -> Result<Output, String> {
    Command::new("nmcli").args(args).output()
        .map_err(|e| format!("NetworkManager CLI (nmcli) is unavailable: {e}"))
}

fn checked(args: &[&str]) -> Result<String, String> {
    let output = nmcli(args)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()
            .if_empty("NetworkManager command failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

trait EmptyFallback { fn if_empty(self, fallback: &str) -> String; }
impl EmptyFallback for String {
    fn if_empty(self, fallback: &str) -> String { if self.is_empty() { fallback.into() } else { self } }
}

fn fields(line: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    for ch in line.chars() {
        if escaped { current.push(ch); escaped = false; }
        else if ch == '\\' { escaped = true; }
        else if ch == ':' { values.push(std::mem::take(&mut current)); }
        else { current.push(ch); }
    }
    if escaped { current.push('\\'); }
    values.push(current);
    values
}

pub fn snapshot() -> Result<NetworkSnapshot, String> {
    let wifi_enabled = checked(&["radio", "wifi"])?.eq_ignore_ascii_case("enabled");
    let devices = checked(&["-t", "-f", "DEVICE,TYPE,STATE,CONNECTION", "device", "status"])?;
    let mut interface = None;
    let mut active_connection = None;
    let mut state = "disconnected".to_owned();
    for line in devices.lines() {
        let f = fields(line);
        if f.get(1).is_some_and(|v| v == "wifi") {
            interface = f.first().cloned();
            state = f.get(2).cloned().unwrap_or_else(|| state.clone());
            active_connection = f.get(3).filter(|v| !v.is_empty()).cloned();
            break;
        }
    }
    let mut ipv4_addresses = Vec::new();
    let mut gateway = None;
    let mut dns_servers = Vec::new();
    if let Some(device) = interface.as_deref() {
        if let Ok(details) = checked(&["-t", "-f", "IP4.ADDRESS,IP4.GATEWAY,IP4.DNS", "device", "show", device]) {
            for line in details.lines() {
                if let Some((key, value)) = line.split_once(":") {
                    if key.starts_with("IP4.ADDRESS") && !value.is_empty() { ipv4_addresses.push(value.to_owned()); }
                    else if key.starts_with("IP4.GATEWAY") && !value.is_empty() { gateway = Some(value.to_owned()); }
                    else if key.starts_with("IP4.DNS") && !value.is_empty() { dns_servers.push(value.to_owned()); }
                }
            }
        }
    }
    let raw = checked(&["-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list", "--rescan", "no"])?;
    let networks = raw.lines().filter_map(|line| {
        let f = fields(line);
        let ssid = f.get(1)?.clone();
        if ssid.is_empty() { return None; }
        Some(WifiNetwork {
            in_use: f.first().is_some_and(|v| v == "*"),
            ssid,
            signal: f.get(2).and_then(|v| v.parse().ok()).unwrap_or(0),
            security: f.get(3).cloned().unwrap_or_default(),
        })
    }).collect();
    Ok(NetworkSnapshot { wifi_enabled, active_connection, interface, state, ipv4_addresses, gateway, dns_servers, networks })
}

pub fn set_wifi_enabled(enabled: bool) -> Result<(), String> {
    checked(&["radio", "wifi", if enabled { "on" } else { "off" }]).map(|_| ())
}

pub fn rescan() -> Result<(), String> {
    checked(&["device", "wifi", "rescan"]).map(|_| ())
}

/// Activate an already-saved NetworkManager profile by its exact profile name.
pub fn connect_saved_profile(profile: &str) -> Result<(), String> {
    if profile.trim().is_empty() { return Err("profile name cannot be empty".into()); }
    checked(&["connection", "up", "id", profile]).map(|_| ())
}

pub fn disconnect_wifi() -> Result<(), String> {
    let snap = snapshot()?;
    let device = snap.interface.ok_or_else(|| "no Wi-Fi interface found".to_owned())?;
    checked(&["device", "disconnect", &device]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_nmcli_escaped_fields() {
        assert_eq!(fields(r"wlan0:wifi:connected:Home\: upstairs"), vec!["wlan0", "wifi", "connected", "Home: upstairs"]);
    }
    #[test]
    fn ignores_hidden_ssids() {
        let line = "::72:WPA2";
        assert!(fields(line).get(1).is_some_and(|ssid| ssid.is_empty()));
    }
}
