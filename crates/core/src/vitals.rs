//! What the computer feels like right now, and whether that is worth worrying about.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use crate::disk::Disk;
use crate::settings::Settings;
use crate::words::Text;

/// Once hot, it has to cool this far below the limit. Otherwise Peeko's face would flicker while
/// the temperature wanders around it.
const COOLED: f32 = 3.0;
/// A short spike is normal. It has to last this long.
const HOT_FOR: Duration = Duration::from_secs(3);
/// Readings that make up a steady load.
const STEADY_OVER: usize = 5;
/// Fans that fit next to each other.
pub const FANS: usize = 4;

/// Anything that could not be read is `None`. Loads are percentages, temperatures are Celsius.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vitals {
    pub cpu: Option<f32>,
    pub cpu_temp: Option<f32>,
    /// The graphics card, or the one in the processor if there is no other.
    pub gpu: Option<Gpu>,
    /// The one in the processor, if there is a graphics card too.
    pub integrated: Option<Gpu>,
    pub ram: Option<f32>,
    /// That of the system or of the user's files, whichever is fuller.
    pub disk: Option<Disk>,
    pub battery: Option<Battery>,
    pub network: Option<Flow>,
    /// Turns per minute. One that stands still has 0.
    pub fans: [Option<u32>; FANS],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gpu {
    /// Switched off to save power. Asking it anything would wake it.
    Asleep,
    Awake {
        load: Option<f32>,
        temp: Option<f32>,
        kind: Option<GpuKind>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuKind {
    /// Part of the processor.
    Integrated,
    /// A graphics card of its own.
    Discrete,
}

impl Gpu {
    pub fn load(self) -> Option<f32> {
        match self {
            Gpu::Awake { load, .. } => load,
            Gpu::Asleep => None,
        }
    }

    pub fn temp(self) -> Option<f32> {
        match self {
            Gpu::Awake { temp, .. } => temp,
            Gpu::Asleep => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self.kind() {
            Some(GpuKind::Integrated) => "iGPU",
            Some(GpuKind::Discrete) => "dGPU",
            None => "GPU",
        }
    }

    pub fn kind(self) -> Option<GpuKind> {
        match self {
            // The one in the processor never switches itself off
            Gpu::Asleep => Some(GpuKind::Discrete),
            Gpu::Awake { kind, .. } => kind,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battery {
    pub level: f32,
    pub draining: bool,
}

impl Vitals {
    pub fn gpu_temp(&self) -> Option<f32> {
        self.gpu?.temp()
    }

    pub fn gpu_load(&self) -> Option<f32> {
        self.gpu?.load()
    }
}

/// Bytes per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flow {
    pub down: f64,
    pub up: f64,
}

/// All that has gone through a network card, in and out.
pub type Counted = BTreeMap<String, (u64, u64)>;

/// Tells how fast the network is from what its cards have counted.
#[derive(Debug, Default)]
pub struct Traffic(Counted);

impl Traffic {
    /// `elapsed` is the time since the last call. Nothing if there is nothing to compare with.
    pub fn add(&mut self, counted: Counted, elapsed: Duration) -> Option<Flow> {
        let last = std::mem::replace(&mut self.0, counted);
        let (mut down, mut up, mut known) = (0, 0, false);
        for (card, now) in &self.0 {
            // One that was just plugged in may have counted for a long time
            let Some(before) = last.get(card) else {
                continue;
            };
            known = true;
            // They start again from 0 when a card is switched off and on
            down += now.0.saturating_sub(before.0);
            up += now.1.saturating_sub(before.1);
        }
        let seconds = elapsed.as_secs_f64();
        (known && seconds > 0.0).then(|| Flow {
            down: down as f64 / seconds,
            up: up as f64 / seconds,
        })
    }
}

/// The speeds of the last seconds, for two small graphs.
#[derive(Debug, Default)]
pub struct Trace(VecDeque<Flow>);

impl Trace {
    /// As many as a bar of the panel has blocks.
    const LENGTH: usize = 17;
    const HIGHEST: f64 = 3.0;
    /// Bytes per second that fill the graph at least, or a whisper would look like a storm.
    const LEAST: f64 = 100_000.0;

    pub fn add(&mut self, flow: Flow) {
        if self.0.len() == Self::LENGTH {
            self.0.pop_front();
        }
        self.0.push_back(flow);
    }

    /// A digit from 0 to 3 for each, down and up. Each has its own scale, or what goes up would
    /// nearly always look empty. The numbers next to them tell which is more.
    pub fn graphs(&self) -> [String; 2] {
        let ways: [fn(&Flow) -> f64; 2] = [|flow| flow.down, |flow| flow.up];
        ways.map(|way| {
            let top = self.0.iter().map(way).fold(Self::LEAST, f64::max);
            // Something is never shown as nothing
            let level = |bytes: f64| ((bytes / top * Self::HIGHEST).ceil() as u8).to_string();
            self.0.iter().map(way).map(level).collect()
        })
    }
}

/// The number and its unit, short enough for the panel, in steps of 1000 like the speed of a
/// connection.
pub fn speed(bytes: f64) -> (Text, Text) {
    let (unit, value) = if bytes < 999_500.0 {
        // Something is never shown as nothing
        let least = if bytes > 0.0 { 1.0 } else { 0.0 };
        ("unit-kb", (bytes / 1e3).max(least))
    } else if bytes < 999_500_000.0 {
        ("unit-mb", bytes / 1e6)
    } else {
        ("unit-gb", bytes / 1e9)
    };
    let digits = if unit == "unit-kb" || value >= 99.95 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };
    (Text::new("number").number("n", digits), Text::new(unit))
}

/// Evens out a load that jumps to a high value for a single reading now and then.
#[derive(Debug, Default)]
pub struct Steady(VecDeque<f32>);

impl Steady {
    /// The average of the last few readings without the highest of them.
    pub fn add(&mut self, load: f32) -> f32 {
        if self.0.len() == STEADY_OVER {
            self.0.pop_front();
        }
        self.0.push_back(load);
        if self.0.len() == 1 {
            return load;
        }
        let highest = self.0.iter().copied().fold(0.0, f32::max);
        (self.0.iter().sum::<f32>() - highest) / (self.0.len() - 1) as f32
    }
}

/// Which parts have been hot for a while.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Heat {
    pub cpu: bool,
    pub gpu: bool,
}

impl Heat {
    pub fn any(self) -> bool {
        self.cpu || self.gpu
    }
}

/// Tells lasting heat from a spike.
#[derive(Debug, Default)]
pub struct HeatWatch {
    cpu: Duration,
    gpu: Duration,
}

impl HeatWatch {
    pub fn update(&mut self, vitals: &Vitals, settings: &Settings, elapsed: Duration) -> Heat {
        Heat {
            cpu: lasts(
                &mut self.cpu,
                vitals.cpu_temp,
                settings.cpu_limit(),
                elapsed,
            ),
            gpu: lasts(
                &mut self.gpu,
                vitals.gpu_temp(),
                settings.gpu_limit(),
                elapsed,
            ),
        }
    }
}

fn lasts(hot_for: &mut Duration, temp: Option<f32>, limit: f32, elapsed: Duration) -> bool {
    let limit = if *hot_for >= HOT_FOR {
        limit - COOLED
    } else {
        limit
    };
    *hot_for = if temp.is_some_and(|t| t >= limit) {
        hot_for.saturating_add(elapsed)
    } else {
        Duration::ZERO
    };
    *hot_for >= HOT_FOR
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Setting;
    use crate::words::{Language, Words};

    fn cpu_heat(temps: &[f32]) -> Vec<bool> {
        let mut watch = HeatWatch::default();
        temps
            .iter()
            .map(|&temp| {
                let vitals = Vitals {
                    cpu_temp: Some(temp),
                    ..Vitals::default()
                };
                watch
                    .update(&vitals, &Settings::default(), Duration::from_secs(1))
                    .cpu
            })
            .collect()
    }

    #[test]
    fn a_spike_is_not_heat() {
        assert_eq!(cpu_heat(&[94.0, 94.0, 92.0, 94.0, 94.0]), [false; 5]);
    }

    #[test]
    fn lasting_heat_is_noticed_after_three_seconds() {
        assert_eq!(cpu_heat(&[93.0, 94.0, 93.0]), [false, false, true]);
    }

    #[test]
    fn stays_hot_around_the_limit_until_it_really_cools() {
        let heat = cpu_heat(&[93.0, 93.0, 93.0, 92.0, 93.0, 90.0, 89.0, 93.0]);
        assert_eq!(heat, [false, false, true, true, true, true, false, false]);
    }

    #[test]
    fn parts_are_judged_on_their_own() {
        let mut watch = HeatWatch::default();
        let vitals = Vitals {
            cpu_temp: Some(70.0),
            gpu: Some(Gpu::Awake {
                load: None,
                temp: Some(88.0),
                kind: None,
            }),
            ..Vitals::default()
        };
        let mut settings = Settings::default();
        let heat = watch.update(&vitals, &settings, HOT_FOR);
        assert_eq!((heat.cpu, heat.gpu), (false, true));
        for _ in 0..10 {
            settings.step(Setting::GpuLimit, true);
        }
        assert!(!watch.update(&vitals, &settings, HOT_FOR).any());
    }

    #[test]
    fn a_single_jump_does_not_show_in_a_steady_load() {
        let mut steady = Steady::default();
        steady.add(0.0);
        for load in [99.0, 0.0, 0.0, 0.0, 0.0, 36.0] {
            assert_eq!(steady.add(load), 0.0);
        }
        for _ in 0..STEADY_OVER {
            steady.add(80.0);
        }
        assert_eq!(steady.add(80.0), 80.0);
    }

    fn counted(cards: &[(&str, u64, u64)]) -> Counted {
        let card = |&(name, down, up): &(&str, u64, u64)| (name.to_owned(), (down, up));
        cards.iter().map(card).collect()
    }

    #[test]
    fn the_network_is_as_fast_as_what_came_since_the_last_look() {
        let mut traffic = Traffic::default();
        let two = Duration::from_secs(2);
        assert_eq!(traffic.add(counted(&[("wifi", 5_000, 700)]), two), None);
        let flow = traffic.add(counted(&[("wifi", 9_000, 900)]), two);
        assert_eq!(
            flow,
            Some(Flow {
                down: 2_000.0,
                up: 100.0
            })
        );
        assert_eq!(
            traffic.add(counted(&[("wifi", 9_000, 900)]), Duration::ZERO),
            None
        );
    }

    #[test]
    fn a_card_that_comes_or_starts_again_is_no_jump() {
        let mut traffic = Traffic::default();
        let second = Duration::from_secs(1);
        traffic.add(counted(&[("wifi", 1_000, 1_000)]), second);
        let both = counted(&[("cable", 9_000_000, 9_000_000), ("wifi", 1_500, 1_000)]);
        let flow = traffic.add(both, second).unwrap();
        assert_eq!((flow.down, flow.up), (500.0, 0.0));
        let again = counted(&[("cable", 40, 9_000_000), ("wifi", 1_500, 1_000)]);
        let flow = traffic.add(again, second).unwrap();
        assert_eq!((flow.down, flow.up), (0.0, 0.0));
        assert_eq!(traffic.add(Counted::new(), second), None);
    }

    #[test]
    fn a_speed_is_short() {
        let say = |language, bytes| {
            let (number, unit) = speed(bytes);
            let words = Words::new(language);
            format!("{} {}", words.say(&number), words.say(&unit))
        };
        for (bytes, shown) in [
            (0.0, "0 KB/s"),
            (12.0, "1 KB/s"),
            (80_400.0, "80 KB/s"),
            (999_499.0, "999 KB/s"),
            (999_500.0, "1.0 MB/s"),
            (99_940_000.0, "99.9 MB/s"),
            (99_960_000.0, "100 MB/s"),
            (999_600_000.0, "1.0 GB/s"),
            (1_250_000_000.0, "1.2 GB/s"),
        ] {
            assert_eq!(say(Language::English, bytes), shown, "{bytes}");
        }
        assert_eq!(say(Language::Turkish, 1_240_000.0), "1,2 MB/sn");
    }

    #[test]
    fn each_graph_has_its_own_scale_and_a_whisper_stays_low() {
        let mut trace = Trace::default();
        assert_eq!(trace.graphs(), ["", ""]);
        for (down, up) in [(0.0, 300.0), (20_000.0, 40_000.0)] {
            trace.add(Flow { down, up });
        }
        assert_eq!(trace.graphs(), ["01", "12"]);
        trace.add(Flow {
            down: 5e6,
            up: 2.5e6,
        });
        assert_eq!(trace.graphs(), ["013", "113"]);
        for _ in 0..Trace::LENGTH {
            trace.add(Flow { down: 0.0, up: 1e5 });
        }
        let (none, all) = ("0".repeat(17), "3".repeat(17));
        assert_eq!(trace.graphs(), [none, all], "the oldest have left");
    }

    #[test]
    fn unknown_or_sleeping_parts_are_never_hot() {
        let sleeping = Vitals {
            gpu: Some(Gpu::Asleep),
            ..Vitals::default()
        };
        assert!(
            !HeatWatch::default()
                .update(&sleeping, &Settings::default(), HOT_FOR)
                .any()
        );
        assert_eq!(sleeping.gpu_load(), None);
    }
}
