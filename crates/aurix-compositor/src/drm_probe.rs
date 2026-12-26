//! Hardware-session bring-up for the future direct DRM/KMS compositor.
//!
//! This module acquires the active seat through libseat and opens DRM primary
//! nodes through that session. It is a diagnostic/bring-up stage: it does not
//! modeset, create GBM buffers, or present frames.

use std::{error::Error, os::fd::AsRawFd};

use smithay::{
    backend::{
        session::{libseat::LibSeatSession, Session},
        udev::UdevBackend,
    },
    reexports::rustix::fs::OFlags,
};

/// Acquire the active seat and verify that its DRM primary nodes can be opened.
pub fn run() -> Result<(), Box<dyn Error>> {
    let (mut session, _notifier) = LibSeatSession::new()?;
    let seat = session.seat();

    println!("[AURIX] Direct graphics session probe");
    println!("[AURIX] Seat: {seat}");
    let active = session.is_active();
    println!("[AURIX] Session active: {active}");

    // Containers such as Codespaces can enumerate host DRM nodes while having
    // no active logind/libseat session. Do not attempt to open devices from an
    // inactive session: report the environment limitation as a successful
    // diagnostic result rather than a misleading permission failure.
    if !active {
        println!("[AURIX] No active graphics session is available to this process.");
        println!("[AURIX] DRM device access cannot be tested in this environment.");
        println!("[AURIX] Run this probe from an active local graphical session or a VM with a seat.");
        return Ok(());
    }

    let udev = UdevBackend::new(&seat)?;
    let devices = udev.device_list().map(|(_, path)| path.to_path_buf()).collect::<Vec<_>>();

    if devices.is_empty() {
        println!("[AURIX] No DRM primary nodes were discovered for this seat.");
        println!("[AURIX] Check the kernel DRM driver, udev, and device permissions.");
        return Ok(());
    }

    println!("[AURIX] Discovered {} DRM primary node(s).", devices.len());
    let mut opened = Vec::new();

    for path in devices {
        match session.open(&path, OFlags::RDWR | OFlags::CLOEXEC) {
            Ok(fd) => {
                println!(
                    "[AURIX] Session acquired {} (fd {}).",
                    path.display(),
                    fd.as_raw_fd()
                );
                opened.push(fd);
            }
            Err(error) => {
                eprintln!("[AURIX] Cannot acquire {} through libseat: {error}", path.display());
            }
        }
    }

    if opened.is_empty() {
        return Err("DRM nodes were found, but the active seat could not grant access".into());
    }

    println!(
        "[AURIX] Successfully acquired {} DRM device(s) through the active seat.",
        opened.len()
    );
    println!("[AURIX] Probe complete; KMS modesetting and frame presentation are not implemented yet.");

    // Keep device descriptors alive until the probe has completed.
    drop(opened);
    Ok(())
}
