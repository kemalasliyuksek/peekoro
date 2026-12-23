//! Asks services on the internet. They get to know nothing but the question.

use std::fmt;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(15);
/// The answers have a few kilobytes.
const LONGEST: u64 = 256 * 1024;

#[derive(Debug)]
pub enum Error {
    /// No connection, or the service refused.
    Unreachable(Box<ureq::Error>),
    /// The answer makes no sense.
    Unclear,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Unreachable(error) => write!(f, "{error}"),
            Error::Unclear => write!(f, "unexpected answer"),
        }
    }
}

impl std::error::Error for Error {}

/// Blocks until the answer is there.
pub fn get(url: &str, query: &[(&str, &str)]) -> Result<String, Error> {
    let unreachable = |error| Error::Unreachable(Box::new(error));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .https_only(true)
        .user_agent(concat!("Peekoro/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let request = agent.get(url).query_pairs(query.iter().copied());
    let mut response = request.call().map_err(unreachable)?;
    let body = response.body_mut().with_config().limit(LONGEST);
    body.read_to_string().map_err(unreachable)
}
