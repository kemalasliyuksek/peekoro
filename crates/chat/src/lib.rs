//! Lets Claude answer as Peeko, with the key of the user's own account. Another service only has to
//! offer the same function. The interface: <https://platform.claude.com/docs/en/api/messages>

use std::time::Duration;
use std::{fmt, thread};

use peekoro_core::chat::{Question, Reply, Speaker, Trouble, tidy};
use peekoro_core::rates::Conversion;
use peekoro_core::timers::Wish;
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
        tenths.into_iter().fold(0, u64::saturating_add).div_ceil(10)
    }

    fn add(&mut self, other: Spent) {
        self.input_tokens += other.input_tokens;
        self.cache_creation_input_tokens += other.cache_creation_input_tokens;
        self.cache_read_input_tokens += other.cache_read_input_tokens;
        self.output_tokens += other.output_tokens;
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

/// An answer together with what to do and what to remember. `persona/actions.md` and
/// `persona/remembers.md` explain it. What an answer can bring about ends here: there is nothing
/// else it could ask for.
fn schema(remembers: bool) -> Value {
    let (text, number) = (json!({"type": "string"}), json!({"type": "integer"}));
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
        action("stopwatch", &[("name", &text)]),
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
    ];
    let mut fields = json!({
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
#[serde(tag = "action", rename_all = "lowercase")]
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
    Stopwatch {
        name: String,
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
}

impl Action {
    fn sort_into(self, reply: &mut Reply) {
        let wish = match self {
            Action::Countdown { seconds, name } => Wish::Countdown { seconds, name },
            Action::Alarm { date, time, name } => Wish::Alarm { date, time, name },
            Action::Stopwatch { name } => Wish::Stopwatch { name },
            Action::Extend { timer, seconds } => Wish::Extend { timer, seconds },
            Action::Pause { timer } => Wish::Pause(timer),
            Action::Resume { timer } => Wish::Resume(timer),
            Action::Lap { timer } => Wish::Lap(timer),
            Action::Remove { timer } => Wish::Remove(timer),
            Action::Convert { amount, from, to } => {
                reply.conversions.push(Conversion { amount, from, to });
                return;
            }
            Action::Open { app } => {
                reply.apps.open.push(app);
                return;
            }
            Action::Apps {} => {
                reply.apps.list = true;
                return;
            }
        };
        reply.wishes.push(wish);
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
    let text = tidy(&form.answer);
    let forget = form.forget.unwrap_or_default().into_iter();
    let mut reply = Reply {
        text: text.ok_or_else(|| Error::new(Trouble::Lost, "an answer without words"))?,
        remember: form.remember.unwrap_or_default(),
        forget: forget.filter_map(|n| n.try_into().ok()).collect(),
        ..Reply::default()
    };
    for action in form.actions {
        action.sort_into(&mut reply);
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
        talk.answered("Selam", "Selam!");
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
            ["actions", "answer", "forget", "remember"]
        );
        let forgetful = serde_json::from_str(&super::request(&question(&Talk::default())));
        // What it does comes first, so that the answer can say so
        assert_eq!(fields(&forgetful.unwrap()), ["actions", "answer"]);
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
            let text = format!(r#"{{"actions":{actions},"answer":"Kurdum."}}"#);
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

    #[test]
    fn counts_what_an_answer_costs() {
        let spent = Spent {
            input_tokens: 1000,
            cache_creation_input_tokens: 100,
            cache_read_input_tokens: 2000,
            output_tokens: 50,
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
        let good =
            r#"{"actions":[],"answer":" Memnun oldum. ","remember":["Adı Deniz"],"forget":[2,-1]}"#;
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
        let silent = r#"{"actions":[],"answer":"","remember":[],"forget":[]}"#;
        for text in [
            silent,
            "Memnun oldum.",
            r#"{"answer":"Mem"#,
            r#"{"answer":"Hi"}"#,
            r#"{"actions":[],"answer":"Hi"}"#,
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
            {"type":"text","text":"{\"actions\":[],\"answer\":\"İyiyim."},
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
