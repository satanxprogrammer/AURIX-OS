#[cfg(feature = "smithay-winit")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    aurix_compositor::runtime::run()
}

#[cfg(not(feature = "smithay-winit"))]
fn main() {
    eprintln!("AURIX compositor: nested backend is not enabled.");
    eprintln!("Run with: cargo run -p aurix-compositor --features smithay-winit");
}
