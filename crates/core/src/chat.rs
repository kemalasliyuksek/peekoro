//! Talking with Peeko: what an AI is told before it speaks as Peeko, and what becomes of its
//! answer. The rules and the character are in `persona/`. `tools/persona/compare.py` tries them.

use crate::rates::Row;
use crate::vitals::{Gpu, GpuKind, Vitals};
use crate::weather::{Sky, Weather};
use crate::words::{Language, Text, Words};

const RULES: &str = include_str!("../persona/rules.md");
const CHARACTER: &str = include_str!("../persona/peeko.md");
const TRAITS: &str = include_str!("../persona/traits.md");

/// Between two settings of a trait.
pub const STEP: u8 = 25;
/// Questions and answers that are sent along with the next question.
const REMEMBERED: usize = 10;
/// Characters of a question. The rest is left out.
pub const LONGEST_QUESTION: usize = 500;
/// The rules ask for 160 characters. This only keeps an answer that ignores them in the bubble.
const LONGEST_ANSWER: usize = 220;
/// Seconds after which a conversation is over.
const FORGOTTEN_AFTER: u64 = 10 * 60;

/// How strong each side of Peeko is, in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Personality {
    pub smarts: u8,
    pub humor: u8,
    pub seriousness: u8,
    pub warmth: u8,
    pub curiosity: u8,
}

impl Default for Personality {
    fn default() -> Self {
        Self {
            smarts: 50,
            humor: 50,
            seriousness: 25,
            warmth: 50,
            curiosity: 25,
        }
    }
}

impl Personality {
    fn describe(self) -> String {
        let traits = [
            (
                "Smarts",
                self.smarts,
                include_str!("../persona/traits/smarts.md"),
            ),
            (
                "Humor",
                self.humor,
                include_str!("../persona/traits/humor.md"),
            ),
            (
                "Seriousness",
                self.seriousness,
                include_str!("../persona/traits/seriousness.md"),
            ),
            (
                "Warmth",
                self.warmth,
                include_str!("../persona/traits/warmth.md"),
            ),
            (
                "Curiosity",
                self.curiosity,
                include_str!("../persona/traits/curiosity.md"),
            ),
        ];
        let lines = traits.map(|(name, value, steps)| {
            let step = (value.min(100) + STEP / 2) / STEP;
            let line = steps.lines().nth(step.into()).unwrap_or_default();
            let (value, words) = line.split_once(": ").unwrap_or_default();
            format!("- {name}, {value} of 100: {words}")
        });
        lines.join("\n")
    }
}

/// What Peeko can see while it talks. Names of folders, sessions and places are not part of it,
/// because all of this is sent away.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sight<'a> {
    pub vitals: Vitals,
    pub weather: Option<&'a Weather>,
    pub rates: &'a [Row],
    /// In seconds since 1970.
    pub now: u64,
}

impl Sight<'_> {
    fn describe(&self) -> String {
        let words = Words::new(Language::English);
        let vitals = &self.vitals;
        let mut lines = vec![format!("Operating system: {}", system())];
        let mut add = |name: &str, facts: Vec<String>| {
            if !facts.is_empty() {
                lines.push(format!("{name}: {}", facts.join(", ")));
            }
        };
        add("CPU", heat_and_load(vitals.cpu_temp, vitals.cpu));
        for gpu in [vitals.gpu, vitals.integrated].into_iter().flatten() {
            let name = match gpu.kind() {
                Some(GpuKind::Integrated) => "Integrated graphics",
                _ => "Graphics card",
            };
            add(
                name,
                match gpu {
                    Gpu::Asleep => vec!["switched off to save power".into()],
                    Gpu::Awake { load, temp, .. } => heat_and_load(temp, load),
                },
            );
        }
        let ram = vitals.ram.map(|ram| format!("{ram:.0}% used"));
        add("RAM", ram.into_iter().collect());
        if let Some(battery) = vitals.battery {
            let state = if battery.draining {
                "not charging"
            } else {
                "plugged in"
            };
            add(
                "Battery",
                vec![format!("{:.0}%", battery.level), state.into()],
            );
        }
        if let Some(weather) = self.weather.filter(|w| w.is_fresh(self.now)) {
            let mut facts = vec![words.say(&weather.summary())];
            if let Some((sky, minutes)) = weather.coming(self.now) {
                let what = match sky {
                    Sky::Snow => "snow",
                    Sky::Storm => "a storm",
                    _ => "rain",
                };
                facts.push(format!("{what} likely in about {minutes} minutes"));
            }
            add("Weather in the user's city", facts);
        }
        for row in self.rates {
            let name = format!("{}, daily reference rate", words.say(&row.money.name()));
            let mut facts = vec![format!("costs {}", words.say(&row.price))];
            if let Some(change) = row.change {
                facts.push(format!("{change:+.2}% since the day before"));
            }
            add(&name, facts);
        }
        format!("# What you see right now\n\n- {}", lines.join("\n- "))
    }
}

fn heat_and_load(temp: Option<f32>, load: Option<f32>) -> Vec<String> {
    let temp = temp.map(|temp| format!("{temp:.0} °C"));
    let load = load.map(|load| format!("load {load:.0}%"));
    temp.into_iter().chain(load).collect()
}

fn system() -> &'static str {
    match std::env::consts::OS {
        "linux" => "Linux",
        "macos" => "macOS",
        "windows" => "Windows",
        other => other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    User,
    Peeko,
}

/// All an AI needs to answer as Peeko.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub system: String,
    /// The last one is what the user has just asked.
    pub messages: Vec<(Speaker, String)>,
}

/// One conversation. It is kept nowhere else and gone with this.
#[derive(Debug, Default)]
pub struct Talk(Vec<(String, String)>);

impl Talk {
    /// Nothing if there is nothing to ask.
    pub fn ask(&self, text: &str, personality: Personality, sight: &Sight) -> Option<Question> {
        let text = asked(text)?;
        let parts = [
            RULES.trim(),
            CHARACTER.trim(),
            TRAITS.trim(),
            &personality.describe(),
            &sight.describe(),
        ];
        let before = self.0.iter().flat_map(|(question, answer)| {
            [
                (Speaker::User, question.clone()),
                (Speaker::Peeko, answer.clone()),
            ]
        });
        Some(Question {
            system: parts.join("\n\n"),
            messages: before.chain([(Speaker::User, text)]).collect(),
        })
    }

    /// Only what was answered becomes part of the conversation. A question without an answer would
    /// be sent again and again.
    pub fn answered(&mut self, question: &str, answer: &str) {
        if let Some(question) = asked(question) {
            self.0.push((question, answer.to_owned()));
        }
        let old = self.0.len().saturating_sub(REMEMBERED);
        self.0.drain(..old);
    }
}

fn asked(text: &str) -> Option<String> {
    let text: String = text.trim().chars().take(LONGEST_QUESTION).collect();
    (!text.is_empty()).then_some(text)
}

/// What fits the bubble of what an AI has said, if it is anything at all.
pub fn tidy(answer: &str) -> Option<String> {
    let answer = answer.replace("**", "");
    let answer = answer.split_whitespace().collect::<Vec<_>>().join(" ");
    if answer.chars().count() <= LONGEST_ANSWER {
        return (!answer.is_empty()).then_some(answer);
    }
    let cut: String = answer.chars().take(LONGEST_ANSWER - 1).collect();
    let end = cut.rfind(' ').unwrap_or(cut.len());
    let kept = cut[..end].trim_end_matches(|c: char| c.is_ascii_punctuation());
    Some(format!("{kept}…"))
}

/// Why there is no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    NoKey,
    /// The system's store for passwords does not answer or stays locked.
    NoWallet,
    BadKey,
    NoCredit,
    TooFast,
    Offline,
    /// The service has a problem of its own.
    Busy,
    /// The AI does not want to answer this.
    Refused,
    /// An answer that makes no sense.
    Lost,
}

impl Trouble {
    pub fn text(self) -> Text {
        Text::new(match self {
            Trouble::NoKey => "say-chat-no_key",
            Trouble::NoWallet => "say-chat-no_wallet",
            Trouble::BadKey => "say-chat-bad_key",
            Trouble::NoCredit => "say-chat-no_credit",
            Trouble::TooFast => "say-chat-too_fast",
            Trouble::Offline => "say-chat-offline",
            Trouble::Busy => "say-chat-busy",
            Trouble::Refused => "say-chat-refused",
            Trouble::Lost => "say-chat-lost",
        })
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Quiet,
    Thinking,
    Answered(String),
    Failed(Trouble),
}

/// What is known about the user's key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Access {
    #[default]
    Unknown,
    Stored,
    /// There is none, or something is wrong with it.
    Missing(Option<Trouble>),
}

/// What the user can click on instead of writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Nothing,
    /// Questions to begin with
    Hints,
    Retry,
    AddKey,
    NewKey,
}

/// The page on which the user talks with Peeko.
#[derive(Debug, Default)]
pub struct Chat {
    talk: Talk,
    state: State,
    asked: String,
    access: Access,
    /// Tells an answer from one to an older question.
    number: u64,
    /// When something happened last, in seconds since 1970.
    last: u64,
}

impl Chat {
    /// What to ask and the number its answer needs. Nothing while another question is open.
    pub fn ask(
        &mut self,
        text: &str,
        personality: Personality,
        sight: &Sight,
    ) -> Option<(u64, Question)> {
        if self.is_thinking() {
            return None;
        }
        self.expire(sight.now);
        let question = self.talk.ask(text, personality, sight)?;
        self.asked = asked(text)?;
        self.state = State::Thinking;
        self.last = sight.now;
        self.number += 1;
        Some((self.number, question))
    }

    pub fn answer(&mut self, number: u64, answer: Result<String, Trouble>, now: u64) {
        if number != self.number || !self.is_thinking() {
            return;
        }
        self.last = now;
        self.state = match answer {
            Ok(answer) => {
                self.access = Access::Stored;
                self.talk.answered(&self.asked, &answer);
                State::Answered(answer)
            }
            Err(trouble) => {
                match trouble {
                    Trouble::NoKey => self.access = Access::Missing(None),
                    Trouble::BadKey | Trouble::NoWallet => {
                        self.access = Access::Missing(Some(trouble));
                    }
                    _ => {}
                }
                State::Failed(trouble)
            }
        };
    }

    /// What the system's password store has said: whether there is a key.
    pub fn learn_access(&mut self, key: Result<bool, Trouble>) {
        self.access = match key {
            Ok(true) => Access::Stored,
            Ok(false) => Access::Missing(None),
            Err(trouble) => Access::Missing(Some(trouble)),
        };
        let about_key = matches!(
            self.state,
            State::Failed(Trouble::NoKey | Trouble::BadKey | Trouble::NoWallet)
        );
        if about_key {
            self.state = State::Quiet;
            self.asked.clear();
        }
    }

    /// While the password store is asked.
    pub fn await_access(&mut self) {
        self.access = Access::Unknown;
    }

    pub fn access(&self) -> Access {
        self.access
    }

    /// Forgets a conversation that has been over for a while.
    pub fn expire(&mut self, now: u64) {
        if !self.is_thinking() && now.abs_diff(self.last) >= FORGOTTEN_AFTER {
            self.talk = Talk::default();
            self.state = State::Quiet;
            self.asked.clear();
        }
    }

    pub fn is_thinking(&self) -> bool {
        self.state == State::Thinking
    }

    /// What was asked last.
    pub fn asked(&self) -> &str {
        &self.asked
    }

    pub fn line(&self) -> Text {
        match (&self.state, self.access) {
            (State::Thinking, _) => Text::new("say-chat-thinking"),
            (State::Answered(answer), _) => Text::Exactly(answer.clone()),
            (State::Failed(trouble), _) => trouble.text(),
            (State::Quiet, Access::Missing(trouble)) => trouble.unwrap_or(Trouble::NoKey).text(),
            (State::Quiet, _) => Text::new("say-chat-hello"),
        }
    }

    /// What is wrong with the key, for the page on which it can be changed.
    pub fn key_line(&self) -> Option<Text> {
        match self.access {
            Access::Missing(trouble) => trouble.map(Trouble::text),
            _ => None,
        }
    }

    pub fn offer(&self) -> Offer {
        let trouble = match (&self.state, self.access) {
            (State::Thinking | State::Answered(_), _) => return Offer::Nothing,
            (State::Failed(trouble), _) => *trouble,
            (State::Quiet, Access::Missing(trouble)) => trouble.unwrap_or(Trouble::NoKey),
            (State::Quiet, _) => return Offer::Hints,
        };
        match trouble {
            Trouble::NoKey => Offer::AddKey,
            Trouble::BadKey => Offer::NewKey,
            Trouble::Refused => Offer::Nothing,
            _ => Offer::Retry,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rates::{EUR, USD};
    use crate::vitals::Battery;
    use crate::weather::Hour;

    fn ask(talk: &Talk, text: &str) -> Question {
        talk.ask(text, Personality::default(), &Sight::default())
            .unwrap()
    }

    #[test]
    fn every_trait_has_all_its_steps() {
        for value in [0, 25, 50, 75, 100] {
            let personality = Personality {
                smarts: value,
                humor: value,
                seriousness: value,
                warmth: value,
                curiosity: value,
            };
            let text = personality.describe();
            assert_eq!(text.lines().count(), 5);
            for line in text.lines() {
                let (start, words) = line.split_once(": ").unwrap();
                assert!(start.ends_with(&format!(", {value} of 100")), "{line}");
                assert!(!words.is_empty(), "{line}");
            }
        }
    }

    #[test]
    fn a_value_between_two_steps_takes_the_nearest() {
        let humor = |humor| {
            let personality = Personality {
                humor,
                ..Personality::default()
            };
            personality.describe()
        };
        assert_eq!(humor(30), humor(25));
        assert_eq!(humor(45), humor(50));
        assert_eq!(humor(255), humor(100));
    }

    #[test]
    fn tells_what_it_sees_and_nothing_else() {
        let nothing = Sight::default().describe();
        assert_eq!(nothing.lines().count(), 3, "{nothing}");

        let weather = Weather {
            taken: 1000,
            temp: 4.2,
            feels: 1.0,
            sky: Sky::Cloudy,
            day: true,
            hours: vec![Hour {
                from: 2800,
                sky: Sky::Rain,
                chance: 90,
            }],
        };
        let row = |money, price, change| Row {
            money,
            price: Text::new("price").number("n", price),
            change,
            graph: Vec::new(),
        };
        let sight = Sight {
            vitals: Vitals {
                cpu: Some(87.6),
                cpu_temp: Some(91.0),
                gpu: Some(Gpu::Asleep),
                integrated: Some(Gpu::Awake {
                    load: Some(3.0),
                    temp: None,
                    kind: Some(GpuKind::Integrated),
                }),
                ram: None,
                battery: Some(Battery {
                    level: 34.0,
                    draining: true,
                }),
            },
            weather: Some(&weather),
            rates: &[row(USD, "1234.50", Some(-2.314)), row(EUR, "50.10", None)],
            now: 1000,
        };
        let text = sight.describe();
        for line in [
            "- CPU: 91 °C, load 88%",
            "- Graphics card: switched off to save power",
            "- Integrated graphics: load 3%",
            "- Battery: 34%, not charging",
            "- Weather in the user's city: 4°C, cloudy, feels 1°, rain likely in about 30 minutes",
            "daily reference rate: costs 1,234.50, -2.31% since the day before",
            "daily reference rate: costs 50.10",
        ] {
            assert!(text.lines().any(|l| l.ends_with(line)), "{line}\n{text}");
        }
        assert!(!text.contains("RAM"), "{text}");
        let later = Sight {
            now: 1_000_000,
            ..sight
        };
        assert!(!later.describe().contains("Weather"), "old weather");
    }

    #[test]
    fn the_rules_come_first_and_what_it_sees_last() {
        let system = ask(&Talk::default(), "Hi").system;
        let parts = [
            "You are Peeko",
            "# Who you are",
            "# Your personality right now",
            "- Humor, 50",
            "# What you see right now",
        ];
        let places = parts.map(|part| system.find(part).expect(part));
        assert!(places.is_sorted(), "{places:?}");
    }

    #[test]
    fn remembers_the_last_answers_only() {
        let mut talk = Talk::default();
        assert_eq!(
            talk.ask("  \n", Personality::default(), &Sight::default()),
            None
        );
        for i in 0..REMEMBERED + 3 {
            talk.answered(&format!("question {i}"), &format!("answer {i}"));
        }
        let messages = ask(&talk, " And now? ").messages;
        assert_eq!(messages.len(), 2 * REMEMBERED + 1);
        assert_eq!(messages[0], (Speaker::User, "question 3".into()));
        assert_eq!(messages[1], (Speaker::Peeko, "answer 3".into()));
        assert_eq!(messages.last().unwrap().1, "And now?");
    }

    fn put(chat: &mut Chat, text: &str, now: u64) -> Option<(u64, Question)> {
        let sight = Sight {
            now,
            ..Sight::default()
        };
        chat.ask(text, Personality::default(), &sight)
    }

    #[test]
    fn a_chat_goes_from_question_to_answer() {
        let mut chat = Chat::default();
        assert_eq!(chat.offer(), Offer::Hints);
        assert!(put(&mut chat, " ", 1000).is_none());
        let (number, _) = put(&mut chat, " Hi ", 1000).unwrap();
        assert!(chat.is_thinking());
        assert_eq!(chat.asked(), "Hi");
        assert!(put(&mut chat, "Hello?", 1000).is_none(), "one at a time");
        chat.answer(number + 1, Ok("To nobody".into()), 1001);
        assert!(chat.is_thinking());
        chat.answer(number, Ok("Hey!".into()), 1001);
        assert_eq!(chat.line(), Text::Exactly("Hey!".into()));
        assert_eq!(chat.offer(), Offer::Nothing);
        let (_, question) = put(&mut chat, "More", 1002).unwrap();
        assert_eq!(question.messages.len(), 3);
    }

    #[test]
    fn a_failed_question_can_be_asked_again_and_is_sent_once() {
        let mut chat = Chat::default();
        let (number, _) = put(&mut chat, "Hi", 1000).unwrap();
        chat.answer(number, Err(Trouble::Offline), 1001);
        assert_eq!(chat.line(), Trouble::Offline.text());
        assert_eq!(chat.offer(), Offer::Retry);
        let again = chat.asked().to_owned();
        let (_, question) = put(&mut chat, &again, 1002).unwrap();
        assert_eq!(question.messages, [(Speaker::User, "Hi".into())]);
    }

    #[test]
    fn a_conversation_is_forgotten_after_a_while() {
        let mut chat = Chat::default();
        let (number, _) = put(&mut chat, "Hi", 1000).unwrap();
        chat.expire(1000 + 2 * FORGOTTEN_AFTER);
        assert!(chat.is_thinking());
        chat.answer(number, Ok("Hey!".into()), 1001);
        chat.expire(1000 + FORGOTTEN_AFTER);
        assert_eq!(chat.asked(), "Hi");
        let later = 1001 + FORGOTTEN_AFTER;
        let (_, question) = put(&mut chat, "Again", later).unwrap();
        assert_eq!(question.messages.len(), 1);
    }

    #[test]
    fn a_key_that_does_not_fit_is_asked_for_until_there_is_another() {
        let mut chat = Chat::default();
        chat.learn_access(Ok(false));
        assert_eq!(chat.line(), Trouble::NoKey.text());
        assert_eq!((chat.offer(), chat.key_line()), (Offer::AddKey, None));
        chat.learn_access(Ok(true));
        assert_eq!(chat.offer(), Offer::Hints);
        let (number, _) = put(&mut chat, "Hi", 1000).unwrap();
        chat.answer(number, Err(Trouble::BadKey), 1001);
        assert_eq!(chat.offer(), Offer::NewKey);
        assert_eq!(chat.key_line(), Some(Trouble::BadKey.text()));
        chat.expire(1001 + FORGOTTEN_AFTER);
        assert_eq!(chat.offer(), Offer::NewKey, "still does not fit");
        chat.learn_access(Ok(true));
        assert_eq!((chat.offer(), chat.key_line()), (Offer::Hints, None));
    }

    #[test]
    fn a_long_question_is_cut_between_letters() {
        let question = ask(&Talk::default(), &"ğ".repeat(LONGEST_QUESTION + 5));
        assert_eq!(question.messages[0].1.chars().count(), LONGEST_QUESTION);
    }

    #[test]
    fn an_answer_is_made_to_fit() {
        assert_eq!(tidy(" \n "), None);
        assert_eq!(
            tidy("**Hm.**\n\nOld  joke.").as_deref(),
            Some("Hm. Old joke.")
        );
        let long = tidy(&"üç kelime, ".repeat(60)).unwrap();
        assert!(long.chars().count() <= LONGEST_ANSWER, "{long}");
        assert!(long.ends_with("kelime…") || long.ends_with("üç…"), "{long}");
        assert!(tidy(&"ş".repeat(1000)).unwrap().chars().count() <= LONGEST_ANSWER);
    }
}
