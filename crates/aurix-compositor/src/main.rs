use std::env;

#[cfg(feature = "smithay-winit")]
fn run_nested() -> Result<(), Box<dyn std::error::Error>> {
    aurix_compositor::runtime::run()
}

#[cfg(not(feature = "smithay-winit"))]
fn run_nested() -> Result<(), Box<dyn std::error::Error>> {
    Err("nested Winit backend is not enabled; rebuild with --features smithay-winit".into())
}

#[cfg(feature = "smithay-drm")]
fn run_drm_probe() -> Result<(), Box<dyn std::error::Error>> {
    aurix_compositor::drm_probe::run()
}

#[cfg(not(feature = "smithay-drm"))]
fn run_drm_probe() -> Result<(), Box<dyn std::error::Error>> {
    Err("DRM session support is not enabled; rebuild with --features smithay-drm".into())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().nth(1).as_deref() {
        Some("--probe-drm") => run_drm_probe(),
        Some("--help") | Some("-h") => {
            println!("AURIX compositor");
            println!("  --probe-drm   initialize Smithay DRM devices and enumerate connected outputs");
            println!("  (no argument) start the nested Winit compositor");
            Ok(())
        }
        Some(other) => Err(format!("unknown argument: {other}; try --help").into()),
        None => run_nested(),
    }
}
