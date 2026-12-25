#[cfg(feature = "gui")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::num::NonZeroU32;
    use std::sync::Arc;
    use winit::{
        event::{Event, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        window::Window,
    };

    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        event_loop.create_window(
            Window::default_attributes()
                .with_title("AuriShell")
                .with_inner_size(winit::dpi::LogicalSize::new(960.0, 600.0)),
        )?,
    );
    let context = softbuffer::Context::new(window.clone())?;
    let mut surface = softbuffer::Surface::new(&context, window.clone())?;
    window.request_redraw();

    event_loop.run(move |event, target| {
        target.set_control_flow(ControlFlow::Wait);
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => target.exit(),
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                if let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    if surface.resize(width, height).is_ok() {
                        window.request_redraw();
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                let size = window.inner_size();
                if let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    if surface.resize(width, height).is_ok() {
                        window.request_redraw();
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                let size = window.inner_size();
                let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                else {
                    return;
                };
                if surface.resize(width, height).is_err() {
                    return;
                }
                if let Ok(mut buffer) = surface.buffer_mut() {
                    aurix_shell::render_frame(width.get(), height.get(), &mut buffer);
                    let _ = buffer.present();
                }
            }
            _ => {}
        }
    })?;
    Ok(())
}

#[cfg(not(feature = "gui"))]
fn main() {
    println!("AuriShell GUI prototype is feature-gated.");
    println!("Run: cargo run -p aurix-shell --features gui");
}
