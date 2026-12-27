#[cfg(target_os = "linux")]
use std::collections::HashMap;

use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
#[cfg(target_os = "linux")]
use nvml_wrapper::enums::device::UsedGpuMemory;
use peekoro_core::vitals::{Gpu, GpuKind};

pub struct Nvidia(Nvml);

impl Nvidia {
    pub fn open() -> Option<Self> {
        let nvml = Nvml::init().ok()?;
        nvml.device_by_index(0).ok()?;
        Some(Self(nvml))
    }

    pub fn read(&self) -> Option<Gpu> {
        let device = self.0.device_by_index(0).ok()?;
        Some(Gpu::Awake {
            load: device.utilization_rates().ok().map(|u| u.gpu as f32),
            temp: device
                .temperature(TemperatureSensor::Gpu)
                .ok()
                .map(|t| t as f32),
            kind: Some(GpuKind::Discrete),
        })
    }

    /// Bytes of the card's memory by process.
    #[cfg(target_os = "linux")]
    pub fn users(&self) -> Option<Vec<(u32, u64)>> {
        let device = self.0.device_by_index(0).ok()?;
        let drawing = device.running_graphics_processes().ok()?;
        let computing = device.running_compute_processes().ok()?;
        let mut users = HashMap::new();
        for process in drawing.into_iter().chain(computing) {
            if let UsedGpuMemory::Used(bytes) = process.used_gpu_memory {
                // One that does both is in both lists, each time with everything it has
                let known: &mut u64 = users.entry(process.pid).or_default();
                *known = bytes.max(*known);
            }
        }
        Some(users.into_iter().collect())
    }
}
