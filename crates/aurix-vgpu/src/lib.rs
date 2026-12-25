//! Unified GPU discovery and conservative renderer selection.
//!
//! This crate currently detects adapters and chooses a backend policy. It does
//! not yet create OpenGL/Vulkan devices or implement a production rasterizer.

use std::{fs, path::Path};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdapterKind {
    Intel,
    Amd,
    Nvidia,
    Virtio,
    Vmware,
    VirtualBox,
    Other,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adapter {
    pub vendor_id: u16,
    pub device_id: u16,
    pub kind: AdapterKind,
    pub sysfs_path: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Renderer {
    Hardware,
    Software,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphicsPlan {
    pub renderer: Renderer,
    pub render_node: Option<String>,
    pub reason: &'static str,
}

/// Identify a PCI adapter using its vendor ID.
pub fn classify_vendor(vendor_id: u16) -> AdapterKind {
    match vendor_id {
        0x8086 => AdapterKind::Intel,
        0x1002 | 0x1022 => AdapterKind::Amd,
        0x10DE => AdapterKind::Nvidia,
        0x1AF4 => AdapterKind::Virtio,
        0x15AD => AdapterKind::Vmware,
        0x80EE => AdapterKind::VirtualBox,
        _ => AdapterKind::Other,
    }
}

/// Enumerate PCI display-class devices exposed by Linux sysfs.
pub fn discover_adapters() -> Vec<Adapter> {
    let root = Path::new("/sys/bus/pci/devices");
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };

    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let class = fs::read_to_string(path.join("class")).ok()?;
            let class = u32::from_str_radix(class.trim().trim_start_matches("0x"), 16).ok()?;
            if class >> 16 != 0x03 {
                return None;
            }

            let vendor = fs::read_to_string(path.join("vendor")).ok()?;
            let device = fs::read_to_string(path.join("device")).ok()?;
            let vendor_id =
                u16::from_str_radix(vendor.trim().trim_start_matches("0x"), 16).ok()?;
            let device_id =
                u16::from_str_radix(device.trim().trim_start_matches("0x"), 16).ok()?;

            Some(Adapter {
                vendor_id,
                device_id,
                kind: classify_vendor(vendor_id),
                sysfs_path: path.display().to_string(),
            })
        })
        .collect()
}

/// Select a hardware render node when Linux exposes one; otherwise use software.
pub fn select_renderer(dri_root: &Path) -> GraphicsPlan {
    let render_node = fs::read_dir(dri_root).ok().and_then(|entries| {
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("renderD"))
            })
            .min()
            .map(|path| path.display().to_string())
    });

    match render_node {
        Some(node) => GraphicsPlan {
            renderer: Renderer::Hardware,
            render_node: Some(node),
            reason: "Linux DRM render node detected; backend initialization is still required",
        },
        None => GraphicsPlan {
            renderer: Renderer::Software,
            render_node: None,
            reason: "No DRM render node detected; use the low-memory software fallback",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_common_gpu_vendors() {
        assert_eq!(classify_vendor(0x8086), AdapterKind::Intel);
        assert_eq!(classify_vendor(0x10DE), AdapterKind::Nvidia);
        assert_eq!(classify_vendor(0x1AF4), AdapterKind::Virtio);
        assert_eq!(classify_vendor(0x15AD), AdapterKind::Vmware);
        assert_eq!(classify_vendor(0x80EE), AdapterKind::VirtualBox);
    }

    #[test]
    fn unknown_vendor_is_preserved_as_other() {
        assert_eq!(classify_vendor(0x1234), AdapterKind::Other);
    }
}
