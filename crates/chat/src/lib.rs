//! Lets Claude answer as Peeko, with the key of the user's own account. Another service only has to
//! offer the same function. The interface: <https://platform.claude.com/docs/en/api/messages>

use std::time::Duration;
use std::{fmt, thread};

use peekoro_core::acts::{self, SHOWS};
use peekoro_core::alarms;
use peekoro_core::chat::{Question, Reply, Speaker, Trouble, tidy};
use peekoro_core::control::{Deed, Level, PRESSES};
use peekoro_core::music::{ORDERS, Order};
use peekoro_core::rates::Conversion;
use peekoro_core::research::{Finding, Inquiry, MOST_SEARCHES, Source};
use peekoro_core::settings::Restyle;
use peekoro_core::timers::Wish;
use peekoro_core::usage::Part;
use peekoro_web::Answer;
use serde::Deserialize;
use serde_json::{Value, json};

pub mod key;
pub use key::Key;

const MESSAGES: &str = "https://api.anthropic.com/v1/messages";
const VERSION: &str = "2026-10-21";
/// Haiku costs a twentieth, but its Turkish is worse and it hardly plays the personalities.
const MODEL: &str = "claude-sonnet-5-6";
/// Another model takes over when this one's filters stop a harmless question.
const FALLBACK: &str = "server-side-fallback-2026-07-01";
/// Far more than an answer has, because thinking counts too.
const MOST_TOKENS: u32 = 4000;
/// It normally takes one to three seconds.
const PATIENCE: Duration = Duration::from_secs(30);
/// Each search takes a few seconds more.
const LONG_PATIENCE: Duration = Duration::from_secs(60);
/// Stands for no act at all.
const STILL: &str = "none";
const BREATH: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub struct Error {
    /// What Peeko says about it.
    pub trouble: Trouble,
    /// For the log. Has nothing in it of what was said.
    reason: String,
    /// Asking once more may help.
    fleeting: bool,
}

impl Error {
    fn new(trouble: Trouble, reason: impl Into<String>) -> Self {
        Self {
            trouble,
            reason: reason.into(),
            fleeting: trouble == Trouble::Busy,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

impl std::error::Error for Error {}

/// Tokens that an answer has used. Each kind has a price of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Spent {
    pub input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub cache_read_input_tokens: u64,
    pub output_tokens: u64,
    server_tool_use: Option<Searches>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct Searches {
    web_search_requests: u64,
}

impl Spent {
    /// Millionths of a dollar at the prices of `MODEL`, rounded up.
    pub fn micros(&self) -> u64 {
        // Tenths of a dollar for a million tokens
        let kinds = [
            (self.input_tokens, 20),
            (self.cache_creation_input_tokens, 25),
            (self.cache_read_input_tokens, 1),
            (self.output_tokens, 100),
        ];
        let tenths = kinds.map(|(tokens, price)| tokens.saturating_mul(price));
        let tokens = tenths.into_iter().fold(0, u64::saturating_add).div_ceil(10);
        // Ten dollars for a thousand searches
        tokens.saturating_add(self.searches().saturating_mul(10_000))
    }

    pub fn searches(&self) -> u64 {
        self.server_tool_use.unwrap_or_default().web_search_requests
    }

    fn add(&mut self, other: Spent) {
        self.input_tokens += other.input_tokens;
        self.cache_creation_input_tokens += other.cache_creation_input_tokens;
        self.cache_read_input_tokens += other.cache_read_input_tokens;
        self.output_tokens += other.output_tokens;
        self.server_tool_use = Some(Searches {
            web_search_requests: self.searches() + other.searches(),
        });
    }
}

/// Blocks until Peeko has an answer. An answer that is of no use costs something too.
pub fn answer(key: &Key, question: &Question) -> (Result<Reply, Error>, Spent) {
    let headers = [
        ("x-api-key", key.secret()),
        ("anthropic-version", VERSION),
        ("anthropic-beta", FALLBACK),
    ];
    let request = request(question);
    let remembers = question.notes.is_some();
    let mut spent = Spent::default();
    let reply = patiently(BREATH, || {
        let answer = peekoro_web::post(MESSAGES, &headers, &request, PATIENCE);
        let answer = answer.map_err(|error| Error::new(Trouble::Offline, error.to_string()))?;
        read(&answer, remembers, &mut spent)
    });
    (reply, spent)
}

/// Searches the web and answers from what it found. Blocks until then. Has nothing in it of the
/// chat, of the user or of what the computer can do, so that a page can neither learn nor bring
/// about anything.
pub fn look_up(key: &Key, inquiry: &Inquiry) -> (Result<Finding, Error>, Spent) {
    let headers = [("x-api-key", key.secret()), ("anthropic-version", VERSION)];
    let request = search(inquiry);
    let mut spent = Spent::default();
    let finding = patiently(BREATH, || {
        let answer = peekoro_web::post(MESSAGES, &headers, &request, LONG_PATIENCE);
        let answer = answer.map_err(|error| Error::new(Trouble::Offline, error.to_string()))?;
        found(&answer, &mut spent)
    });
    (finding, spent)
}

/// Another model does not take over here when this one refuses: it could search all over again.
fn search(inquiry: &Inquiry) -> String {
    json!({
        "model": MODEL,
        "max_tokens": MOST_TOKENS,
        "output_config": {"effort": "low"},
        "system": inquiry.rules,
        "messages": [{"role": "user", "content": inquiry.question}],
        "tools": [{
            "type": "web_search_20260318",
            "name": "web_search",
            "max_uses": MOST_SEARCHES,
            // Without this it runs code to sort the results, which takes longer
            "allowed_callers": ["direct"],
        }],
    })
    .to_string()
}

/// Adds to `spent` whatever becomes of it.
fn found(answer: &Answer, spent: &mut Spent) -> Result<Finding, Error> {
    #[derive(Deserialize)]
    struct Message {
        content: Vec<Block>,
        stop_reason: Option<String>,
        #[serde(default)]
        usage: Spent,
    }
    #[derive(Deserialize)]
    struct Block {
        r#type: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        content: Value,
        citations: Option<Vec<Place>>,
    }
    #[derive(Deserialize)]
    struct Place {
        #[serde(default)]
        url: String,
    }

    if answer.status == 400 && answer.body.to_lowercase().contains("web search") {
        return Err(Error::new(Trouble::NoWeb, "no web search for this account"));
    }
    if answer.status != 200 {
        return Err(refusal(answer));
    }
    let message: Message = serde_json::from_str(&answer.body)
        .map_err(|_| Error::new(Trouble::Lost, "unexpected answer"))?;
    spent.add(message.usage);
    match message.stop_reason.as_deref() {
        Some("end_turn") => {}
        Some("refusal") => return Err(Error::new(Trouble::Refused, "the model refused")),
        _ => return Err(Error::new(Trouble::Lost, "half an answer")),
    }
    let mut seen: Vec<String> = Vec::new();
    let mut searched = false;
    let mut finding = Finding::default();
    for block in message.content {
        match block.r#type.as_str() {
            "web_search_tool_result" => {
                // An error is not a list
                for page in block.content.as_array().into_iter().flatten() {
                    seen.extend(page["url"].as_str().map(str::to_owned));
                }
                searched |= block.content.is_array();
                // What stands before a search only announces it
                finding = Finding::default();
            }
            "text" => {
                finding.said.push_str(&block.text);
                let places = block.citations.into_iter().flatten();
                // Never an address that did not come from the search itself
                let known = places.filter(|place| seen.contains(&place.url));
                let sources = known.filter_map(|place| Source::new(&place.url));
                finding.sources.extend(sources);
            }
            _ => {}
        }
    }
    if !searched {
        return Err(Error::new(Trouble::Lost, "an answer without a search"));
    }
    finding.said =
        tidy(&finding.said).ok_or_else(|| Error::new(Trouble::Lost, "an answer without words"))?;
    Ok(finding)
}

/// Tries once more when the service has a problem, which is often over a moment later, or when the
/// answer had the wrong form.
fn patiently<T>(breath: Duration, mut ask: impl FnMut() -> Result<T, Error>) -> Result<T, Error> {
    match ask() {
        Err(error) if error.fleeting => {
            thread::sleep(breath);
            ask()
        }
        answer => answer,
    }
}

fn request(question: &Question) -> String {
    let messages: Vec<_> = question
        .messages
        .iter()
        .map(|(speaker, text)| {
            let role = match speaker {
                Speaker::User => "user",
                Speaker::Peeko => "assistant",
            };
            json!({"role": role, "content": text})
        })
        .collect();
    // Whatever stays the same is read again for a twentieth of the price within five minutes. So
    // it comes first, and what changes most comes last.
    let lasting = |text: &String| json!({"type": "text", "text": text, "cache_control": {"type": "ephemeral"}});
    let mut system = vec![lasting(&question.character)];
    system.extend(question.notes.as_ref().map(lasting));
    system.push(json!({"type": "text", "text": question.sight}));
    // A chat needs no deep thoughts, and they would take time and money
    let format = json!({"type": "json_schema", "schema": schema(question.notes.is_some())});
    let output = json!({"effort": "low", "format": format});
    json!({
        "model": MODEL,
        "max_tokens": MOST_TOKENS,
        "output_config": output,
        "fallbacks": "default",
        "system": system,
        "messages": messages,
    })
    .to_string()
}

/// All fields are required.
fn form(fields: Value) -> Value {
    let names: Vec<_> = fields
        .as_object()
        .into_iter()
        .flatten()
        .map(|f| f.0)
        .collect();
    json!({
        "type": "object",
        "properties": &fields,
        "required": names,
        "additionalProperties": false,
    })
}

/// An answer together with what to do and what to remember. `persona/actions.md`,
/// `persona/acts.md` and `persona/remembers.md` explain it. What an answer can bring about ends here: there is nothing
/// else it could ask for.
fn schema(remembers: bool) -> Value {
    let (text, number) = (json!({"type": "string"}), json!({"type": "integer"}));
    let one_of = |names: Vec<&str>| json!({"type": "string", "enum": names});
    let action = |name: &str, fields: &[(&str, &Value)]| {
        // An answer has its fields in the order of the schema, which is alphabetical here. The name
        // has to come first: once another field stands there, it is too late to choose the action.
        let mut all = json!({"action": {"type": "string", "const": name}});
        for (field, kind) in fields {
            all[*field] = (*kind).clone();
        }
        form(all)
    };
    let actions = [
        action("countdown", &[("seconds", &number), ("name", &text)]),
        action(
            "alarm",
            &[("date", &text), ("time", &text), ("name", &text)],
        ),
        action(
            "repeat",
            &[
                (
                    "days",
                    &json!({"type": "array", "items": one_of(alarms::NAMES.to_vec())}),
                ),
                ("time", &text),
                ("name", &text),
            ],
        ),
        action("stopwatch", &[("name", &text)]),
        action("focus", &[("minutes", &number)]),
        action("extend", &[("timer", &number), ("seconds", &number)]),
        action("pause", &[("timer", &number)]),
        action("resume", &[("timer", &number)]),
        action("lap", &[("timer", &number)]),
        action("remove", &[("timer", &number)]),
        action(
            "convert",
            &[
                ("amount", &json!({"type": "number"})),
                ("from", &text),
                ("to", &text),
            ],
        ),
        action("open", &[("app", &text)]),
        action("apps", &[]),
        action(
            "usage",
            &[(
                "of",
                &json!({"type": "string", "enum": ["cpu", "ram", "gpu", "igpu"]}),
            )],
        ),
        action("search", &[("question", &text)]),
        action(
            "music",
            &[(
                "press",
                &one_of(ORDERS.iter().map(|(name, _)| *name).collect()),
            )],
        ),
        action("volume", &[("percent", &number)]),
        action(
            "computer",
            &[(
                "press",
                &one_of(PRESSES.iter().map(|(name, _)| *name).collect()),
            )],
        ),
        action("quiet", &[("minutes", &number)]),
        action("brightness", &[("percent", &number)]),
        action("loudness", &[("percent", &number)]),
        action("wear", &[("thing", &one_of(Restyle::things()))]),
        action("take_off", &[("place", &one_of(Restyle::places()))]),
        action("colour", &[("to", &one_of(Restyle::colours()))]),
        action("theme", &[("to", &one_of(Restyle::themes()))]),
        action("energy", &[("to", &one_of(Restyle::energies()))]),
    ];
    let acts = SHOWS.iter().map(|(name, _)| *name).chain([STILL]).collect();
    let acts = one_of(acts);
    let mut fields = json!({
        "act": acts,
        "actions": {"type": "array", "items": {"anyOf": actions}},
        "answer": &text,
    });
    if remembers {
        fields["remember"] = json!({"type": "array", "items": &text});
        fields["forget"] = json!({"type": "array", "items": &number});
    }
    form(fields)
}

/// An entry of `actions` in the `schema`.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Action {
    Countdown {
        seconds: i64,
        name: String,
    },
    Alarm {
        date: String,
        time: String,
        name: String,
    },
    Repeat {
        days: Vec<String>,
        time: String,
        name: String,
    },
    Stopwatch {
        name: String,
    },
    Focus {
        minutes: i64,
    },
    Extend {
        timer: i64,
        seconds: i64,
    },
    Pause {
        timer: i64,
    },
    Resume {
        timer: i64,
    },
    Lap {
        timer: i64,
    },
    Remove {
        timer: i64,
    },
    Convert {
        amount: f64,
        from: String,
        to: String,
    },
    Open {
        app: String,
    },
    Apps {},
    Usage {
        of: String,
    },
    Search {
        question: String,
    },
    Music {
        press: String,
    },
    Volume {
        percent: i64,
    },
    Computer {
        press: String,
    },
    Quiet {
        minutes: i64,
    },
    Brightness {
        percent: i64,
    },
    Loudness {
        percent: i64,
    },
    Wear {
        thing: String,
    },
    TakeOff {
        place: String,
    },
    Colour {
        to: String,
    },
    Theme {
        to: String,
    },
    Energy {
        to: String,
    },
}

impl Action {
    /// Nothing if a name in it is not one of the form.
    fn sort_into(self, reply: &mut Reply) -> Option<()> {
        let wish = match self {
            Action::Countdown { seconds, name } => Wish::Countdown { seconds, name },
            Action::Alarm { date, time, name } => Wish::Alarm { date, time, name },
            Action::Repeat { days, time, name } => Wish::Repeat { days, time, name },
            Action::Stopwatch { name } => Wish::Stopwatch { name },
            Action::Focus { minutes } => Wish::Focus { minutes },
            Action::Extend { timer, seconds } => Wish::Extend { timer, seconds },
            Action::Pause { timer } => Wish::Pause(timer),
            Action::Resume { timer } => Wish::Resume(timer),
            Action::Lap { timer } => Wish::Lap(timer),
            Action::Remove { timer } => Wish::Remove(timer),
            Action::Convert { amount, from, to } => {
                reply.conversions.push(Conversion { amount, from, to });
                return Some(());
            }
            Action::Open { app } => {
                reply.apps.open.push(app);
                return Some(());
            }
            Action::Apps {} => {
                reply.apps.list = true;
                return Some(());
            }
            Action::Usage { of } => {
                reply.usage = Part::from_name(&of);
                return Some(());
            }
            Action::Search { question } => {
                reply.search = Some(question);
                return Some(());
            }
            Action::Music { press } => {
                let &(_, order) = ORDERS.iter().find(|(name, _)| *name == press)?;
                reply.orders.push(order);
                return Some(());
            }
            Action::Volume { percent } => {
                reply.orders.push(Order::Volume(percent));
                return Some(());
            }
            Action::Computer { press } => {
                let &(_, deed) = PRESSES.iter().find(|(name, _)| *name == press)?;
                reply.deeds.push(deed);
                return Some(());
            }
            Action::Quiet { minutes } => {
                reply.deeds.push(Deed::Quiet(minutes));
                return Some(());
            }
            Action::Brightness { percent } => {
                reply.deeds.push(Deed::Brightness(Level::At(percent)));
                return Some(());
            }
            Action::Loudness { percent } => {
                reply.deeds.push(Deed::Volume(Level::At(percent)));
                return Some(());
            }
            Action::TakeOff { place } => {
                let bare = Restyle::take_off(&place);
                reply.changes.extend(&bare);
                return (!bare.is_empty()).then_some(());
            }
            Action::Wear { thing } => {
                reply.changes.push(Restyle::wear(&thing)?);
                return Some(());
            }
            Action::Colour { to } => {
                reply.changes.push(Restyle::colour(&to)?);
                return Some(());
            }
            Action::Theme { to } => {
                reply.changes.push(Restyle::theme(&to)?);
                return Some(());
            }
            Action::Energy { to } => {
                reply.changes.push(Restyle::energy(&to)?);
                return Some(());
            }
        };
        reply.wishes.push(wish);
        Some(())
    }
}

/// `remembers`: whether it was asked for notes too. Adds to `spent` whatever becomes of it.
fn read(answer: &Answer, remembers: bool, spent: &mut Spent) -> Result<Reply, Error> {
    if answer.status != 200 {
        return Err(refusal(answer));
    }

    #[derive(Deserialize)]
    struct Message {
        content: Vec<Block>,
        stop_reason: Option<String>,
        #[serde(default)]
        usage: Spent,
    }
    #[derive(Deserialize)]
    struct Block {
        r#type: String,
        #[serde(default)]
        text: String,
    }
    #[derive(Deserialize)]
    struct Form {
        act: String,
        actions: Vec<Action>,
        answer: String,
        remember: Option<Vec<String>>,
        forget: Option<Vec<i64>>,
    }

    let message: Message = serde_json::from_str(&answer.body)
        .map_err(|_| Error::new(Trouble::Lost, "unexpected answer"))?;
    spent.add(message.usage);
    let stopped = message.stop_reason.as_deref();
    if stopped == Some("refusal") {
        return Err(Error::new(Trouble::Refused, "the model refused"));
    }
    if stopped == Some("schema_enforcement_failed") {
        let error = Error::new(Trouble::Lost, "Claude could not keep to the form");
        return Err(Error {
            fleeting: true,
            ..error
        });
    }
    if stopped != Some("end_turn") {
        return Err(Error::new(Trouble::Lost, "half an answer"));
    }
    let texts = message.content.into_iter().filter(|b| b.r#type == "text");
    let text: String = texts.map(|block| block.text).collect();
    let wrong = || Error::new(Trouble::Lost, "an answer in the wrong form");
    let form: Form = serde_json::from_str(&text).map_err(|_| wrong())?;
    if remembers != (form.remember.is_some() && form.forget.is_some()) {
        return Err(wrong());
    }
    let act = match form.act.as_str() {
        STILL => None,
        name => Some(acts::show(name).ok_or_else(wrong)?),
    };
    let text = tidy(&form.answer);
    let forget = form.forget.unwrap_or_default().into_iter();
    let mut reply = Reply {
        text: text.ok_or_else(|| Error::new(Trouble::Lost, "an answer without words"))?,
        remember: form.remember.unwrap_or_default(),
        forget: forget.filter_map(|n| n.try_into().ok()).collect(),
        act,
        ..Reply::default()
    };
    for action in form.actions {
        action.sort_into(&mut reply).ok_or_else(wrong)?;
    }
    Ok(reply)
}

fn refusal(answer: &Answer) -> Error {
    #[derive(Default, Deserialize)]
    struct Body {
        error: Reason,
    }
    #[derive(Default, Deserialize)]
    struct Reason {
        #[serde(default)]
        r#type: String,
        details: Option<Details>,
    }
    #[derive(Deserialize)]
    struct Details {
        error_code: Option<String>,
    }

    // What stands between here and the service may answer with a page instead
    let body: Body = serde_json::from_str(&answer.body).unwrap_or_default();
    let kind = body.error.r#type;
    let code = body.error.details.and_then(|details| details.error_code);
    let code = code.unwrap_or_default();
    let trouble = match answer.status {
        _ if kind == "billing_error" || code == "enforced_spend_limit_reached" => Trouble::NoCredit,
        402 => Trouble::NoCredit,
        // 404 means that this account may not use the model
        401 | 403 | 404 => Trouble::BadKey,
        429 => Trouble::TooFast,
        500.. => Trouble::Busy,
        _ => Trouble::Lost,
    };
    let reason = format!("Claude answered {} {kind} {code}", answer.status);
    Error::new(trouble, reason.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use peekoro_core::chat::{Personality, Sight, Talk};
    use peekoro_core::memory::Notes;

    fn told(status: u16, body: &str) -> Result<String, Trouble> {
        let body = body.to_owned();
        let read = read(&Answer { status, body }, false, &mut Spent::default());
        read.map(|reply| reply.text).map_err(|error| error.trouble)
    }

    /// Otherwise Claude cannot choose the action any more once it has begun to write one.
    #[test]
    fn every_action_begins_with_its_name() {
        for remembers in [false, true] {
            let schema = schema(remembers);
            let actions = &schema["properties"]["actions"]["items"]["anyOf"];
            for action in actions.as_array().unwrap() {
                let written = action["properties"].to_string();
                assert!(written.starts_with("{\"action\":"), "{written}");
                let first = action["required"][0].as_str();
                assert_eq!(first, Some("action"));
            }
        }
    }

    fn question(talk: &Talk) -> Question {
        let personality = Personality::default();
        talk.ask("Naber \"Peeko\"?", personality, &Sight::default(), None)
            .unwrap()
    }

    #[test]
    fn asks_the_way_the_service_expects() {
        let mut talk = Talk::default();
        talk.answered("Selam", "Selam!", None);
        let request: serde_json::Value = serde_json::from_str(&request(&question(&talk))).unwrap();
        let expected = json!([
            {"role": "user", "content": "Selam"},
            {"role": "assistant", "content": "Selam!"},
            {"role": "user", "content": "Naber \"Peeko\"?"},
        ]);
        assert_eq!(request["messages"], expected);
        assert_eq!(request["model"], MODEL);
        let system = request["system"].as_array().unwrap();
        assert!(
            system[0]["text"]
                .as_str()
                .unwrap()
                .contains("You are Peeko")
        );
        assert_eq!(request["output_config"]["effort"], "low");
    }

    fn remembering(notes: &str) -> Value {
        let notes = Notes::parse(notes);
        let sight = Sight::default();
        let question = Talk::default().ask("Hi", Personality::default(), &sight, Some(&notes));
        serde_json::from_str(&request(&question.unwrap())).unwrap()
    }

    #[test]
    fn what_changes_all_the_time_is_not_kept_in_the_cache() {
        let forgetful: Value = serde_json::from_str(&request(&question(&Talk::default()))).unwrap();
        for (request, kept) in [(forgetful, 1), (remembering("Adı Deniz"), 2)] {
            let system = request["system"].as_array().unwrap();
            assert_eq!(system.len(), kept + 1);
            let (last, first) = system.split_last().unwrap();
            assert!(
                first
                    .iter()
                    .all(|b| b["cache_control"]["type"] == "ephemeral")
            );
            assert!(last.get("cache_control").is_none());
            assert!(last["text"].as_str().unwrap().contains("What you see"));
        }
    }

    #[test]
    fn asks_for_notes_only_if_it_may_remember() {
        let request = remembering("Adı Deniz");
        assert!(
            request["system"][1]["text"]
                .as_str()
                .unwrap()
                .contains("Adı Deniz")
        );
        let fields = |request: &Value| {
            let format = &request["output_config"]["format"];
            assert_eq!(format["type"], "json_schema");
            let fields = format["schema"]["properties"].as_object().unwrap();
            fields.keys().cloned().collect::<Vec<_>>()
        };
        assert_eq!(
            fields(&request),
            ["act", "actions", "answer", "forget", "remember"]
        );
        let forgetful = serde_json::from_str(&super::request(&question(&Talk::default())));
        // What it does comes first, so that the answer can say so
        assert_eq!(fields(&forgetful.unwrap()), ["act", "actions", "answer"]);
    }

    #[test]
    fn the_form_is_one_the_service_takes() {
        fn check(form: &Value) {
            // It refuses a form in which these do not match
            let names = form["properties"].as_object().unwrap().len();
            assert_eq!(form["required"].as_array().unwrap().len(), names);
            assert_eq!(form["additionalProperties"], false);
        }
        let schema = schema(true);
        check(&schema);
        let actions = &schema["properties"]["actions"]["items"]["anyOf"];
        for action in actions.as_array().unwrap() {
            check(action);
            // Whatever fits the form has to be understood
            let mut made = json!({});
            for (name, field) in action["properties"].as_object().unwrap() {
                made[name] = match (&field["const"], field["type"].as_str()) {
                    (Value::String(name), _) => json!(name),
                    (_, Some("integer")) => json!(1),
                    (_, Some("number")) => json!(1.5),
                    (_, Some("array")) => json!([field["items"]["enum"][0]]),
                    _ => json!("x"),
                };
            }
            assert!(
                serde_json::from_value::<Action>(made.clone()).is_ok(),
                "{made}"
            );
        }
    }

    #[test]
    fn takes_the_wishes_out_of_the_answer() {
        let told = |actions: &str| {
            let text = format!(r#"{{"act":"none","actions":{actions},"answer":"Kurdum."}}"#);
            let body =
                json!({"content": [{"type": "text", "text": text}], "stop_reason": "end_turn"});
            let body = body.to_string();
            let answer = Answer { status: 200, body };
            read(&answer, false, &mut Spent::default())
        };
        let two =
            r#"[{"action":"countdown","seconds":300,"name":"Çay"},{"action":"pause","timer":2}]"#;
        let expected = [
            Wish::Countdown {
                seconds: 300,
                name: "Çay".into(),
            },
            Wish::Pause(2),
        ];
        assert_eq!(told(two).unwrap().wishes, expected);
        assert_eq!(told("[]").unwrap().wishes, []);
        let weekly = r#"[{"action":"repeat","days":["mon","sat"],"time":"07:30","name":""}]"#;
        let expected = Wish::Repeat {
            days: vec!["mon".into(), "sat".into()],
            time: "07:30".into(),
            name: "".into(),
        };
        assert_eq!(told(weekly).unwrap().wishes, [expected]);
        let most = told(r#"[{"action":"usage","of":"ram"}]"#).unwrap();
        assert_eq!(most.usage, Some(Part::Ram));
        let most = told(r#"[{"action":"usage","of":"igpu"}]"#).unwrap();
        assert_eq!(most.usage, Some(Part::Integrated));
        let three = r#"[{"action":"convert","amount":15,"from":"USD","to":"TRY"},{"action":"pause","timer":2},
            {"action":"convert","amount":0.5,"from":"XAU","to":"TRY"}]"#;
        let reply = told(three).unwrap();
        assert_eq!(reply.wishes, [Wish::Pause(2)]);
        let amounts: Vec<_> = reply.conversions.iter().map(|c| c.amount).collect();
        assert_eq!(
            amounts,
            [15.0, 0.5],
            "in the order of their places in the text"
        );
        // Nothing of an answer is used if a part of it is something else
        for other in [
            r#"[{"action":"countdown","seconds":300,"name":""},{"action":"run","command":"ls"}]"#,
            r#"[{"action":"countdown","seconds":"300","name":""}]"#,
            r#"[{"action":"pause"}]"#,
            r#""countdown""#,
        ] {
            assert_eq!(told(other).unwrap_err().trouble, Trouble::Lost, "{other}");
        }
    }

    /// Whatever stands in the form has to be explained, or Claude guesses what it is for.
    #[test]
    fn every_action_and_every_name_in_it_is_explained() {
        let character = question(&Talk::default()).character;
        let schema = schema(true);
        let actions = &schema["properties"]["actions"]["items"]["anyOf"];
        for action in actions.as_array().unwrap() {
            let fields = action["properties"].as_object().unwrap();
            let name = fields["action"]["const"].as_str().unwrap();
            let line = character.lines().find(|line| {
                let names = line
                    .strip_prefix("- ")
                    .and_then(|line| line.split_once(": "));
                names.is_some_and(|(names, _)| names.split(", ").any(|known| known == name))
            });
            let line = line.unwrap_or_else(|| panic!("{name}"));
            let names = fields.values().filter_map(|field| field["enum"].as_array());
            for value in names.flatten().filter_map(Value::as_str) {
                let known = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
                assert!(
                    line.split(known).any(|word| word == value),
                    "{name} {value}"
                );
            }
        }
    }

    #[test]
    fn takes_music_looks_and_the_computer_out_of_the_answer() {
        let told = |actions: Value| {
            let text = json!({"act": "none", "actions": actions, "answer": "Hop!"}).to_string();
            let body =
                json!({"content": [{"type": "text", "text": text}], "stop_reason": "end_turn"});
            let body = body.to_string();
            let answer = Answer { status: 200, body };
            read(&answer, false, &mut Spent::default()).map_err(|error| error.trouble)
        };
        let reply = told(json!([
            {"action": "music", "press": "next"},
            {"action": "volume", "percent": 30},
            {"action": "wear", "thing": "crown"},
            {"action": "take_off", "place": "neck"},
            {"action": "colour", "to": "mint"},
            {"action": "computer", "press": "lock"},
            {"action": "quiet", "minutes": 60},
            {"action": "brightness", "percent": 40},
            {"action": "loudness", "percent": 20},
        ]));
        let reply = reply.unwrap();
        assert_eq!(reply.orders, [Order::Next, Order::Volume(30)]);
        let changes = [
            Restyle::wear("crown").unwrap(),
            Restyle::take_off("neck")[0],
            Restyle::colour("mint").unwrap(),
        ];
        assert_eq!(reply.changes, changes);
        let deeds = [
            Deed::Lock,
            Deed::Quiet(60),
            Deed::Brightness(Level::At(40)),
            Deed::Volume(Level::At(20)),
        ];
        assert_eq!(reply.deeds, deeds);
        for other in [
            json!({"action": "music", "press": "stop"}),
            json!({"action": "wear", "thing": "none"}),
            json!({"action": "take_off", "place": "wears_head"}),
            json!({"action": "theme", "to": "mint"}),
            json!({"action": "budget", "to": "none"}),
            json!({"action": "computer", "press": "shutdown"}),
        ] {
            assert_eq!(told(json!([other])), Err(Trouble::Lost), "{other}");
        }
    }

    #[test]
    fn takes_only_acts_from_the_list() {
        let told = |act: &str| {
            let text = json!({"act": act, "actions": [], "answer": "Hop!"}).to_string();
            let body =
                json!({"content": [{"type": "text", "text": text}], "stop_reason": "end_turn"});
            let body = body.to_string();
            let answer = Answer { status: 200, body };
            let reply = read(&answer, false, &mut Spent::default());
            reply.map(|reply| reply.act).map_err(|error| error.trouble)
        };
        let schema = schema(false);
        let names = schema["properties"]["act"]["enum"].as_array().unwrap();
        assert_eq!(names.len(), SHOWS.len() + 1);
        for name in names {
            let name = name.as_str().unwrap();
            assert_eq!(told(name).unwrap().is_none(), name == STILL, "{name}");
        }
        // These would bring shells or pass for news
        for other in [
            "shell", "bloom", "rain", "work", "rise", "music", "Chase", "",
        ] {
            assert_eq!(told(other), Err(Trouble::Lost), "{other}");
        }
    }

    #[test]
    fn counts_what_an_answer_costs() {
        let spent = Spent {
            input_tokens: 1000,
            cache_creation_input_tokens: 100,
            cache_read_input_tokens: 2000,
            output_tokens: 50,
            server_tool_use: None,
        };
        assert_eq!(spent.micros(), 2000 + 250 + 200 + 500);
        let once = Spent {
            cache_read_input_tokens: 1,
            ..Spent::default()
        };
        assert_eq!(once.micros(), 1, "never for nothing");
        let body = json!({"content": [], "stop_reason": "refusal", "usage": {"output_tokens": 5}});
        let body = body.to_string();
        let mut all = spent;
        assert!(read(&Answer { status: 200, body }, false, &mut all).is_err());
        assert_eq!(all.output_tokens, 55, "a useless one has its price too");
    }

    fn page(url: &str) -> Value {
        json!({"type": "web_search_result", "url": url, "title": "x", "encrypted_content": "x"})
    }

    fn looked_up(content: Value, stop: &str) -> (Result<Finding, Trouble>, Spent) {
        let usage = json!({"input_tokens": 9000, "output_tokens": 100,
            "server_tool_use": {"web_search_requests": 2, "web_fetch_requests": 0}});
        let body = json!({"content": content, "stop_reason": stop, "usage": usage}).to_string();
        let mut spent = Spent::default();
        let finding = found(&Answer { status: 200, body }, &mut spent);
        (finding.map_err(|error| error.trouble), spent)
    }

    #[test]
    fn a_search_knows_nothing_and_can_do_nothing_else() {
        let inquiry = Inquiry::new("Maç kaç kaç bitti?", "Thursday").unwrap();
        let request: Value = serde_json::from_str(&search(&inquiry)).unwrap();
        let expected = json!([{"role": "user", "content": "Maç kaç kaç bitti?"}]);
        assert_eq!(request["messages"], expected);
        assert_eq!(request["tools"].as_array().unwrap().len(), 1);
        assert_eq!(request["tools"][0]["max_uses"], 2);
        assert!(request.get("fallbacks").is_none());
        assert!(request["output_config"].get("format").is_none());
    }

    #[test]
    fn keeps_what_was_found_and_where() {
        let result = |pages: Value| json!({"type": "web_search_tool_result", "content": pages});
        let cited = |text: &str, url: &str| {
            json!({"type": "text", "text": text,
                "citations": [{"type": "web_search_result_location", "url": url}]})
        };
        let content = json!([
            {"type": "text", "text": "Bakıyorum."},
            {"type": "server_tool_use", "name": "web_search", "input": {"query": "maç"}},
            result(json!([page("https://a.com/1"), page("http://b.com/")])),
            {"type": "thinking", "thinking": ""},
            result(json!({"type": "web_search_tool_result_error", "error_code": "unavailable"})),
            {"type": "text", "text": "Maç ", "citations": null},
            cited("2-1 bitti", "https://a.com/1"),
            cited(" dün", "https://made-up.com/"),
            cited(".", "http://b.com/"),
        ]);
        let (finding, spent) = looked_up(content.clone(), "end_turn");
        let finding = finding.unwrap();
        assert_eq!(finding.said, "Maç 2-1 bitti dün.");
        assert_eq!(finding.sources, [Source::new("https://a.com/1").unwrap()]);
        assert_eq!(spent.micros(), 18_000 + 1000 + 20_000, "searches cost too");

        assert_eq!(
            looked_up(content.clone(), "refusal").0,
            Err(Trouble::Refused)
        );
        assert_eq!(looked_up(content, "pause_turn").0, Err(Trouble::Lost));
        let from_memory = json!([{"type": "text", "text": "Sanırım 2-1."}]);
        assert_eq!(looked_up(from_memory, "end_turn").0, Err(Trouble::Lost));
    }

    #[test]
    fn says_when_the_account_may_not_search() {
        let told = |status, body: &str| {
            let body = body.to_owned();
            let finding = found(&Answer { status, body }, &mut Spent::default());
            finding.unwrap_err().trouble
        };
        let off =
            r#"{"error":{"type":"invalid_request_error","message":"Web search is not enabled"}}"#;
        assert_eq!(told(400, off), Trouble::NoWeb);
        assert_eq!(told(400, "{}"), Trouble::Lost);
        assert_eq!(told(529, "{}"), Trouble::Busy);
    }

    #[test]
    fn takes_the_notes_apart_from_the_words() {
        let told = |text: &str, stop: &str| {
            let body = json!({
                "content": [{"type": "thinking", "thinking": ""}, {"type": "text", "text": text}],
                "stop_reason": stop,
                "usage": {"input_tokens": 7, "cache_read_input_tokens": 1800, "output_tokens": 30},
            });
            let body = body.to_string();
            let mut spent = Spent::default();
            let reply = read(&Answer { status: 200, body }, true, &mut spent);
            reply
                .map(|reply| (reply, spent))
                .map_err(|error| error.trouble)
        };
        let good = r#"{"act":"none","actions":[],"answer":" Memnun oldum. ","remember":["Adı Deniz"],"forget":[2,-1]}"#;
        let (reply, spent) = told(good, "end_turn").unwrap();
        assert_eq!(reply.text, "Memnun oldum.");
        assert_eq!(
            (reply.remember, reply.forget),
            (vec!["Adı Deniz".into()], vec![2])
        );
        assert_eq!(
            (spent.input_tokens, spent.cache_read_input_tokens),
            (7, 1800)
        );
        assert_eq!(spent.cache_creation_input_tokens, 0);

        // Raw JSON must never end up in the bubble
        let silent = r#"{"act":"none","actions":[],"answer":"","remember":[],"forget":[]}"#;
        for text in [
            silent,
            "Memnun oldum.",
            r#"{"answer":"Mem"#,
            r#"{"answer":"Hi"}"#,
            r#"{"act":"none","actions":[],"answer":"Hi"}"#,
            "",
        ] {
            assert_eq!(told(text, "end_turn"), Err(Trouble::Lost), "{text}");
        }
        assert_eq!(told(good, "max_tokens"), Err(Trouble::Lost));
        assert_eq!(told(good, "refusal"), Err(Trouble::Refused));
        assert_eq!(told("", "schema_enforcement_failed"), Err(Trouble::Lost));
    }

    #[test]
    fn takes_the_words_and_leaves_the_thoughts() {
        let body = r#"{"type":"message","content":[
            {"type":"thinking","thinking":"","signature":"x"},
            {"type":"something_new","value":1},
            {"type":"text","text":"{\"act\":\"none\",\"actions\":[],\"answer\":\"İyiyim."},
            {"type":"text","text":" Sen?\"}"}],
            "stop_reason":"end_turn","usage":{"output_tokens":9}}"#;
        assert_eq!(told(200, body), Ok("İyiyim. Sen?".into()));
    }

    #[test]
    fn an_answer_without_words_is_no_answer() {
        let refused = r#"{"content":[{"type":"text","text":"I"}],"stop_reason":"refusal"}"#;
        assert_eq!(told(200, refused), Err(Trouble::Refused));
        let thinking = r#"{"content":[{"type":"thinking"}],"stop_reason":"max_tokens"}"#;
        for body in [thinking, r#"{"content":[]}"#, "", "<html>", "{}"] {
            assert_eq!(told(200, body), Err(Trouble::Lost), "{body}");
        }
    }

    #[test]
    fn knows_why_it_was_turned_away() {
        let error = |kind| format!(r#"{{"type":"error","error":{{"type":"{kind}"}}}}"#);
        let cases = [
            (400, "invalid_request_error", Trouble::Lost),
            (401, "authentication_error", Trouble::BadKey),
            (402, "billing_error", Trouble::NoCredit),
            (400, "billing_error", Trouble::NoCredit),
            (403, "permission_error", Trouble::BadKey),
            (404, "not_found_error", Trouble::BadKey),
            (429, "rate_limit_error", Trouble::TooFast),
            (500, "api_error", Trouble::Busy),
            (529, "overloaded_error", Trouble::Busy),
        ];
        for (status, kind, trouble) in cases {
            assert_eq!(told(status, &error(kind)), Err(trouble), "{status} {kind}");
        }
        let capped = r#"{"error":{"type":"rate_limit_error","message":"no",
            "details":{"error_code":"enforced_spend_limit_reached"}}}"#;
        assert_eq!(told(429, capped), Err(Trouble::NoCredit));
        assert_eq!(told(502, "<html>Bad gateway"), Err(Trouble::Busy));
        assert_eq!(told(307, ""), Err(Trouble::Lost));
    }

    #[test]
    fn tries_again_only_when_the_service_is_busy() {
        let tries = |trouble| {
            let mut tries = 0;
            let answer = patiently(Duration::ZERO, || {
                tries += 1;
                match tries {
                    1 => Err(Error::new(trouble, "")),
                    _ => Ok("Hi"),
                }
            });
            (tries, answer.map_err(|error| error.trouble))
        };
        assert_eq!(tries(Trouble::Busy), (2, Ok("Hi")));
        assert_eq!(tries(Trouble::TooFast), (1, Err(Trouble::TooFast)));
        assert_eq!(tries(Trouble::Offline), (1, Err(Trouble::Offline)));
    }

    #[test]
    #[ignore = "needs the internet"]
    fn the_service_turns_a_wrong_key_away() {
        let key = Key::new("wrong").unwrap();
        let error = answer(&key, &question(&Talk::default())).0.unwrap_err();
        println!("{error}");
        assert_eq!(error.trouble, Trouble::BadKey);
    }
}
