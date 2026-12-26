//! AURIX's first nested Wayland compositor.
//!
//! The Winit backend runs inside an existing desktop session, making it the
//! safer development target before direct DRM/KMS support is attempted.

#[cfg(feature = "smithay-winit")]
pub mod runtime;

#[cfg(feature = "smithay-drm")]
pub mod drm_probe;

/// Backend selected for local development.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Nested window useful for development and virtual machines.
    Winit,
    /// Direct DRM device initialization and output discovery; rendering is not implemented yet.
    Drm,
}

/// Compile-time status of the compositor implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeStatus {
    pub smithay_version: &'static str,
    pub winit_feature_enabled: bool,
    pub wayland_runtime_ready: bool,
    pub drm_session_feature_enabled: bool,
}

/// Report the selected build configuration.
pub const fn runtime_status() -> RuntimeStatus {
    RuntimeStatus {
        smithay_version: "0.7.1",
        winit_feature_enabled: cfg!(feature = "smithay-winit"),
        wayland_runtime_ready: cfg!(feature = "smithay-winit"),
        drm_session_feature_enabled: cfg!(feature = "smithay-drm"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_build_does_not_claim_to_start_a_display_server() {
        let status = runtime_status();
        assert_eq!(status.smithay_version, "0.7.1");
        assert!(!status.winit_feature_enabled);
        assert!(!status.wayland_runtime_ready);
    }

    #[cfg(feature = "smithay-winit")]
    #[test]
    fn nested_backend_is_enabled_when_requested() {
        assert!(runtime_status().winit_feature_enabled);
    }
}
