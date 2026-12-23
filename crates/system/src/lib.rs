//! Reads the computer's state. Create a [`Sampler`] only while someone is looking: it keeps the
//! graphics card awake.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", windows))]
mod nvidia;

use peekoro_core::vitals::Vitals;
use sysinfo::{MemoryRefreshKind, System};

pub struct Sampler {
    system: Option<System>,
    #[cfg(any(target_os = "linux", windows))]
    nvidia: Option<nvidia::Nvidia>,
}

impl Default for Sampler {
    fn default() -> Self {
        let mut system = System::new().ok();
        // The CPU load is a difference between two readings. This is the first one.
        if let Some(system) = &mut system {
            system.refresh_cpu_usage();
        }
        Self {
            system,
            #[cfg(target_os = "linux")]
            nvidia: (!linux::nvidia_is_asleep())
                .then(nvidia::Nvidia::open)
                .flatten(),
            #[cfg(windows)]
            nvidia: nvidia::Nvidia::open(),
        }
    }
}

impl Sampler {
    /// Wait at least [`sysinfo::MINIMUM_CPU_UPDATE_INTERVAL`] between calls.
    pub fn sample(&mut self) -> Vitals {
        let (cpu, ram) = self.system.as_mut().map_or((None, None), cpu_and_ram);
        Vitals {
            cpu,
            cpu_temp: self.cpu_temp(),
            gpu: self.gpu(),
            ram,
            battery: self.battery(),
        }
    }

    #[cfg(target_os = "linux")]
    fn cpu_temp(&self) -> Option<f32> {
        linux::cpu_temp()
    }

    #[cfg(not(target_os = "linux"))]
    fn cpu_temp(&self) -> Option<f32> {
        let components = sysinfo::Components::new_with_refreshed_list().ok()?;
        components
            .iter()
            .filter(|c| c.label().contains("CPU"))
            .find_map(|c| c.temperature())
    }

    #[cfg(target_os = "linux")]
    fn gpu(&self) -> Option<peekoro_core::vitals::Gpu> {
        if let Some(nvidia) = &self.nvidia {
            return nvidia.read();
        }
        if linux::nvidia_is_asleep() {
            return Some(peekoro_core::vitals::Gpu::Asleep);
        }
        linux::amd_gpu()
    }

    #[cfg(windows)]
    fn gpu(&self) -> Option<peekoro_core::vitals::Gpu> {
        self.nvidia.as_ref()?.read()
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    fn gpu(&self) -> Option<peekoro_core::vitals::Gpu> {
        None
    }

    #[cfg(target_os = "linux")]
    fn battery(&self) -> Option<peekoro_core::vitals::Battery> {
        linux::battery()
    }

    #[cfg(not(target_os = "linux"))]
    fn battery(&self) -> Option<peekoro_core::vitals::Battery> {
        None
    }
}

fn cpu_and_ram(system: &mut System) -> (Option<f32>, Option<f32>) {
    system.refresh_cpu_usage();
    system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    let cpu = (!system.cpus().is_empty()).then(|| system.global_cpu_usage());
    let total = system.total_memory() as f64;
    let ram = (total > 0.0).then(|| (system.used_memory() as f64 / total * 100.0) as f32);
    (cpu, ram)
}
