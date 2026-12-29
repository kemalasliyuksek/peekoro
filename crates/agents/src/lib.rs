//! Asks AI agents what they are doing. Another agent only has to offer the same functions.

pub mod antigravity;
pub mod claude;
mod command;
mod time;

use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    /// It is not installed, or not where one would look for it.
    Missing,
    Failed(io::Error),
    /// It answers that it will not, for example because nobody is signed in.
    Refused(String),
    /// The answer makes no sense.
    Unclear,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Missing => write!(f, "not installed"),
            Error::Failed(error) => write!(f, "{error}"),
            Error::Refused(reason) => write!(f, "{reason}"),
            Error::Unclear => write!(f, "unexpected answer"),
        }
    }
}

impl std::error::Error for Error {}
