//! Reads the computer's state: temperatures at any time, everything while someone is looking.

#[cfg(target_os = "linux")]
pub mod control;
#[cfg(target_os = "linux")]
pub mod desktop;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "linux", windows))]
mod nvidia;
#[cfg(target_os = "linux")]
pub mod user;

/// Whether anything in `control` can be done on this system yet.
pub const CONTROLS: bool = cfg!(target_os = "linux");

#[cfg(not(target_os = "linux"))]
pub mod control {
    use peekoro_core::control::{Level, Refusal};

    fn nothing<T>() -> Result<T, Refusal> {
        Err(Refusal::Cannot("unknown on this system".into()))
    }

    pub fn lock() -> Result<(), Refusal> {
        nothing()
    }

    pub fn capture() -> Result<(), Refusal> {
        nothing()
    }

    pub fn brighten(_: Level) -> Result<(), Refusal> {
        nothing()
    }

    pub struct Quiet;

    impl Quiet {
        pub fn begin(_: &str) -> Result<Self, Refusal> {
            nothing()
        }

        pub fn end(_: Option<Self>) -> Result<(), Refusal> {
            nothing()
        }
    }
}

/// Any window can be put anywhere there.
#[cfg(not(target_os = "linux"))]
pub mod desktop {
    pub fn has_edge() -> bool {
        true
    }
}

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

use std::path::PathBuf;
use std::time::{Duration, Instant};

use peekoro_core::disk::Disk;
use peekoro_core::usage::{Graphics, Part};
#[cfg(not(target_os = "linux"))]
use peekoro_core::vitals::Counted;
use peekoro_core::vitals::{FANS, Flow, Gpu, GpuKind, Steady, Traffic, Vitals};
use sysinfo::{MemoryRefreshKind, System};

/// A disk fills up slowly.
const STOCK: Duration = Duration::from_secs(60);

pub struct Sampler {
    system: Option<System>,
    #[cfg(any(target_os = "linux", windows))]
    nvidia: Option<nvidia::Nvidia>,
    integrated_load: Steady,
    /// Since when it has counted.
    traffic: Option<(Traffic, Instant)>,
    /// When it was looked at.
    disk: Option<(Option<Disk>, Instant)>,
    #[cfg(target_os = "linux")]
    fans: linux::Fans,
}

impl Default for Sampler {
    fn default() -> Self {
        Self {
            system: None,
            #[cfg(any(target_os = "linux", windows))]
            nvidia: (!nvidia_may_sleep()).then(nvidia::Nvidia::open).flatten(),
            integrated_load: Steady::default(),
            traffic: None,
            disk: None,
            #[cfg(target_os = "linux")]
            fans: linux::Fans::default(),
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
        // So is the network. What came while nobody looked does not count.
        self.traffic = None;
        self.network();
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

    /// How full the memory, the disk and the battery are, for a look now and then.
    pub fn supplies(&mut self) -> Vitals {
        Vitals {
            ram: System::new().ok().as_mut().and_then(ram),
            disk: self.disk(),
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
            disk: self.disk(),
            battery: self.battery(),
            network: self.network(),
            fans: self.fans(),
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

    fn disk(&mut self) -> Option<Disk> {
        if let Some((disk, looked)) = self.disk
            && looked.elapsed() < STOCK
        {
            return disk;
        }
        let disk = Disk::fullest(disks());
        self.disk = Some((disk, Instant::now()));
        disk
    }

    fn network(&mut self) -> Option<Flow> {
        let (mut traffic, last) = self
            .traffic
            .take()
            .unwrap_or_else(|| (Traffic::default(), Instant::now()));
        let now = Instant::now();
        let flow = traffic.add(counted(), now - last);
        self.traffic = Some((traffic, now));
        flow
    }

    #[cfg(target_os = "linux")]
    fn fans(&mut self) -> [Option<u32>; FANS] {
        self.fans.read()
    }

    #[cfg(not(target_os = "linux"))]
    fn fans(&mut self) -> [Option<u32>; FANS] {
        [None; FANS]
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

#[cfg(target_os = "linux")]
use linux::counted;

/// Nobody has looked yet which cards are real there.
#[cfg(not(target_os = "linux"))]
fn counted() -> Counted {
    Counted::new()
}

/// That of the system and that of the user's files, which are often the same. Not all there are:
/// one in the network that is gone would let us wait forever.
#[cfg(unix)]
fn disks() -> Vec<Disk> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let folders = [Some(PathBuf::from("/")), home];
    let disk = |folder: PathBuf| {
        let disk = rustix::fs::statvfs(&folder).ok()?;
        let bytes = |blocks: u64| blocks.saturating_mul(disk.f_frsize);
        Some(Disk {
            used: bytes(disk.f_blocks.saturating_sub(disk.f_bfree)),
            free: bytes(disk.f_bavail),
        })
    };
    folders.into_iter().flatten().filter_map(disk).collect()
}

#[cfg(windows)]
fn disks() -> Vec<Disk> {
    let own = ["SystemDrive", "USERPROFILE"].map(|name| std::env::var_os(name).map(PathBuf::from));
    let Ok(all) = sysinfo::Disks::new_with_refreshed_list() else {
        return Vec::new();
    };
    let is_own = |disk: &&sysinfo::Disk| {
        let drive = disk.mount_point().components().next();
        own.iter()
            .flatten()
            .any(|folder| folder.components().next() == drive)
    };
    let disk = |disk: &sysinfo::Disk| Disk {
        used: disk.total_space().saturating_sub(disk.available_space()),
        free: disk.available_space(),
    };
    all.iter().filter(is_own).map(disk).collect()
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
