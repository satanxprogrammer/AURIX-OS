#![allow(unsafe_code)]

//! Runtime-loaded Vulkan device discovery and logical-device initialization.
//!
//! This module deliberately does not claim to render frames yet. It proves that
//! the Vulkan loader, physical device, graphics queue and logical device work.

use ash::{vk, Entry};
use std::ffi::CString;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VulkanDeviceInfo {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub device_type: String,
    pub api_version: u32,
    pub queue_family_index: u32,
}

/// Owns a live Vulkan instance and logical device. Fields are private so callers
/// cannot accidentally destroy resources out of order.
pub struct VulkanContext {
    _entry: Entry,
    instance: ash::Instance,
    device: ash::Device,
    _queue: vk::Queue,
    info: VulkanDeviceInfo,
}

impl VulkanContext {
    pub fn new() -> Result<Self, String> {
        // ash loads the system Vulkan loader at runtime; build hosts do not need
        // Vulkan headers or a link-time Vulkan SDK.
        let entry = unsafe { Entry::load() }
            .map_err(|error| format!("Vulkan loader unavailable: {error}"))?;

        let app_name = CString::new("AURIX OS").expect("static app name has no NUL");
        let engine_name = CString::new("AURIX VGPU").expect("static engine name has no NUL");
        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_name)
            .engine_name(&engine_name)
            .api_version(vk::API_VERSION_1_0);
        let instance_info = vk::InstanceCreateInfo::default().application_info(&app_info);

        let instance = unsafe { entry.create_instance(&instance_info, None) }
            .map_err(|error| format!("Vulkan instance creation failed: {error:?}"))?;

        let physical_devices = match unsafe { instance.enumerate_physical_devices() } {
            Ok(devices) => devices,
            Err(error) => {
                unsafe { instance.destroy_instance(None) };
                return Err(format!("Vulkan physical-device enumeration failed: {error:?}"));
            }
        };

        let mut candidates = Vec::new();
        for physical_device in physical_devices {
            let properties = unsafe { instance.get_physical_device_properties(physical_device) };
            let queue_families =
                unsafe { instance.get_physical_device_queue_family_properties(physical_device) };
            if let Some((queue_index, _)) = queue_families
                .iter()
                .enumerate()
                .find(|(_, family)| family.queue_count > 0 && family.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            {
                let score = match properties.device_type {
                    vk::PhysicalDeviceType::DISCRETE_GPU => 5,
                    vk::PhysicalDeviceType::INTEGRATED_GPU => 4,
                    vk::PhysicalDeviceType::VIRTUAL_GPU => 3,
                    vk::PhysicalDeviceType::OTHER => 2,
                    vk::PhysicalDeviceType::CPU => 1,
                    _ => 0,
                };
                candidates.push((score, physical_device, queue_index as u32, properties));
            }
        }

        candidates.sort_by(|left, right| right.0.cmp(&left.0));
        let Some((_, physical_device, queue_family_index, properties)) = candidates.into_iter().next() else {
            unsafe { instance.destroy_instance(None) };
            return Err("No Vulkan physical device with a graphics queue was found".into());
        };

        let priorities = [1.0_f32];
        let queue_info = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family_index)
            .queue_priorities(&priorities)];
        let device_info = vk::DeviceCreateInfo::default().queue_create_infos(&queue_info);
        let device = match unsafe { instance.create_device(physical_device, &device_info, None) } {
            Ok(device) => device,
            Err(error) => {
                unsafe { instance.destroy_instance(None) };
                return Err(format!("Vulkan logical-device creation failed: {error:?}"));
            }
        };
        let queue = unsafe { device.get_device_queue(queue_family_index, 0) };
        let name = unsafe { std::ffi::CStr::from_ptr(properties.device_name.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        let device_type = match properties.device_type {
            vk::PhysicalDeviceType::DISCRETE_GPU => "discrete",
            vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated",
            vk::PhysicalDeviceType::VIRTUAL_GPU => "virtual",
            vk::PhysicalDeviceType::CPU => "cpu",
            _ => "other",
        }.to_owned();

        Ok(Self {
            _entry: entry,
            instance,
            device,
            _queue: queue,
            info: VulkanDeviceInfo {
                name,
                vendor_id: properties.vendor_id,
                device_id: properties.device_id,
                device_type,
                api_version: properties.api_version,
                queue_family_index,
            },
        })
    }

    pub fn info(&self) -> &VulkanDeviceInfo {
        &self.info
    }
}

impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}

/// Probe the system Vulkan stack and return the selected device information.
pub fn probe_vulkan() -> Result<VulkanDeviceInfo, String> {
    VulkanContext::new().map(|context| context.info().clone())
}
