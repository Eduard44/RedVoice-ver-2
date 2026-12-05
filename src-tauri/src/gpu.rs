//! Finds out whether the PC has a graphics card RedVoice can use through Vulkan.
//! The Vulkan loader (vulkan-1.dll) comes with the graphics driver, so nothing
//! extra is installed. If it is missing or broken, RedVoice uses the processor.

use ash::vk;
use serde::Serialize;
use std::ffi::CStr;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GpuDevice {
    pub name: String,
    pub vendor: String,
    pub kind: String,
    /// Dedicated video memory in megabytes.
    pub vram_mb: u64,
    pub vulkan_version: String,
    pub driver_version: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GpuReport {
    /// "gpu" when a usable card was found, otherwise "cpu".
    pub mode: String,
    /// The card RedVoice will use, if any.
    pub chosen: Option<GpuDevice>,
    /// Every Vulkan device that was found.
    pub devices: Vec<GpuDevice>,
    /// Plain-language reason when the processor is used. Key into the UI strings.
    pub reason: Option<String>,
    /// Extra technical detail for the log.
    pub detail: Option<String>,
    pub cpu_name: String,
}

/// Minimum video memory for the speech models (about 1–2.5 GB plus working space).
const MIN_VRAM_MB: u64 = 3 * 1024;

pub fn check() -> GpuReport {
    let cpu_name = cpu_name();
    // A broken driver can panic inside the loader. Never let that close the app.
    let result = std::panic::catch_unwind(probe_devices);
    let (devices, detail) = match result {
        Ok(Ok(d)) => (d, None),
        Ok(Err(e)) => (Vec::new(), Some(e)),
        Err(_) => (Vec::new(), Some("Vulkan check crashed".to_string())),
    };
    let chosen = pick_best(&devices);
    let reason = if detail.is_some() {
        Some("noVulkan".to_string())
    } else if devices.is_empty() {
        Some("noDevices".to_string())
    } else if chosen.is_none() {
        Some("noGoodDevice".to_string())
    } else {
        None
    };
    GpuReport {
        mode: if chosen.is_some() { "gpu" } else { "cpu" }.to_string(),
        chosen,
        devices,
        reason,
        detail,
        cpu_name,
    }
}

/// Prefer a dedicated card with enough memory; AMD first, then the most memory.
fn pick_best(devices: &[GpuDevice]) -> Option<GpuDevice> {
    devices
        .iter()
        .filter(|d| d.kind == "dedicated" && d.vram_mb >= MIN_VRAM_MB)
        .max_by_key(|d| (d.vendor == "AMD", d.vram_mb))
        .cloned()
}

fn probe_devices() -> Result<Vec<GpuDevice>, String> {
    // SAFETY: loads the system Vulkan loader; failure is reported as an error.
    let entry = unsafe { ash::Entry::load() }.map_err(|e| format!("Vulkan loader not found: {e}"))?;
    let app_info = vk::ApplicationInfo::default()
        .application_name(c"RedVoice")
        .api_version(vk::make_api_version(0, 1, 1, 0));
    let create_info = vk::InstanceCreateInfo::default().application_info(&app_info);
    // SAFETY: valid create info with no layers or extensions.
    let instance = unsafe { entry.create_instance(&create_info, None) }
        .map_err(|e| format!("Vulkan instance failed: {e}"))?;

    let mut out = Vec::new();
    // SAFETY: instance is valid until destroyed below.
    let physical = unsafe { instance.enumerate_physical_devices() };
    match physical {
        Ok(list) => {
            for pd in list {
                // SAFETY: pd comes from this instance.
                let props = unsafe { instance.get_physical_device_properties(pd) };
                let mem = unsafe { instance.get_physical_device_memory_properties(pd) };
                out.push(describe(&props, &mem));
            }
        }
        Err(e) => {
            unsafe { instance.destroy_instance(None) };
            return Err(format!("Could not list Vulkan devices: {e}"));
        }
    }
    // SAFETY: nothing else uses the instance.
    unsafe { instance.destroy_instance(None) };
    Ok(out)
}

fn describe(props: &vk::PhysicalDeviceProperties, mem: &vk::PhysicalDeviceMemoryProperties) -> GpuDevice {
    let name = unsafe { CStr::from_ptr(props.device_name.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    let vendor = match props.vendor_id {
        0x1002 | 0x1022 => "AMD",
        0x10DE => "NVIDIA",
        0x8086 => "Intel",
        0x10005 => "Software",
        _ => "Other",
    }
    .to_string();
    let kind = match props.device_type {
        vk::PhysicalDeviceType::DISCRETE_GPU => "dedicated",
        vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated",
        vk::PhysicalDeviceType::CPU => "software",
        vk::PhysicalDeviceType::VIRTUAL_GPU => "virtual",
        _ => "other",
    }
    .to_string();
    let heaps = &mem.memory_heaps[..mem.memory_heap_count as usize];
    let vram_bytes: u64 = heaps
        .iter()
        .filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
        .map(|h| h.size)
        .max()
        .unwrap_or(0);
    let v = props.api_version;
    GpuDevice {
        name,
        vendor,
        kind,
        vram_mb: vram_bytes / (1024 * 1024),
        vulkan_version: format!(
            "{}.{}.{}",
            vk::api_version_major(v),
            vk::api_version_minor(v),
            vk::api_version_patch(v)
        ),
        driver_version: format!("{:#x}", props.driver_version),
    }
}

#[cfg(target_arch = "x86_64")]
fn cpu_name() -> String {
    raw_cpuid::CpuId::new()
        .get_processor_brand_string()
        .map(|b| b.as_str().trim().to_string())
        .unwrap_or_else(|| "Processor".to_string())
}

#[cfg(not(target_arch = "x86_64"))]
fn cpu_name() -> String {
    "Processor".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(name: &str, vendor: &str, kind: &str, vram_mb: u64) -> GpuDevice {
        GpuDevice {
            name: name.into(),
            vendor: vendor.into(),
            kind: kind.into(),
            vram_mb,
            vulkan_version: "1.3.0".into(),
            driver_version: "0x0".into(),
        }
    }

    #[test]
    fn prefers_dedicated_amd() {
        let list = vec![
            dev("AMD Radeon(TM) Graphics", "AMD", "integrated", 512),
            dev("AMD Radeon RX 9070 XT", "AMD", "dedicated", 16304),
        ];
        assert_eq!(pick_best(&list).unwrap().name, "AMD Radeon RX 9070 XT");
    }

    #[test]
    fn integrated_only_means_processor() {
        let list = vec![dev("AMD Radeon(TM) Graphics", "AMD", "integrated", 512)];
        assert!(pick_best(&list).is_none());
    }

    /// Must never crash, even on a machine without Vulkan.
    #[test]
    fn check_runs_anywhere() {
        let r = check();
        assert!(r.mode == "gpu" || r.mode == "cpu");
        assert_eq!(r.mode == "cpu", r.reason.is_some());
        assert!(!r.cpu_name.is_empty());
    }

    #[test]
    fn small_cards_are_skipped() {
        let list = vec![dev("Old card", "NVIDIA", "dedicated", 2048)];
        assert!(pick_best(&list).is_none());
    }
}
