//! AURIX compositor bootstrap.
//!
//! The compositor is intentionally split into a platform-independent core
//! and optional Smithay backend features. The first milestone establishes
//! the dependency boundary; the actual Wayland event loop and rendering
//! pipeline are still under development.

/// Backend selected for local development.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Nested window useful for development and virtual machines.
    Winit,
    /// Direct display output through DRM/KMS (planned).
    Drm,
}

/// Current implementation status of the compositor bootstrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeStatus {
    pub smithay_version: &'static str,
    pub winit_feature_enabled: bool,
    pub wayland_runtime_ready: bool,
}

/// Report the compile-time backend configuration without claiming that a
/// display server has been started.
pub const fn runtime_status() -> RuntimeStatus {
    RuntimeStatus {
        smithay_version: "0.7.1",
        winit_feature_enabled: cfg!(feature = "smithay-winit"),
        wayland_runtime_ready: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_is_not_misreported_as_ready() {
        let status = runtime_status();
        assert_eq!(status.smithay_version, "0.7.1");
        assert!(!status.wayland_runtime_ready);
    }
}
