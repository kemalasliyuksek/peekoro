//! What the computer feels like right now, and whether that is worth worrying about.

use std::time::Duration;

use crate::settings::Settings;

/// Once hot, it has to cool this far below the limit. Otherwise Peeko's face would flicker while
/// the temperature wanders around it.
const COOLED: f32 = 3.0;
/// A short spike is normal. It has to last this long.
const HOT_FOR: Duration = Duration::from_secs(3);

/// Anything that could not be read is `None`. Loads are percentages, temperatures are Celsius.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vitals {
    pub cpu: Option<f32>,
    pub cpu_temp: Option<f32>,
    pub gpu: Option<Gpu>,
    pub ram: Option<f32>,
    pub battery: Option<Battery>,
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
    pub fn label(self) -> &'static str {
        let kind = match self {
            // The one in the processor never switches itself off
            Gpu::Asleep => Some(GpuKind::Discrete),
            Gpu::Awake { kind, .. } => kind,
        };
        match kind {
            Some(GpuKind::Integrated) => "iGPU",
            Some(GpuKind::Discrete) => "dGPU",
            None => "GPU",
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
        match self.gpu {
            Some(Gpu::Awake { temp, .. }) => temp,
            _ => None,
        }
    }

    pub fn gpu_load(&self) -> Option<f32> {
        match self.gpu {
            Some(Gpu::Awake { load, .. }) => load,
            _ => None,
        }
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
