//! Reads the computer's state: temperatures at any time, everything while someone is looking.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", windows))]
mod nvidia;
#[cfg(target_os = "linux")]
pub mod user;

/// Nobody says it elsewhere yet.
#[cfg(not(target_os = "linux"))]
pub mod user {
    use std::time::Duration;

    pub struct Watch;

    impl Watch {
        pub fn start(_: Duration, _: impl Fn(bool) + Send + 'static) -> Result<Self, &'static str> {
            Err("unknown on this system")
        }
    }

    pub fn can_tell() -> bool {
        false
    }

    pub fn is_undisturbed() -> bool {
        false
    }
}

use peekoro_core::usage::{Graphics, Part};
use peekoro_core::vitals::{Gpu, GpuKind, Steady, Vitals};
use sysinfo::{MemoryRefreshKind, System};

pub struct Sampler {
    system: Option<System>,
    #[cfg(any(target_os = "linux", windows))]
    nvidia: Option<nvidia::Nvidia>,
    integrated_load: Steady,
}

impl Default for Sampler {
    fn default() -> Self {
        Self {
            system: None,
            #[cfg(any(target_os = "linux", windows))]
            nvidia: (!nvidia_may_sleep()).then(nvidia::Nvidia::open).flatten(),
            integrated_load: Steady::default(),
        }
    }
}

#[cfg(target_os = "linux")]
use linux::nvidia_may_sleep;

/// Unknown here, so better leave it alone.
#[cfg(windows)]
fn nvidia_may_sleep() -> bool {
    true
}

impl Sampler {
    /// Gets ready for [`Sampler::sample`]. Keeps the graphics card awake until
    /// [`Sampler::look_away`].
    pub fn look_closely(&mut self) {
        self.integrated_load = Steady::default();
        self.integrated(self.gpu());
        self.system = System::new().ok();
        // The CPU load is a difference between two readings. This is the first one.
        if let Some(system) = &mut self.system {
            system.refresh_cpu_usage();
        }
        #[cfg(target_os = "linux")]
        if self.nvidia.is_none() && !linux::nvidia_is_asleep() {
            self.nvidia = nvidia::Nvidia::open();
        }
        #[cfg(windows)]
        if self.nvidia.is_none() {
            self.nvidia = nvidia::Nvidia::open();
        }
    }

    pub fn look_away(&mut self) {
        self.system = None;
        #[cfg(any(target_os = "linux", windows))]
        if nvidia_may_sleep() {
            self.nvidia = None;
        }
    }

    /// How full the memory and the battery are, for a look now and then.
    pub fn supplies(&self) -> Vitals {
        Vitals {
            ram: System::new().ok().as_mut().and_then(ram),
            battery: self.battery(),
            ..Vitals::default()
        }
    }

    /// Only the temperatures, cheap enough to ask for all day. Never keeps a graphics card awake
    /// that could sleep.
    pub fn temperatures(&self) -> Vitals {
        #[cfg(any(target_os = "linux", windows))]
        let gpu = self.nvidia.as_ref().and_then(nvidia::Nvidia::read);
        #[cfg(target_os = "linux")]
        let gpu = gpu.or_else(|| (!linux::has_nvidia()).then(linux::amd_gpu).flatten());
        #[cfg(not(any(target_os = "linux", windows)))]
        let gpu = None;
        Vitals {
            cpu_temp: self.cpu_temp(),
            gpu,
            ..Vitals::default()
        }
    }

    /// Wait at least [`sysinfo::MINIMUM_CPU_UPDATE_INTERVAL`] between calls.
    pub fn sample(&mut self) -> Vitals {
        let (cpu, ram) = self.system.as_mut().map_or((None, None), cpu_and_ram);
        let gpu = self.gpu();
        Vitals {
            cpu,
            cpu_temp: self.cpu_temp(),
            gpu,
            integrated: self.integrated(gpu),
            ram,
            battery: self.battery(),
        }
    }

    /// Where to find who uses this card. Nothing if it is asleep or unknown.
    #[cfg(target_os = "linux")]
    pub fn graphics(&self, part: Part) -> Option<Graphics> {
        match part {
            Part::Cpu | Part::Ram => None,
            Part::Gpu => match &self.nvidia {
                Some(nvidia) => nvidia.users().map(Graphics::Memory),
                None if linux::nvidia_is_asleep() => None,
                None => linux::amd_address().map(Graphics::Counted),
            },
            Part::Integrated => linux::integrated_address().map(Graphics::Counted),
        }
    }

    #[cfg(not(target_os = "linux"))]
    pub fn graphics(&self, _: Part) -> Option<Graphics> {
        None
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
    fn gpu(&self) -> Option<Gpu> {
        if let Some(nvidia) = &self.nvidia {
            return nvidia.read();
        }
        if linux::nvidia_is_asleep() {
            return Some(Gpu::Asleep);
        }
        linux::amd_gpu()
    }

    #[cfg(windows)]
    fn gpu(&self) -> Option<Gpu> {
        self.nvidia.as_ref()?.read()
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    fn gpu(&self) -> Option<Gpu> {
        None
    }

    /// The one in the processor, if `gpu` is another.
    fn integrated(&mut self, gpu: Option<Gpu>) -> Option<Gpu> {
        if gpu?.kind() != Some(GpuKind::Discrete) {
            return None;
        }
        #[cfg(target_os = "linux")]
        let found = linux::integrated_gpu();
        #[cfg(not(target_os = "linux"))]
        let found: Option<Gpu> = None;
        let mut found = found?;
        if let Gpu::Awake { load, .. } = &mut found {
            *load = load.map(|load| self.integrated_load.add(load));
        }
        Some(found)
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
    let cpu = (!system.cpus().is_empty()).then(|| system.global_cpu_usage());
    (cpu, ram(system))
}

fn ram(system: &mut System) -> Option<f32> {
    system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    let total = system.total_memory() as f64;
    (total > 0.0).then(|| (system.used_memory() as f64 / total * 100.0) as f32)
}
