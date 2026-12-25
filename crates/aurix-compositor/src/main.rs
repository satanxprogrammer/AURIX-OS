use aurix_compositor::runtime_status;

fn main() {
    let status = runtime_status();
    println!("AURIX compositor bootstrap");
    println!("  Smithay: {}", status.smithay_version);
    println!(
        "  Nested Winit backend dependency: {}",
        if status.winit_feature_enabled { "enabled" } else { "not enabled" }
    );

    if status.wayland_runtime_ready {
        println!("  Wayland runtime: ready");
    } else {
        println!("  Wayland runtime: not implemented yet");
        println!("  This binary is a development scaffold, not a running compositor.");
    }
}
