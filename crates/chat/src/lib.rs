//! Lets Claude answer as Peeko, with the key of the user's own account. Another service only has to
//! offer the same function. The interface: <https://platform.claude.com/docs/en/api/messages>

use std::time::Duration;
use std::{fmt, thread};

use peekoro_core::chat::{Question, Speaker, Trouble, tidy};
use peekoro_web::Answer;
use serde::Deserialize;
use serde_json::json;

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
}

impl Error {
    fn new(trouble: Trouble, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        Self { trouble, reason }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

impl std::error::Error for Error {}

/// Blocks until Peeko has an answer.
pub fn answer(key: &Key, question: &Question) -> Result<String, Error> {
    let headers = [
        ("x-api-key", key.secret()),
        ("anthropic-version", VERSION),
        ("anthropic-beta", FALLBACK),
    ];
    let request = request(question);
    patiently(BREATH, || {
        let answer = peekoro_web::post(MESSAGES, &headers, &request, PATIENCE);
        read(&answer.map_err(|error| Error::new(Trouble::Offline, error.to_string()))?)
    })
}

/// Tries once more when the service has a problem, which is often over a moment later.
fn patiently(
    breath: Duration,
    mut ask: impl FnMut() -> Result<String, Error>,
) -> Result<String, Error> {
    match ask() {
        Err(error) if error.trouble == Trouble::Busy => {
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
    json!({
        "model": MODEL,
        "max_tokens": MOST_TOKENS,
        // A chat needs no deep thoughts, and they would take time and money
        "output_config": {"effort": "low"},
        "fallbacks": "default",
        "system": question.system,
        "messages": messages,
    })
    .to_string()
}

fn read(answer: &Answer) -> Result<String, Error> {
    if answer.status != 200 {
        return Err(refusal(answer));
    }

    #[derive(Deserialize)]
    struct Message {
        content: Vec<Block>,
        stop_reason: Option<String>,
    }
    #[derive(Deserialize)]
    struct Block {
        r#type: String,
        #[serde(default)]
        text: String,
    }

    let message: Message = serde_json::from_str(&answer.body)
        .map_err(|_| Error::new(Trouble::Lost, "unexpected answer"))?;
    if message.stop_reason.as_deref() == Some("refusal") {
        return Err(Error::new(Trouble::Refused, "the model refused"));
    }
    let texts = message.content.into_iter().filter(|b| b.r#type == "text");
    let text: String = texts.map(|block| block.text).collect();
    tidy(&text).ok_or_else(|| Error::new(Trouble::Lost, "an answer without words"))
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

    fn told(status: u16, body: &str) -> Result<String, Trouble> {
        let body = body.to_owned();
        read(&Answer { status, body }).map_err(|error| error.trouble)
    }

    fn question(talk: &Talk) -> Question {
        let personality = Personality::default();
        talk.ask("Naber \"Peeko\"?", personality, &Sight::default())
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
        assert!(
            request["system"]
                .as_str()
                .unwrap()
                .contains("You are Peeko")
        );
    }

    #[test]
    fn takes_the_words_and_leaves_the_thoughts() {
        let body = r#"{"type":"message","content":[
            {"type":"thinking","thinking":"","signature":"x"},
            {"type":"something_new","value":1},
            {"type":"text","text":"İyiyim."},{"type":"text","text":" Sen?"}],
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
                    _ => Ok("Hi".into()),
                }
            });
            (tries, answer.map_err(|error| error.trouble))
        };
        assert_eq!(tries(Trouble::Busy), (2, Ok("Hi".into())));
        assert_eq!(tries(Trouble::TooFast), (1, Err(Trouble::TooFast)));
        assert_eq!(tries(Trouble::Offline), (1, Err(Trouble::Offline)));
    }

    #[test]
    #[ignore = "needs the internet"]
    fn the_service_turns_a_wrong_key_away() {
        let key = Key::new("wrong").unwrap();
        let error = answer(&key, &question(&Talk::default())).unwrap_err();
        println!("{error}");
        assert_eq!(error.trouble, Trouble::BadKey);
    }
}
