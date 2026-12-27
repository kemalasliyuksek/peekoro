//! Asks services on the internet. They get to know nothing but the question.

use std::fmt;
use std::time::Duration;

use ureq::config::ConfigBuilder;
use ureq::typestate::AgentScope;

const TIMEOUT: Duration = Duration::from_secs(15);
/// The answers have a few kilobytes.
const LONGEST: u64 = 256 * 1024;
/// Unless whole pages from the web are in them.
const LONGEST_POST: u64 = 8 * 1024 * 1024;

#[derive(Debug)]
pub enum Error {
    /// The service is there, but does not answer this question. The number is that of HTTP.
    Refused(u16),
    /// No connection.
    Unreachable(Box<ureq::Error>),
    /// The answer makes no sense.
    Unclear,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Refused(status) => write!(f, "refused with status {status}"),
            Error::Unreachable(error) => write!(f, "{error}"),
            Error::Unclear => write!(f, "unexpected answer"),
        }
    }
}

impl std::error::Error for Error {}

fn config(patience: Duration) -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder()
        .timeout_global(Some(patience))
        .https_only(true)
        .user_agent(concat!("Peekoro/", env!("CARGO_PKG_VERSION")))
}

/// Blocks until the answer is there.
pub fn get(url: &str, query: &[(&str, &str)]) -> Result<String, Error> {
    ask(config(TIMEOUT), url, query)
}

fn ask(
    config: ConfigBuilder<AgentScope>,
    url: &str,
    query: &[(&str, &str)],
) -> Result<String, Error> {
    let unreachable = |error| match error {
        ureq::Error::StatusCode(status) => Error::Refused(status),
        error => Error::Unreachable(Box::new(error)),
    };
    let agent = config.build().new_agent();
    let request = agent.get(url).query_pairs(query.iter().copied());
    let mut response = request.call().map_err(unreachable)?;
    let body = response.body_mut().with_config().limit(LONGEST);
    body.read_to_string().map_err(unreachable)
}

/// An answer of any kind, because a service explains in it why it refuses.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

/// Sends JSON. Blocks until the answer is there, for `patience` at most.
pub fn post(
    url: &str,
    headers: &[(&str, &str)],
    json: &str,
    patience: Duration,
) -> Result<Answer, Error> {
    send(config(patience), url, headers, json)
}

fn send(
    config: ConfigBuilder<AgentScope>,
    url: &str,
    headers: &[(&str, &str)],
    json: &str,
) -> Result<Answer, Error> {
    let unreachable = |error| Error::Unreachable(Box::new(error));
    let agent = config
        .http_status_as_error(false)
        // A redirect would take the headers along, and there may be a key in them
        .max_redirects(0)
        .build()
        .new_agent();
    let mut request = agent.post(url).header("content-type", "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut response = request.send(json).map_err(unreachable)?;
    let status = response.status().as_u16();
    let body = response.body_mut().with_config().limit(LONGEST_POST);
    let body = body.read_to_string().map_err(unreachable)?;
    Ok(Answer { status, body })
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    use super::*;

    /// Without encryption, which only a server on this computer may do.
    fn local(patience: Duration) -> ConfigBuilder<AgentScope> {
        config(patience).https_only(false).proxy(None)
    }

    /// Answers once and gives back what it was asked. Says nothing at all without an answer.
    fn server(answer: Option<&'static str>) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let asked = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = String::new();
            let mut part = [0; 1024];
            while !asked.ends_with('}') && !asked.ends_with("\r\n\r\n") {
                let read = stream.read(&mut part).unwrap();
                asked.push_str(std::str::from_utf8(&part[..read]).unwrap());
            }
            match answer {
                Some(answer) => stream.write_all(answer.as_bytes()).unwrap(),
                None => thread::sleep(Duration::from_millis(500)),
            }
            asked
        });
        (url, asked)
    }

    const SOON: Duration = Duration::from_secs(5);

    #[test]
    fn a_question_that_is_refused_is_not_a_missing_connection() {
        let answer = "HTTP/1.1 422 Unprocessable\r\ncontent-length: 2\r\n\r\n{}";
        let (url, asked) = server(Some(answer));
        let refused = ask(local(SOON), &url, &[("quotes", "BTC,TRY")]);
        assert!(matches!(refused, Err(Error::Refused(422))), "{refused:?}");
        assert!(asked.join().unwrap().starts_with("GET /?quotes=BTC"));
    }

    #[test]
    fn a_refusal_keeps_its_reason() {
        let answer = "HTTP/1.1 401 Unauthorized\r\ncontent-length: 7\r\n\r\n{\"a\":1}";
        let (url, asked) = server(Some(answer));
        let answer = send(local(SOON), &url, &[("x-api-key", "abc")], "{}").unwrap();
        assert_eq!(answer.status, 401);
        assert_eq!(answer.body, r#"{"a":1}"#);
        let asked = asked.join().unwrap().to_ascii_lowercase();
        assert!(asked.contains("x-api-key: abc\r\n"), "{asked}");
        assert!(
            asked.contains("content-type: application/json\r\n"),
            "{asked}"
        );
    }

    #[test]
    fn never_follows_a_redirect() {
        let answer =
            "HTTP/1.1 307 Elsewhere\r\nlocation: http://127.0.0.1:1/\r\ncontent-length: 0\r\n\r\n";
        let (url, _) = server(Some(answer));
        assert_eq!(send(local(SOON), &url, &[], "{}").unwrap().status, 307);
    }

    #[test]
    fn gives_up_when_nobody_answers() {
        let nobody = send(local(SOON), "http://127.0.0.1:1/", &[], "{}");
        assert!(matches!(nobody, Err(Error::Unreachable(_))));
        let (url, _asked) = server(None);
        let late = send(local(Duration::from_millis(100)), &url, &[], "{}");
        assert!(matches!(late, Err(Error::Unreachable(_))));
    }

    #[test]
    fn never_sends_anything_unencrypted() {
        assert!(post("http://127.0.0.1:1/", &[], "{}", SOON).is_err());
        let refused = post("http://127.0.0.1:1/", &[], "{}", SOON).unwrap_err();
        assert!(refused.to_string().contains("https"), "{refused}");
    }
}
