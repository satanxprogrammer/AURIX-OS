use aurix_config::load;
use aurix_core::AurixConfig;
use std::{env, path::PathBuf, process};

fn main() {
    let command = env::args().nth(1).unwrap_or_else(|| "help".into());
    let result = match command.as_str() {
        "version" | "--version" | "-V" => {
            println!("AURIX OS developer tools {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "doctor" => doctor(),
        "vgpu" => vgpu_status(),
        "config" => show_config(),
        "shell-demo" => {
            let mut pixels = vec![0_u32; 80 * 24];
            aurix_shell::render_frame(80, 24, &mut pixels);
            println!("AuriShell preview rendered: 80x24 software framebuffer.");
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(format!("unknown command: {other}\nRun `aurix help`.")),
    };

    if let Err(error) = result {
        eprintln!("aurix: {error}");
        process::exit(1);
    }
}

fn doctor() -> Result<(), String> {
    println!("AURIX system check");
    println!("  OS: {}", env::consts::OS);
    println!("  Architecture: {}", env::consts::ARCH);
    println!("  Rust userspace: available");
    println!("  Config parser: available");
    match aurix_vgpu::probe_vulkan() {
        Ok(device) => println!("  Vulkan: available ({}, {})", device.name, device.device_type),
        Err(error) => println!("  Vulkan: unavailable ({error})"),
    }
    println!("  Compositor: nested Smithay backend (GLES); Vulkan presentation integration pending");
    println!("  Status: development bootstrap");
    Ok(())
}

fn vgpu_status() -> Result<(), String> {
    println!("AURIX VGPU");
    println!("  Detected PCI display adapters: {}", aurix_vgpu::discover_adapters().len());
    match aurix_vgpu::probe_vulkan() {
        Ok(device) => {
            println!("  Backend: Vulkan logical device initialized");
            println!("  Device: {}", device.name);
            println!("  Type: {}", device.device_type);
            println!("  Vendor/device: {:#06x}:{:#06x}", device.vendor_id, device.device_id);
            println!("  Vulkan API version: {}", device.api_version);
            println!("  Graphics queue family: {}", device.queue_family_index);
            println!("  Rendering/presentation: not implemented yet");
        }
        Err(error) => {
            println!("  Backend: software fallback");
            println!("  Reason: {error}");
        }
    }
    Ok(())
}

fn show_config() -> Result<(), String> {
    let path = config_path();
    let config = if path.exists() {
        load(&path)?
    } else {
        println!("No config at {}; using defaults.", path.display());
        AurixConfig::default()
    };

    println!("AURIX configuration");
    println!("  theme       = {}", config.desktop.theme);
    println!("  layout      = {}", config.desktop.layout);
    println!("  animations  = {}", config.desktop.animations);
    println!("  workspaces  = {}", config.desktop.workspaces);
    println!("  favorites   = {}", config.launcher.show_favorites);
    Ok(())
}

fn config_path() -> PathBuf {
    if let Some(path) = env::var_os("AURIX_CONFIG") {
        return PathBuf::from(path);
    }
    env::var_os("HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/aurix/aurix.conf")
}

fn print_help() {
    println!("AURIX OS developer tools\n");
    println!("Usage: aurix <command>\n");
    println!("Commands:");
    println!("  version      Show version");
    println!("  doctor       Inspect the development environment");
    println!("  vgpu         Inspect Vulkan device and fallback status");
    println!("  config       Load and display desktop configuration");
    println!("  shell-demo   Render a shell framebuffer preview");
    println!("  help         Show this help");
}
