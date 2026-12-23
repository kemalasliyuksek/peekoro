//! Asks AI agents what they are doing. Another agent only has to offer the same functions.

pub mod claude;
mod command;
mod time;

use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    /// It is not installed, or not where one would look for it.
    Missing,
    Failed(io::Error),
    /// The answer makes no sense.
    Unclear,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Missing => write!(f, "not installed"),
            Error::Failed(error) => write!(f, "{error}"),
            Error::Unclear => write!(f, "unexpected answer"),
        }
    }
}

impl std::error::Error for Error {}
