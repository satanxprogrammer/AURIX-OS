//! Shared native UI framework boundary for AURIX first-party applications.
//!
//! Slint is opt-in so the console-first boot image and lightweight CLI builds
//! do not pull a desktop windowing stack into their dependency graph.

#[cfg(feature = "slint-ui")]
slint::slint! {
    export component AurixFrameworkDemo inherits Window {
        title: "AURIX";
        width: 720px;
        height: 480px;
        background: #111923;

        VerticalLayout {
            alignment: center;
            spacing: 12px;

            Text {
                text: "AURIX OS";
                color: #f2f6fc;
                font-size:  thirty := 30px;
                horizontal-alignment: center;
            }

            Text {
                text: "Native Rust desktop";
                color: #9aacc2;
                horizontal-alignment: center;
            }
        }
    }
}

/// Launch the framework smoke-test window.
///
/// This is deliberately separate from AuriShell and is not started by the
/// boot image until the graphical session and its runtime dependencies exist.
#[cfg(feature = "slint-ui")]
pub fn run_framework_demo() -> Result<(), slint::PlatformError> {
    AurixFrameworkDemo::new()?.run()
}

/// Reports whether this build includes the optional Slint frontend.
pub const fn slint_enabled() -> bool {
    cfg!(feature = "slint-ui")
}
