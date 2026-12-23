//! What the computer feels like right now, and whether that is worth worrying about.

use std::time::Duration;

/// Gaming laptops work at 80 to 90 degrees all day, so only what is close to the hardware's own
/// limit counts as hot.
pub const CPU_HOT: f32 = 95.0;
pub const GPU_HOT: f32 = 87.0;
/// A short spike is normal. It has to last this long.
const HOT_FOR: Duration = Duration::from_secs(10);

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
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battery {
    pub level: f32,
    pub draining: bool,
}

impl Vitals {
    pub fn cpu_is_hot(&self) -> bool {
        self.cpu_temp.is_some_and(|t| t >= CPU_HOT)
    }

    pub fn gpu_is_hot(&self) -> bool {
        matches!(self.gpu, Some(Gpu::Awake { temp: Some(t), .. }) if t >= GPU_HOT)
    }

    pub fn gpu_load(&self) -> Option<f32> {
        match self.gpu {
            Some(Gpu::Awake { load, .. }) => load,
            _ => None,
        }
    }
}

/// Tells lasting heat from a spike.
#[derive(Debug, Default)]
pub struct HeatWatch(Duration);

impl HeatWatch {
    pub fn update(&mut self, vitals: &Vitals, elapsed: Duration) -> bool {
        self.0 = if vitals.cpu_is_hot() || vitals.gpu_is_hot() {
            self.0.saturating_add(elapsed)
        } else {
            Duration::ZERO
        };
        self.0 >= HOT_FOR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    fn cpu_at(temp: f32) -> Vitals {
        Vitals {
            cpu_temp: Some(temp),
            ..Vitals::default()
        }
    }

    #[test]
    fn a_spike_is_not_heat() {
        let mut watch = HeatWatch::default();
        for second in 0..60 {
            let temp = if second % 9 == 8 { 90.0 } else { 97.0 };
            assert!(!watch.update(&cpu_at(temp), SECOND));
        }
    }

    #[test]
    fn lasting_heat_is_noticed_and_forgotten_once_it_cools() {
        let mut watch = HeatWatch::default();
        let hot = (0..10).map(|_| watch.update(&cpu_at(96.0), SECOND));
        assert_eq!(hot.filter(|&hot| hot).count(), 1);
        assert!(!watch.update(&cpu_at(94.0), SECOND));
    }

    #[test]
    fn unknown_or_sleeping_parts_are_never_hot() {
        let sleeping = Vitals {
            gpu: Some(Gpu::Asleep),
            ..Vitals::default()
        };
        assert!(!sleeping.gpu_is_hot() && !sleeping.cpu_is_hot());
        assert_eq!(sleeping.gpu_load(), None);
    }
}
