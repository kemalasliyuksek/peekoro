//! Keeps the key of the user's account where the system keeps passwords: KWallet or GNOME's
//! keyring, the keychain of macOS, or the credentials of Windows. It is never written elsewhere.
//!
//! All of this can block for as long as the system asks the user to unlock the store.

use std::fmt;

use keyring::Entry;
use peekoro_core::chat::Trouble;

use crate::Error;

const SERVICE: &str = "peekoro";
const ACCOUNT: &str = "claude";

#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    /// Nothing if this cannot be a key, such as a whole sentence. Only Claude knows the rest.
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let fits = !text.is_empty() && text.chars().all(|c| c.is_ascii_graphic());
        fits.then(|| Self(text.to_owned()))
    }

    pub(crate) fn secret(&self) -> &str {
        &self.0
    }
}

/// So that it never ends up in a log.
impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Key(..)")
    }
}

fn no_wallet(error: keyring::Error) -> Error {
    let reason = match Entry::store_status() {
        Err(reason) => reason.to_string(),
        Ok(()) => error.to_string(),
    };
    Error::new(Trouble::NoWallet, reason)
}

pub fn load() -> Result<Key, Error> {
    load_from(SERVICE)
}

/// Takes the place of an older one.
pub fn save(key: &Key) -> Result<(), Error> {
    save_to(SERVICE, key)
}

/// Fine if there is none.
pub fn forget() -> Result<(), Error> {
    forget_in(SERVICE)
}

fn load_from(service: &str) -> Result<Key, Error> {
    let found = Entry::new(service, ACCOUNT).and_then(|entry| entry.get_password());
    let none = || Error::new(Trouble::NoKey, "no key is stored");
    match found {
        Ok(text) => Key::new(&text).ok_or_else(none),
        Err(keyring::Error::NoEntry) => Err(none()),
        Err(error) => Err(no_wallet(error)),
    }
}

fn save_to(service: &str, key: &Key) -> Result<(), Error> {
    let entry = Entry::new(service, ACCOUNT).map_err(no_wallet)?;
    entry.set_password(key.secret()).map_err(no_wallet)
}

fn forget_in(service: &str) -> Result<(), Error> {
    let entry = Entry::new(service, ACCOUNT).map_err(no_wallet)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(no_wallet(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_what_can_be_a_key() {
        assert_eq!(Key::new(" sk-ant-1_a\n").unwrap().secret(), "sk-ant-1_a");
        for text in ["", "  ", "two words", "a\nb: c", "anahtarım"] {
            assert_eq!(Key::new(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_key_never_shows() {
        let key = Key::new("sk-ant-secret").unwrap();
        assert!(!format!("{key:?}").contains("secret"));
    }

    #[test]
    #[ignore = "writes to the system's password store"]
    fn the_store_keeps_replaces_and_forgets() {
        let service = "peekoro-test";
        let trouble = |result: Result<Key, Error>| result.unwrap_err().trouble;
        forget_in(service).unwrap();
        assert_eq!(trouble(load_from(service)), Trouble::NoKey);
        for text in ["first", "second"] {
            let key = Key::new(text).unwrap();
            save_to(service, &key).unwrap();
            assert_eq!(load_from(service).unwrap(), key);
        }
        forget_in(service).unwrap();
        forget_in(service).unwrap();
        assert_eq!(trouble(load_from(service)), Trouble::NoKey);
    }
}
