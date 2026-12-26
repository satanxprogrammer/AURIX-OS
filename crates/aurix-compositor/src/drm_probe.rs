//! Direct DRM device initialization and connector discovery.
//!
//! This is the first hardware-backed output milestone. It opens DRM primary
//! nodes through the active libseat session, initializes Smithay's DrmDevice,
//! initializes GBM and EGL/GLES, allocates a scanout buffer, and registers it
//! as a DRM framebuffer without changing display configuration. It does not
//! render into that buffer, attach it to a CRTC, or present frames.

use std::error::Error;

use smithay::{
    backend::{
        allocator::{gbm::{GbmAllocator, GbmBufferFlags, GbmDevice}, Allocator, Buffer as AllocatedBuffer, Fourcc, Modifier},
        egl::{EGLContext, EGLDisplay},
        renderer::gles::GlesRenderer,
        drm::{gbm::framebuffer_from_bo, DrmDevice, DrmDeviceFd},
        session::{libseat::LibSeatSession, Session},
        udev::UdevBackend,
    },
    reexports::{
        drm::control::{connector, Device as ControlDevice},
        rustix::fs::OFlags,
    },
    utils::DeviceFd,
};

/// Initialize Smithay DRM devices and report their connected outputs.
///
/// Smithay exposes EGL display and GLES renderer constructors as unsafe APIs.
/// Keep the exception scoped to this probe rather than weakening the workspace
/// policy. The EGL display is created only through Smithay in this process,
/// and the newly-created EGL context is initialized and handed to the renderer
/// synchronously on this thread.
#[allow(unsafe_code)]
pub fn run() -> Result<(), Box<dyn Error>> {
    let (mut session, _notifier) = LibSeatSession::new()?;
    let seat = session.seat();

    println!("[AURIX] Smithay DRM/KMS device initialization");
    println!("[AURIX] Seat: {seat}");
    let active = session.is_active();
    println!("[AURIX] Session active: {active}");

    // Containers such as Codespaces can enumerate host DRM nodes while having
    // no active logind/libseat session. Never attempt device access in that case.
    if !active {
        println!("[AURIX] No active graphics session is available to this process.");
        println!("[AURIX] DRM initialization and connector discovery cannot run here.");
        println!("[AURIX] Use a local graphical session or a VM with an assigned DRM device.");
        return Ok(());
    }

    let udev = UdevBackend::new(&seat)?;
    let devices = udev
        .device_list()
        .map(|(_, path)| path.to_path_buf())
        .collect::<Vec<_>>();

    if devices.is_empty() {
        println!("[AURIX] No DRM primary nodes were discovered for this seat.");
        return Ok(());
    }

    println!("[AURIX] Discovered {} DRM primary node(s).", devices.len());
    let mut initialized = 0usize;
    let mut connected_outputs = 0usize;

    for path in devices {
        println!("[AURIX] Opening {}", path.display());
        let fd = match session.open(
            &path,
            OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
        ) {
            Ok(fd) => fd,
            Err(error) => {
                eprintln!("[AURIX] Cannot acquire {} through libseat: {error}", path.display());
                continue;
            }
        };

        let device_fd = DrmDeviceFd::new(DeviceFd::from(fd));
        // GBM shares the same seat-authorized DRM file descriptor. Do not open
        // the node independently, which could bypass the active session policy.
        let gbm = match GbmDevice::new(device_fd.clone()) {
            Ok(device) => device,
            Err(error) => {
                eprintln!("[AURIX] GBM initialization failed for {}: {error}", path.display());
                continue;
            }
        };
        println!("[AURIX] Initialized GBM device for {}.", path.display());

        // Create a headless EGL display on the GBM platform, then initialize
        // an OpenGL ES renderer. This validates the render stack without
        // changing a connector mode or presenting to a physical output.
        // SAFETY: This process creates EGL displays only through Smithay, so
        // Smithay's internal display tracking cannot be invalidated by a
        // separate eglGetPlatformDisplay/eglTerminate caller.
        let egl_display = match unsafe { EGLDisplay::new(gbm.clone()) } {
            Ok(display) => display,
            Err(error) => {
                eprintln!("[AURIX] EGL display initialization failed for {}: {error}", path.display());
                continue;
            }
        };
        println!("[AURIX] Initialized EGL display for {}.", path.display());

        let egl_context = match EGLContext::new(&egl_display) {
            Ok(context) => context,
            Err(error) => {
                eprintln!("[AURIX] EGL context creation failed for {}: {error}", path.display());
                continue;
            }
        };
        println!("[AURIX] Created EGL context.");

        // SAFETY: The EGL context was just created above and has not been
        // made current or shared with another thread.
        let _gles_renderer = match unsafe { GlesRenderer::new(egl_context) } {
            Ok(renderer) => renderer,
            Err(error) => {
                eprintln!("[AURIX] GLES renderer initialization failed for {}: {error}", path.display());
                continue;
            }
        };
        println!("[AURIX] Initialized Smithay GLES renderer.");

        // Keep existing connector state intact while inspecting a running seat.
        let (drm, _drm_notifier) = match DrmDevice::new(device_fd.clone(), false) {
            Ok(device) => device,
            Err(error) => {
                eprintln!("[AURIX] Smithay could not initialize {}: {error}", path.display());
                continue;
            }
        };

        let mut allocator = GbmAllocator::new(
            gbm,
            GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT,
        );
        // Allocate a small validation buffer, then register it as a DRM
        // framebuffer. This validates the GBM-to-KMS framebuffer path, but
        // deliberately does not attach it to a CRTC or present it.
        let allocation = allocator.create_buffer(
            64,
            64,
            Fourcc::Argb8888,
            &[Modifier::Invalid],
        );
        let (_test_buffer, _test_framebuffer) = match allocation {
            Ok(buffer) => {
                let size = buffer.size();
                println!(
                    "[AURIX] GBM scanout/render allocation succeeded: {}x{}.",
                    size.w, size.h
                );
                match framebuffer_from_bo(&device_fd, &buffer, false) {
                    Ok(framebuffer) => {
                        println!("[AURIX] Registered GBM buffer as a DRM framebuffer.");
                        (Some(buffer), Some(framebuffer))
                    }
                    Err(error) => {
                        eprintln!("[AURIX] DRM framebuffer registration failed: {error}");
                        (Some(buffer), None)
                    }
                }
            }
            Err(error) => {
                eprintln!("[AURIX] GBM test-buffer allocation failed: {error}");
                (None, None)
            }
        };

        initialized += 1;
        println!(
            "[AURIX] Initialized {} (atomic modesetting: {}).",
            path.display(),
            drm.is_atomic()
        );
        println!("[AURIX] Available CRTCs: {}", drm.crtcs().len());

        let resources = match drm.resource_handles() {
            Ok(resources) => resources,
            Err(error) => {
                eprintln!("[AURIX] Could not read DRM resources: {error}");
                continue;
            }
        };

        for handle in resources.connectors() {
            let info = match drm.get_connector(*handle, false) {
                Ok(info) => info,
                Err(error) => {
                    eprintln!("[AURIX] Could not inspect connector {handle:?}: {error}");
                    continue;
                }
            };

            println!(
                "[AURIX] Connector {:?}-{}: {:?}",
                info.interface(),
                info.interface_id(),
                info.state()
            );

            if info.state() != connector::State::Connected {
                continue;
            }

            connected_outputs += 1;
            if info.modes().is_empty() {
                println!("[AURIX]   Connected, but no display modes were reported.");
                continue;
            }

            for (index, mode) in info.modes().iter().enumerate() {
                let (width, height) = mode.size();
                println!("[AURIX]   Mode {index}: {width}x{height}");
            }
        }
    }

    println!("[AURIX] Initialized DRM devices: {initialized}");
    println!("[AURIX] Connected display outputs: {connected_outputs}");
    println!("[AURIX] Connector discovery complete.");
    println!("[AURIX] No modes were changed and no frames were presented.");
    Ok(())
}
