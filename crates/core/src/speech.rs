//! What Peeko says about the computer. The character is described in design/README.md.

use crate::vitals::{Heat, Vitals};

const LOW_BATTERY: f32 = 15.0;
const FULL_RAM: f32 = 90.0;
const BUSY: f32 = 80.0;
/// Readings in a row before the subject changes, so that Peeko does not chatter.
const STEADY: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Subject {
    LowBattery,
    HotCpu,
    HotGpu,
    FullRam,
    BusyCpu,
    BusyGpu,
    /// Right after the heat, while the sweat is shaken off.
    Cooled,
    Calm,
}

impl Subject {
    /// The most pressing thing comes first.
    fn of(vitals: &Vitals, heat: Heat) -> Self {
        let above = |value: Option<f32>, limit: f32| value.is_some_and(|v| v >= limit);
        if vitals
            .battery
            .is_some_and(|b| b.draining && b.level <= LOW_BATTERY)
        {
            Subject::LowBattery
        } else if heat.cpu {
            Subject::HotCpu
        } else if heat.gpu {
            Subject::HotGpu
        } else if above(vitals.ram, FULL_RAM) {
            Subject::FullRam
        } else if above(vitals.cpu, BUSY) {
            Subject::BusyCpu
        } else if above(vitals.gpu_load(), BUSY) {
            Subject::BusyGpu
        } else {
            Subject::Calm
        }
    }

    /// Something is wrong, not just busy.
    fn is_warning(self) -> bool {
        matches!(
            self,
            Subject::LowBattery | Subject::HotCpu | Subject::HotGpu | Subject::FullRam
        )
    }

    fn is_heat(self) -> bool {
        matches!(self, Subject::HotCpu | Subject::HotGpu)
    }

    fn lines(self) -> &'static [&'static str] {
        match self {
            Subject::LowBattery => &[
                "The battery is nearly empty. Got a charger?",
                "We're running low. Plug us in soon?",
            ],
            Subject::HotCpu => &[
                "Phew. The CPU is really hot.",
                "The CPU is boiling. I'd open a window.",
            ],
            Subject::HotGpu => &[
                "Phew. The GPU is really hot.",
                "The GPU is boiling. I prefer cool water.",
            ],
            Subject::FullRam => &[
                "It's crowded in here. RAM is almost full.",
                "RAM is almost full. Close something big?",
            ],
            Subject::BusyCpu => &[
                "The CPU is working hard. I'm just watching.",
                "Busy CPU. Something big going on?",
            ],
            Subject::BusyGpu => &[
                "The GPU is working hard. Is it a game?",
                "Busy GPU. Can I watch too?",
            ],
            Subject::Cooled => &["Ahh. Much better.", "Shook it off. Cool again."],
            Subject::Calm => &[
                "All calm here.",
                "Nice and quiet. I like it.",
                "Everything's fine. I checked.",
                "Smooth waters today.",
                "Nothing to worry about.",
            ],
        }
    }
}

/// What is said before the first reading arrives.
pub const LOOKING: &str = "Let me have a look...";

#[derive(Debug, Default)]
pub struct Speech {
    current: Option<(Subject, &'static str)>,
    /// How many readings in a row had another subject.
    other: u8,
    /// Picks the next line, so that each visit sounds a little different.
    turn: usize,
    /// What the weather is up to, worth a word when the computer is fine.
    outlook: Option<&'static str>,
    /// What is new about AI agents.
    news: Option<String>,
}

impl Speech {
    /// A new visit starts a new conversation.
    pub fn begin(&mut self) {
        self.current = None;
        self.other = 0;
    }

    /// Whether there is something the user should hear about.
    pub fn has_news(&self) -> bool {
        self.current
            .is_some_and(|(s, _)| !matches!(s, Subject::Calm | Subject::Cooled))
    }

    pub fn set_outlook(&mut self, outlook: Option<&'static str>) {
        self.outlook = outlook;
    }

    pub fn set_news(&mut self, news: Option<&str>) {
        if self.news.as_deref() != news {
            self.news = news.map(str::to_owned);
        }
    }

    /// Whether there is room for news besides the computer's own troubles.
    pub fn tells_news(&self) -> bool {
        self.current.is_some_and(|(s, _)| !s.is_warning())
    }

    /// `aside` is what goes with something Peeko is doing. What is wrong with the computer comes
    /// first, then news about agents, then how busy the computer is, then the weather.
    pub fn line(&self, aside: Option<&'static str>) -> &str {
        let Some((subject, line)) = self.current else {
            return LOOKING;
        };
        let news = self.news.as_deref().filter(|_| self.tells_news());
        match (aside, news) {
            (Some(aside), _) if !self.has_news() => aside,
            (_, Some(news)) => news,
            _ if subject == Subject::Calm => self.outlook.unwrap_or(line),
            _ => line,
        }
    }

    /// `heat` is the same that shows on Peeko's face, so that both agree.
    pub fn update(&mut self, vitals: &Vitals, heat: Heat) {
        let mut subject = Subject::of(vitals, heat);
        if subject == Subject::Calm && self.current.is_some_and(|(s, _)| s.is_heat()) {
            subject = Subject::Cooled;
        }
        match self.current {
            Some((current, _)) if current == subject => self.other = 0,
            // Heat has already lasted, and the face changes with it, so the words cannot wait
            Some((current, _))
                if current.is_heat() == subject.is_heat() && self.other + 1 < STEADY =>
            {
                self.other += 1
            }
            _ => {
                let lines = subject.lines();
                self.current = Some((subject, lines[self.turn % lines.len()]));
                self.turn = self.turn.wrapping_add(1);
                self.other = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vitals::{Battery, Gpu};

    const ALL: [Subject; 8] = [
        Subject::LowBattery,
        Subject::HotCpu,
        Subject::HotGpu,
        Subject::FullRam,
        Subject::BusyCpu,
        Subject::BusyGpu,
        Subject::Cooled,
        Subject::Calm,
    ];

    const COOL: Heat = Heat {
        cpu: false,
        gpu: false,
    };
    const CPU: Heat = Heat {
        cpu: true,
        gpu: false,
    };
    const BOTH: Heat = Heat {
        cpu: true,
        gpu: true,
    };

    fn busy() -> Vitals {
        Vitals {
            cpu: Some(95.0),
            ..Vitals::default()
        }
    }

    #[test]
    fn the_most_pressing_thing_wins() {
        let mut vitals = Vitals {
            cpu: Some(99.0),
            cpu_temp: Some(97.0),
            gpu: Some(Gpu::Awake {
                load: Some(99.0),
                temp: Some(90.0),
                kind: None,
            }),
            integrated: None,
            ram: Some(95.0),
            battery: Some(Battery {
                level: 9.0,
                draining: true,
            }),
        };
        assert_eq!(Subject::of(&vitals, BOTH), Subject::LowBattery);
        vitals.battery = Some(Battery {
            level: 9.0,
            draining: false,
        });
        assert_eq!(Subject::of(&vitals, BOTH), Subject::HotCpu);
        let gpu = Heat { cpu: false, ..BOTH };
        assert_eq!(Subject::of(&vitals, gpu), Subject::HotGpu);
        assert_eq!(Subject::of(&vitals, COOL), Subject::FullRam);
        assert_eq!(Subject::of(&Vitals::default(), COOL), Subject::Calm);
    }

    #[test]
    fn words_change_together_with_the_hot_face() {
        let hot = Vitals {
            cpu_temp: Some(97.0),
            ..Vitals::default()
        };
        let mut speech = Speech::default();
        speech.update(&hot, COOL);
        assert!(Subject::Calm.lines().contains(&speech.line(None)));
        speech.update(&hot, CPU);
        assert!(Subject::HotCpu.lines().contains(&speech.line(None)));
        speech.update(&Vitals::default(), COOL);
        assert!(Subject::Cooled.lines().contains(&speech.line(None)));
        for _ in 0..STEADY {
            speech.update(&Vitals::default(), COOL);
        }
        assert!(Subject::Calm.lines().contains(&speech.line(None)));
    }

    #[test]
    fn keeps_to_its_subject_through_a_flicker() {
        let mut speech = Speech::default();
        assert_eq!(speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        let calm = speech.line(None).to_owned();
        for _ in 0..5 {
            speech.update(&busy(), COOL);
            speech.update(&busy(), COOL);
            speech.update(&Vitals::default(), COOL);
            assert_eq!(speech.line(None), calm);
        }
        for _ in 0..STEADY {
            speech.update(&busy(), COOL);
        }
        assert!(Subject::BusyCpu.lines().contains(&speech.line(None)));
    }

    #[test]
    fn an_aside_never_hides_news() {
        let mut speech = Speech::default();
        speech.update(&Vitals::default(), COOL);
        assert_eq!(speech.line(Some("Wheee!")), "Wheee!");
        assert!(!speech.has_news());
        speech.begin();
        speech.update(&busy(), COOL);
        assert_eq!(speech.line(Some("Wheee!")), speech.line(None));
        assert!(speech.has_news());
    }

    #[test]
    fn the_weather_comes_after_the_computer() {
        let mut speech = Speech::default();
        speech.set_outlook(Some("Rain."));
        assert_eq!(speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        assert_eq!(speech.line(None), "Rain.");
        assert_eq!(speech.line(Some("Wheee!")), "Wheee!");
        speech.begin();
        speech.update(&busy(), COOL);
        assert!(Subject::BusyCpu.lines().contains(&speech.line(None)));
    }

    #[test]
    fn news_comes_after_warnings_and_before_everything_else() {
        let mut speech = Speech::default();
        speech.set_outlook(Some("Rain."));
        speech.set_news(Some("Done."));
        assert_eq!(speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        assert_eq!(speech.line(None), "Done.");
        assert_eq!(speech.line(Some("Wheee!")), "Wheee!");
        speech.begin();
        speech.update(&busy(), COOL);
        assert_eq!(speech.line(None), "Done.", "agents keep a computer busy");
        speech.begin();
        speech.update(&busy(), CPU);
        assert!(!speech.tells_news());
        assert!(Subject::HotCpu.lines().contains(&speech.line(None)));
    }

    #[test]
    fn says_something_else_on_the_next_visit() {
        let mut speech = Speech::default();
        speech.update(&Vitals::default(), COOL);
        let first = speech.line(None).to_owned();
        speech.begin();
        assert_eq!(speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        assert_ne!(speech.line(None), first);
    }

    #[test]
    fn every_line_fits_the_bubble() {
        for subject in ALL {
            assert!(subject.lines().len() > 1);
            assert!(subject.lines().iter().all(|line| line.len() <= 48));
        }
    }
}
