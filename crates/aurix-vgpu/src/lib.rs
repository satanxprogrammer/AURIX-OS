//! AURIX unified graphics policy, Vulkan device initialization, bounded
//! software rasterizer and resource cache.
//!
//! Vulkan selection is based on successful loader, physical-device, graphics
//! queue and logical-device initialization. Actual frame rendering and display
//! presentation remain future integration work.

use std::{
    collections::HashMap,
    fs,
    hash::{Hash, Hasher},
    path::Path,
};

mod vulkan;
pub use vulkan::{probe_vulkan, VulkanContext, VulkanDeviceInfo};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdapterKind { Intel, Amd, Nvidia, Virtio, Vmware, VirtualBox, Other }

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adapter {
    pub vendor_id: u16,
    pub device_id: u16,
    pub kind: AdapterKind,
    pub sysfs_path: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Renderer { Vulkan, Software }

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphicsPlan {
    pub renderer: Renderer,
    pub render_node: Option<String>,
    pub reason: String,
}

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

pub fn discover_adapters() -> Vec<Adapter> {
    let root = Path::new("/sys/bus/pci/devices");
    let Ok(entries) = fs::read_dir(root) else { return Vec::new() };
    entries.flatten().filter_map(|entry| {
        let path = entry.path();
        let class = fs::read_to_string(path.join("class")).ok()?;
        let class = u32::from_str_radix(class.trim().trim_start_matches("0x"), 16).ok()?;
        if class >> 16 != 0x03 { return None; }
        let vendor = fs::read_to_string(path.join("vendor")).ok()?;
        let device = fs::read_to_string(path.join("device")).ok()?;
        let vendor_id = u16::from_str_radix(vendor.trim().trim_start_matches("0x"), 16).ok()?;
        let device_id = u16::from_str_radix(device.trim().trim_start_matches("0x"), 16).ok()?;
        Some(Adapter { vendor_id, device_id, kind: classify_vendor(vendor_id), sysfs_path: path.display().to_string() })
    }).collect()
}

/// Select Vulkan only after a real logical device can be initialized.
/// A discovered DRM node is reported as metadata, never treated as proof of acceleration.
pub fn select_renderer(dri_root: &Path) -> GraphicsPlan {
    let render_node = fs::read_dir(dri_root).ok().and_then(|entries| {
        entries.flatten().map(|entry| entry.path())
            .filter(|path| path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("renderD")))
            .min().map(|path| path.display().to_string())
    });

    match VulkanContext::new() {
        Ok(context) => GraphicsPlan {
            renderer: Renderer::Vulkan,
            render_node,
            reason: format!("Vulkan logical device initialized: {}", context.info().name),
        },
        Err(error) => GraphicsPlan {
            renderer: Renderer::Software,
            render_node: None,
            reason: format!("Vulkan unavailable; using bounded software rasterizer ({error})"),
        },
    }
}

/// A simple RGBA software surface. Its dimensions are bounded by the caller's memory budget.
#[derive(Clone, Debug)]
pub struct SoftwareSurface {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

impl SoftwareSurface {
    pub fn new(width: u32, height: u32, max_bytes: usize) -> Option<Self> {
        let count = (width as usize).checked_mul(height as usize)?;
        let bytes = count.checked_mul(std::mem::size_of::<u32>())?;
        if width == 0 || height == 0 || bytes > max_bytes { return None; }
        Some(Self { width, height, pixels: vec![0xff00_0000; count] })
    }

    pub fn clear(&mut self, color: u32) { self.pixels.fill(color); }

    pub fn fill_rect(&mut self, x: i32, y: i32, width: u32, height: u32, color: u32) {
        // Compute the far edge before clipping the origin. Clamping a negative
        // origin first would incorrectly extend the rectangle into the surface.
        let x0 = (x as i64).max(0).min(self.width as i64) as u32;
        let y0 = (y as i64).max(0).min(self.height as i64) as u32;
        let x1 = (x as i64 + width as i64).max(0).min(self.width as i64) as u32;
        let y1 = (y as i64 + height as i64).max(0).min(self.height as i64) as u32;
        for row in y0..y1 {
            let start = row as usize * self.width as usize + x0 as usize;
            let end = row as usize * self.width as usize + x1 as usize;
            self.pixels[start..end].fill(color);
        }
    }

    /// Filled triangle using integer edge functions; no floating-point shader emulation.
    pub fn fill_triangle(&mut self, a: (i32, i32), b: (i32, i32), c: (i32, i32), color: u32) {
        let edge = |p: (i32, i32), q: (i32, i32), x: i32, y: i32| {
            (x - p.0) as i64 * (q.1 - p.1) as i64 - (y - p.1) as i64 * (q.0 - p.0) as i64
        };
        let area = edge(a, b, c.0, c.1);
        if area == 0 { return; }
        let min_x = a.0.min(b.0).min(c.0).max(0);
        let min_y = a.1.min(b.1).min(c.1).max(0);
        let max_x = a.0.max(b.0).max(c.0).min(self.width as i32 - 1);
        let max_y = a.1.max(b.1).max(c.1).min(self.height as i32 - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let w0 = edge(a, b, x, y);
                let w1 = edge(b, c, x, y);
                let w2 = edge(c, a, x, y);
                if (w0 >= 0 && w1 >= 0 && w2 >= 0) || (w0 <= 0 && w1 <= 0 && w2 <= 0) {
                    self.pixels[y as usize * self.width as usize + x as usize] = color;
                }
            }
        }
    }
}

/// Byte-budgeted allocation tracker for future GPU buffers/textures.
#[derive(Debug)]
pub struct MemoryBudget {
    limit: usize,
    used: usize,
    allocations: HashMap<u64, usize>,
    next_id: u64,
}

impl MemoryBudget {
    pub fn new(limit_bytes: usize) -> Self {
        Self { limit: limit_bytes, used: 0, allocations: HashMap::new(), next_id: 1 }
    }
    pub fn used(&self) -> usize { self.used }
    pub fn limit(&self) -> usize { self.limit }
    pub fn allocate(&mut self, bytes: usize) -> Option<u64> {
        if bytes == 0 || self.used.checked_add(bytes)? > self.limit { return None; }
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1)?;
        self.allocations.insert(id, bytes);
        self.used += bytes;
        Some(id)
    }
    pub fn release(&mut self, id: u64) -> bool {
        if let Some(bytes) = self.allocations.remove(&id) {
            self.used -= bytes;
            true
        } else { false }
    }
}

/// Small bounded shader-source cache. This stores source, not compiled GPU programs.
pub struct ShaderCache {
    max_entries: usize,
    entries: HashMap<u64, String>,
    order: Vec<u64>,
}

impl ShaderCache {
    pub fn new(max_entries: usize) -> Self {
        Self { max_entries, entries: HashMap::new(), order: Vec::new() }
    }
    pub fn insert(&mut self, source: &str) -> Option<u64> {
        if self.max_entries == 0 { return None; }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        source.hash(&mut hasher);
        let key = hasher.finish();
        if self.entries.contains_key(&key) { return Some(key); }
        while self.entries.len() >= self.max_entries {
            if self.order.is_empty() { break; }
            let oldest = self.order.remove(0);
            self.entries.remove(&oldest);
        }
        self.entries.insert(key, source.to_owned());
        self.order.push(key);
        Some(key)
    }
    pub fn get(&self, key: u64) -> Option<&str> { self.entries.get(&key).map(String::as_str) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn recognizes_gpu_vendors() {
        assert_eq!(classify_vendor(0x8086), AdapterKind::Intel);
        assert_eq!(classify_vendor(0x10DE), AdapterKind::Nvidia);
        assert_eq!(classify_vendor(0x1AF4), AdapterKind::Virtio);
        assert_eq!(classify_vendor(0x15AD), AdapterKind::Vmware);
        assert_eq!(classify_vendor(0x80EE), AdapterKind::VirtualBox);
    }
    #[test] fn software_surface_respects_budget_and_clips() {
        assert!(SoftwareSurface::new(10, 10, 399).is_none());
        let mut surface = SoftwareSurface::new(10, 10, 400).unwrap();
        surface.fill_rect(-2, -2, 4, 4, 0xff12_3456);
        // The rectangle spans x/y -2..2, so clipping must paint only
        // the top-left 2x2 area rather than expanding it from the origin.
        assert_eq!(surface.pixels[0], 0xff12_3456);
        assert_eq!(surface.pixels[1], 0xff12_3456);
        assert_eq!(surface.pixels[2], 0xff00_0000);
        assert_eq!(surface.pixels[3], 0xff00_0000);
        assert_eq!(surface.pixels[2 * 10], 0xff00_0000);
    }
    #[test] fn triangle_rasterizes_inside_bounds() {
        let mut surface = SoftwareSurface::new(8, 8, 256).unwrap();
        surface.fill_triangle((1, 1), (6, 1), (1, 6), 0xffff_ffff);
        assert_eq!(surface.pixels[1 * 8 + 1], 0xffff_ffff);
    }
    #[test] fn memory_budget_tracks_release() {
        let mut budget = MemoryBudget::new(16);
        let id = budget.allocate(12).unwrap();
        assert!(budget.allocate(8).is_none());
        assert!(budget.release(id));
        assert_eq!(budget.used(), 0);
    }
    #[test] fn shader_cache_is_bounded_and_deduplicates() {
        let mut cache = ShaderCache::new(1);
        let first = cache.insert("void main() {}").unwrap();
        assert_eq!(cache.insert("void main() {}"), Some(first));
        cache.insert("another shader");
        assert!(cache.get(first).is_none());
    }
}
