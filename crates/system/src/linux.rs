//! Values that the kernel offers as files.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use peekoro_core::vitals::{Battery, Counted, FANS, Gpu, GpuKind};

const NVIDIA: &str = "0x10de";
const AMD: &str = "0x1002";
/// Drivers that report the fans of another one once more.
const REPEATED: [&str; 2] = ["acpi_fan", "dell_ddv"];

pub fn cpu_temp() -> Option<f32> {
    cpu_temp_in(Path::new("/sys/class/hwmon"))
}

pub fn battery() -> Option<Battery> {
    battery_in(Path::new("/sys/class/power_supply"))
}

pub fn counted() -> Counted {
    counted_in(Path::new("/sys/class/net"))
}

/// Remembers which fans there are: a plug without one always says 0, like a fan that rests.
#[derive(Default)]
pub struct Fans {
    turned: BTreeSet<PathBuf>,
}

impl Fans {
    pub fn read(&mut self) -> [Option<u32>; FANS] {
        self.read_in(Path::new("/sys/class/hwmon"))
    }

    fn read_in(&mut self, root: &Path) -> [Option<u32>; FANS] {
        let mut chips: Vec<_> = entries(root)
            .into_iter()
            // Asking a graphics card that sleeps would wake it
            .filter(|chip| !is_asleep(&chip.join("device")))
            .map(|chip| {
                let repeated = text(chip.join("name")).is_some_and(|n| REPEATED.contains(&&*n));
                (repeated, self.fans_of(&chip))
            })
            .filter(|(_, fans)| !fans.is_empty())
            .collect();
        if chips.iter().any(|(repeated, _)| !repeated) {
            chips.retain(|(repeated, _)| !repeated);
        }
        let mut speeds = chips.into_iter().flat_map(|(_, fans)| fans);
        std::array::from_fn(|_| speeds.next())
    }

    fn fans_of(&mut self, chip: &Path) -> Vec<u32> {
        let mut speeds = Vec::new();
        for path in entries(chip) {
            let name = path.file_name().and_then(|name| name.to_str());
            let fan = name.and_then(|name| name.strip_suffix("_input"));
            let Some(fan) = fan.filter(|fan| fan.starts_with("fan")) else {
                continue;
            };
            let Some(speed) = text(&path).and_then(|speed| speed.parse().ok()) else {
                continue;
            };
            if speed > 0 {
                self.turned.insert(path.clone());
            }
            if self.turned.contains(&path) || chip.join(format!("{fan}_label")).exists() {
                speeds.push(speed);
            }
        }
        speeds
    }
}

pub fn nvidia_is_asleep() -> bool {
    nvidia_is_asleep_in(Path::new("/sys/class/drm"))
}

pub fn has_nvidia() -> bool {
    !cards(Path::new("/sys/class/drm"), NVIDIA).is_empty()
}

/// Whether an NVIDIA card switches itself off when nobody uses it. Asking for its temperature
/// would then keep it on.
pub fn nvidia_may_sleep() -> bool {
    nvidia_may_sleep_in(Path::new("/proc/driver/nvidia/gpus"))
}

pub fn amd_gpu() -> Option<Gpu> {
    amd_gpu_in(Path::new("/sys/class/drm"))
}

/// The AMD graphics inside the processor.
pub fn integrated_gpu() -> Option<Gpu> {
    integrated_gpu_in(Path::new("/sys/class/drm"))
}

/// Where the card of [`amd_gpu`] sits, such as 0000:69:00.0.
pub fn amd_address() -> Option<String> {
    awake_address(&main_amd(Path::new("/sys/class/drm"))?)
}

pub fn integrated_address() -> Option<String> {
    awake_address(&integrated_amd(Path::new("/sys/class/drm"))?)
}

fn awake_address(device: &Path) -> Option<String> {
    if is_asleep(device) {
        return None;
    }
    let real = fs::canonicalize(device).ok()?;
    Some(real.file_name()?.to_str()?.to_owned())
}

fn text(path: impl AsRef<Path>) -> Option<String> {
    Some(fs::read_to_string(path).ok()?.trim().to_owned())
}

fn number(path: impl AsRef<Path>) -> Option<f32> {
    text(path)?.parse().ok()
}

/// Sorted, because the system lists them in no particular order.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    paths
}

fn cpu_temp_in(root: &Path) -> Option<f32> {
    // The first sensor of each of these drivers is the whole CPU
    let driver = |name: &str| {
        entries(root)
            .into_iter()
            .find(|dir| text(dir.join("name")).as_deref() == Some(name))
    };
    ["k10temp", "zenpower", "coretemp", "cpu_thermal"]
        .into_iter()
        .find_map(|name| number(driver(name)?.join("temp1_input")))
        .map(|millidegrees| millidegrees / 1000.0)
}

fn battery_in(root: &Path) -> Option<Battery> {
    entries(root).into_iter().find_map(|dir| {
        let is_battery = text(dir.join("type")).as_deref() == Some("Battery");
        // Mice and headphones have batteries too
        let is_device = text(dir.join("scope")).as_deref() == Some("Device");
        if !is_battery || is_device {
            return None;
        }
        Some(Battery {
            level: number(dir.join("capacity"))?,
            draining: text(dir.join("status")).as_deref() == Some("Discharging"),
        })
    })
}

/// Only of real cards: what goes through a tunnel or a container goes through one of them too.
fn counted_in(root: &Path) -> Counted {
    let count = |card: &Path, way: &str| -> Option<u64> {
        text(card.join("statistics").join(way))?.parse().ok()
    };
    entries(root)
        .into_iter()
        .filter(|card| card.join("device").exists())
        .filter_map(|card| {
            let name = card.file_name()?.to_str()?.to_owned();
            Some((name, (count(&card, "rx_bytes")?, count(&card, "tx_bytes")?)))
        })
        .collect()
}

fn cards(root: &Path, vendor: &str) -> Vec<PathBuf> {
    entries(root)
        .into_iter()
        // "card1" is a card, "card1-DP-1" is one of its outputs
        .filter(|dir| {
            dir.file_name()
                .and_then(|name| name.to_str()?.strip_prefix("card"))
                .is_some_and(|n| n.parse::<u32>().is_ok())
        })
        .map(|dir| dir.join("device"))
        .filter(|device| text(device.join("vendor")).as_deref() == Some(vendor))
        .collect()
}

fn is_asleep(device: &Path) -> bool {
    text(device.join("power/runtime_status")).as_deref() == Some("suspended")
}

fn nvidia_is_asleep_in(root: &Path) -> bool {
    let cards = cards(root, NVIDIA);
    !cards.is_empty() && cards.iter().all(|device| is_asleep(device))
}

fn nvidia_may_sleep_in(root: &Path) -> bool {
    let cards = entries(root);
    cards.is_empty()
        || cards.iter().any(|dir| {
            let power = text(dir.join("power")).unwrap_or_default();
            let status = power
                .lines()
                .find_map(|line| line.strip_prefix("Runtime D3 status:"));
            // Anything but a clear no means that it might
            !status.is_some_and(|s| {
                ["Disabled", "Not supported"]
                    .iter()
                    .any(|no| s.trim().starts_with(no))
            })
        })
}

fn main_amd(root: &Path) -> Option<PathBuf> {
    // With two of them, the one with more memory of its own is the real graphics card
    cards(root, AMD).into_iter().max_by_key(|device| {
        text(device.join("mem_info_vram_total")).and_then(|v| v.parse::<u64>().ok())
    })
}

fn integrated_amd(root: &Path) -> Option<PathBuf> {
    let mut cards = cards(root, AMD).into_iter();
    cards.find(|device| read_amd(device).kind() == Some(GpuKind::Integrated))
}

fn amd_gpu_in(root: &Path) -> Option<Gpu> {
    Some(read_amd(&main_amd(root)?))
}

fn integrated_gpu_in(root: &Path) -> Option<Gpu> {
    Some(read_amd(&integrated_amd(root)?))
}

fn read_amd(device: &Path) -> Gpu {
    if is_asleep(device) {
        return Gpu::Asleep;
    }
    Gpu::Awake {
        load: number(device.join("gpu_busy_percent")),
        temp: entries(&device.join("hwmon"))
            .first()
            .and_then(|hwmon| number(hwmon.join("temp1_input")))
            .map(|millidegrees| millidegrees / 1000.0),
        kind: amd_kind(device),
    }
}

/// The driver reports integrated and discrete ones in different formats. The third byte tells
/// which: see `gpu_metrics_v1_0` and later in the kernel's `kgd_pp_interface.h`.
fn amd_kind(device: &Path) -> Option<GpuKind> {
    match fs::read(device.join("gpu_metrics")).ok()?.get(2)? {
        1 => Some(GpuKind::Discrete),
        2 | 3 => Some(GpuKind::Integrated),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let root = std::env::temp_dir().join(format!("peekoro-{name}-{}", std::process::id()));
            for (path, content) in files {
                let path = root.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, format!("{content}\n")).unwrap();
            }
            Self(root)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn finds_the_cpu_among_other_sensors() {
        let tree = Tree::new(
            "cpu",
            &[
                ("hwmon0/name", "nvme"),
                ("hwmon0/temp1_input", "32000"),
                ("hwmon1/name", "acpitz"),
                ("hwmon1/temp1_input", "99000"),
                ("hwmon7/name", "k10temp"),
                ("hwmon7/temp1_input", "83250"),
            ],
        );
        assert_eq!(cpu_temp_in(&tree.0), Some(83.25));
        assert_eq!(cpu_temp_in(Path::new("/nonexistent")), None);
    }

    #[test]
    fn a_mouse_battery_is_not_the_computers() {
        let mut files = vec![
            ("ADP0/type", "Mains"),
            ("AMOUSE/type", "Battery"),
            ("AMOUSE/scope", "Device"),
            ("AMOUSE/capacity", "5"),
        ];
        let desktop = Tree::new("desktop", &files);
        assert_eq!(battery_in(&desktop.0), None);
        files.extend([
            ("BAT0/type", "Battery"),
            ("BAT0/capacity", "78"),
            ("BAT0/status", "Discharging"),
        ]);
        let laptop = Tree::new("laptop", &files);
        let battery = battery_in(&laptop.0).unwrap();
        assert_eq!((battery.level, battery.draining), (78.0, true));
    }

    #[test]
    fn a_tunnel_is_not_counted_again() {
        let tree = Tree::new(
            "net",
            &[
                ("lo/statistics/rx_bytes", "900"),
                ("lo/statistics/tx_bytes", "900"),
                ("tailscale0/statistics/rx_bytes", "50"),
                ("tailscale0/statistics/tx_bytes", "60"),
                ("wlp4s0/device/vendor", "0x14c3"),
                ("wlp4s0/statistics/rx_bytes", "7000"),
                ("wlp4s0/statistics/tx_bytes", "300"),
            ],
        );
        let wifi = ("wlp4s0".to_owned(), (7000, 300));
        assert_eq!(counted_in(&tree.0), Counted::from([wifi]));
        assert!(counted_in(Path::new("/nonexistent")).is_empty());
    }

    #[test]
    fn a_fan_is_shown_once_even_if_two_drivers_know_it() {
        let mut files = vec![("hwmon1/name", "acpi_fan"), ("hwmon1/fan1_input", "2800")];
        let tree = Tree::new("fan-one", &files);
        let read = |tree: &Tree| Fans::default().read_in(&tree.0);
        assert_eq!(read(&tree), [Some(2800), None, None, None]);
        files.extend([
            ("hwmon9/name", "asus"),
            ("hwmon9/fan1_input", "2800"),
            ("hwmon9/fan1_label", "cpu_fan"),
            ("hwmon9/fan2_input", "0"),
            ("hwmon9/fan2_label", "gpu_fan"),
        ]);
        let tree = Tree::new("fan-two", &files);
        assert_eq!(read(&tree), [Some(2800), Some(0), None, None]);
    }

    #[test]
    fn an_empty_plug_is_no_fan_but_one_that_rests_is() {
        let tree = Tree::new(
            "plugs",
            &[
                ("hwmon2/name", "nct6775"),
                ("hwmon2/fan1_input", "0"),
                ("hwmon2/fan2_input", "1200"),
            ],
        );
        let mut fans = Fans::default();
        assert_eq!(fans.read_in(&tree.0), [Some(1200), None, None, None]);
        fs::write(tree.0.join("hwmon2/fan2_input"), "0\n").unwrap();
        assert_eq!(fans.read_in(&tree.0), [Some(0), None, None, None]);
    }

    #[test]
    fn a_sleeping_card_is_not_asked_for_its_fan() {
        let tree = Tree::new(
            "fan-asleep",
            &[
                ("hwmon3/name", "amdgpu"),
                ("hwmon3/fan1_input", "900"),
                ("hwmon3/device/power/runtime_status", "suspended"),
            ],
        );
        assert_eq!(Fans::default().read_in(&tree.0), [None; FANS]);
    }

    #[test]
    fn only_a_clear_no_means_that_the_card_never_sleeps() {
        let status = |name, text: &str| {
            let tree = Tree::new(name, &[("0000:01:00.0/power", text)]);
            nvidia_may_sleep_in(&tree.0)
        };
        assert!(!status("d3-off", "Runtime D3 status:          Disabled"));
        assert!(!status(
            "d3-none",
            "Runtime D3 status:          Not supported"
        ));
        assert!(status(
            "d3-on",
            "Runtime D3 status:          Enabled (fine-grained)"
        ));
        assert!(status("d3-odd", "Video Memory:               Active"));
        assert!(nvidia_may_sleep_in(Path::new("/nonexistent")));
    }

    #[test]
    fn tells_integrated_graphics_by_the_metrics_format() {
        for (name, metrics, kind) in [
            ("m1", "\u{78}\0\u{1}\u{3}", Some(GpuKind::Discrete)),
            ("m2", "\u{78}\0\u{2}\u{1}", Some(GpuKind::Integrated)),
            ("m3", "\u{78}\0\u{3}\0", Some(GpuKind::Integrated)),
            ("m9", "\u{78}\0\u{9}\0", None),
            ("m0", "", None),
        ] {
            let tree = Tree::new(name, &[("gpu_metrics", metrics)]);
            assert_eq!(amd_kind(&tree.0), kind, "{name}");
        }
    }

    #[test]
    fn prefers_the_real_card_and_leaves_sleeping_ones_alone() {
        let tree = Tree::new(
            "gpu",
            &[
                ("card0/device/vendor", NVIDIA),
                ("card0/device/power/runtime_status", "suspended"),
                ("card1/device/vendor", AMD),
                ("card1/device/mem_info_vram_total", "536870912"),
                ("card1/device/gpu_busy_percent", "3"),
                ("card1/device/gpu_metrics", "\u{78}\0\u{2}\u{1}"),
                ("card2/device/vendor", AMD),
                ("card2/device/mem_info_vram_total", "17163091968"),
                ("card2/device/gpu_busy_percent", "61"),
                ("card2/device/hwmon/hwmon4/temp1_input", "54000"),
                ("card2/device/gpu_metrics", "\u{78}\0\u{1}\u{3}"),
                ("card2-DP-1/device/vendor", AMD),
            ],
        );
        assert!(nvidia_is_asleep_in(&tree.0));
        assert_eq!(
            amd_gpu_in(&tree.0),
            Some(Gpu::Awake {
                load: Some(61.0),
                temp: Some(54.0),
                kind: Some(GpuKind::Discrete),
            })
        );
        let integrated = integrated_gpu_in(&tree.0).unwrap();
        assert_eq!(integrated.load(), Some(3.0));
        assert!(!nvidia_is_asleep_in(Path::new("/nonexistent")));
    }
}
