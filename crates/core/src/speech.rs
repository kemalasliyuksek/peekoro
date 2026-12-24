//! What Peeko says about the computer. The character is described in design/README.md.

use crate::vitals::{Heat, Vitals};
use crate::words::Text;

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

    fn words(self) -> &'static str {
        match self {
            Subject::LowBattery => "say-low_battery",
            Subject::HotCpu => "say-hot_cpu",
            Subject::HotGpu => "say-hot_gpu",
            Subject::FullRam => "say-full_ram",
            Subject::BusyCpu => "say-busy_cpu",
            Subject::BusyGpu => "say-busy_gpu",
            Subject::Cooled => "say-cooled",
            Subject::Calm => "say-calm",
        }
    }
}

/// What is said before the first reading arrives.
static LOOKING: Text = Text::new("say-looking");

#[derive(Debug, Default)]
pub struct Speech {
    current: Option<(Subject, Text)>,
    /// How many readings in a row had another subject.
    other: u8,
    /// Picks the next line, so that each visit sounds a little different.
    turn: usize,
    /// What the weather is up to, worth a word when the computer is fine.
    outlook: Option<Text>,
    /// What is new about AI agents.
    news: Option<Text>,
    /// The user could read that long enough, so a tip may take its place for a while.
    told: bool,
    /// For when there is nothing else.
    tip: Option<Text>,
}

impl Speech {
    /// A new visit starts a new conversation.
    pub fn begin(&mut self) {
        self.current = None;
        self.other = 0;
    }

    fn subject(&self) -> Option<Subject> {
        self.current.as_ref().map(|(subject, _)| *subject)
    }

    /// Whether there is something the user should hear about.
    pub fn has_news(&self) -> bool {
        self.subject()
            .is_some_and(|s| !matches!(s, Subject::Calm | Subject::Cooled))
    }

    pub fn set_outlook(&mut self, outlook: Option<Text>) {
        self.outlook = outlook;
    }

    pub fn set_news(&mut self, news: Option<Text>, told: bool) {
        self.news = news;
        self.told = told;
    }

    pub fn set_tip(&mut self, tip: Option<Text>) {
        self.tip = tip;
    }

    /// Whether nothing is new, neither about agents or rates nor about the weather.
    pub fn is_quiet(&self) -> bool {
        (self.news.is_none() || self.told) && self.outlook.is_none()
    }

    /// Whether there is nothing to say but how calm it is.
    pub fn is_free(&self) -> bool {
        self.subject() == Some(Subject::Calm) && self.is_quiet()
    }

    /// Whether there is room for news besides the computer's own troubles.
    pub fn tells_news(&self) -> bool {
        self.subject().is_some_and(|s| !s.is_warning())
    }

    /// `aside` is what goes with something Peeko is doing. What is wrong with the computer comes
    /// first, then news about agents, then how busy the computer is, then the weather,
    /// and a tip last.
    pub fn line<'a>(&'a self, aside: Option<&'a Text>) -> &'a Text {
        let Some((subject, line)) = &self.current else {
            return &LOOKING;
        };
        let news = self.news.as_ref().filter(|_| self.tells_news());
        let tipping = self.tip.is_some() && self.is_free();
        let news = news.filter(|_| !tipping);
        match (aside, news) {
            (Some(aside), _) if !self.has_news() => aside,
            (_, Some(news)) => news,
            _ if *subject == Subject::Calm => {
                let other = self.outlook.as_ref().or(self.tip.as_ref());
                other.unwrap_or(line)
            }
            _ => line,
        }
    }

    /// `heat` is the same that shows on Peeko's face, so that both agree.
    pub fn update(&mut self, vitals: &Vitals, heat: Heat) {
        let mut subject = Subject::of(vitals, heat);
        if subject == Subject::Calm && self.subject().is_some_and(Subject::is_heat) {
            subject = Subject::Cooled;
        }
        match self.subject() {
            Some(current) if current == subject => self.other = 0,
            // Heat has already lasted, and the face changes with it, so the words cannot wait
            Some(current) if current.is_heat() == subject.is_heat() && self.other + 1 < STEADY => {
                self.other += 1
            }
            _ => {
                self.current = Some((subject, Text::one_of(subject.words(), self.turn)));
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

    fn text(text: &str) -> Text {
        Text::Exactly(text.into())
    }

    fn says(speech: &Speech, subject: Subject) -> bool {
        matches!(speech.line(None), Text::Words { id, .. } if *id == subject.words())
    }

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
        assert!(says(&speech, Subject::Calm));
        speech.update(&hot, CPU);
        assert!(says(&speech, Subject::HotCpu));
        speech.update(&Vitals::default(), COOL);
        assert!(says(&speech, Subject::Cooled));
        for _ in 0..STEADY {
            speech.update(&Vitals::default(), COOL);
        }
        assert!(says(&speech, Subject::Calm));
    }

    #[test]
    fn keeps_to_its_subject_through_a_flicker() {
        let mut speech = Speech::default();
        assert_eq!(*speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        let calm = speech.line(None).clone();
        for _ in 0..5 {
            speech.update(&busy(), COOL);
            speech.update(&busy(), COOL);
            speech.update(&Vitals::default(), COOL);
            assert_eq!(*speech.line(None), calm);
        }
        for _ in 0..STEADY {
            speech.update(&busy(), COOL);
        }
        assert!(says(&speech, Subject::BusyCpu));
    }

    #[test]
    fn an_aside_never_hides_news() {
        let mut speech = Speech::default();
        speech.update(&Vitals::default(), COOL);
        assert_eq!(*speech.line(Some(&text("Wheee!"))), text("Wheee!"));
        assert!(!speech.has_news());
        speech.begin();
        speech.update(&busy(), COOL);
        assert_eq!(speech.line(Some(&text("Wheee!"))), speech.line(None));
        assert!(speech.has_news());
    }

    #[test]
    fn the_weather_comes_after_the_computer() {
        let mut speech = Speech::default();
        speech.set_outlook(Some(text("Rain.")));
        assert_eq!(*speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        assert_eq!(*speech.line(None), text("Rain."));
        assert_eq!(*speech.line(Some(&text("Wheee!"))), text("Wheee!"));
        speech.begin();
        speech.update(&busy(), COOL);
        assert!(says(&speech, Subject::BusyCpu));
    }

    #[test]
    fn a_tip_comes_last() {
        let mut speech = Speech::default();
        assert!(!speech.is_free());
        speech.update(&Vitals::default(), COOL);
        assert!(speech.is_free());
        speech.set_tip(Some(text("Tip.")));
        assert_eq!(*speech.line(None), text("Tip."));
        assert_eq!(*speech.line(Some(&text("Wheee!"))), text("Wheee!"));
        speech.set_outlook(Some(text("Rain.")));
        assert_eq!(*speech.line(None), text("Rain."));
        assert!(!speech.is_free());
        speech.set_outlook(None);
        speech.set_news(Some(text("Done.")), false);
        assert_eq!(*speech.line(None), text("Done."));
        assert!(!speech.is_free());
        speech.set_news(Some(text("Waits.")), true);
        assert!(speech.is_free());
        assert_eq!(*speech.line(None), text("Tip."));
        speech.set_tip(None);
        assert_eq!(*speech.line(None), text("Waits."), "again");
        speech.set_news(None, true);
        speech.begin();
        speech.update(&busy(), COOL);
        assert!(says(&speech, Subject::BusyCpu) && !speech.is_free());
    }

    #[test]
    fn news_comes_after_warnings_and_before_everything_else() {
        let mut speech = Speech::default();
        speech.set_outlook(Some(text("Rain.")));
        speech.set_news(Some(text("Done.")), false);
        assert_eq!(*speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        assert_eq!(*speech.line(None), text("Done."));
        assert_eq!(*speech.line(Some(&text("Wheee!"))), text("Wheee!"));
        speech.begin();
        speech.update(&busy(), COOL);
        assert_eq!(
            *speech.line(None),
            text("Done."),
            "agents keep a computer busy"
        );
        speech.begin();
        speech.update(&busy(), CPU);
        assert!(!speech.tells_news());
        assert!(says(&speech, Subject::HotCpu));
    }

    #[test]
    fn says_something_else_on_the_next_visit() {
        let mut speech = Speech::default();
        speech.update(&Vitals::default(), COOL);
        let first = speech.line(None).clone();
        speech.begin();
        assert_eq!(*speech.line(None), LOOKING);
        speech.update(&Vitals::default(), COOL);
        assert_ne!(*speech.line(None), first);
    }
}
