//! Looking something up on the web when the user asks for it in a chat. It is a question of its
//! own: whoever reads the pages learns nothing about the user, and can do nothing on the computer.

use crate::apps::{Card, Kind, Press, Row};
use crate::chat::LONGEST_QUESTION;

const RULES: &str = include_str!("../persona/research.md");
/// For one question.
pub const MOST_SEARCHES: u32 = 2;
/// Rows of the card.
const SHOWN: usize = 4;
const LONGEST_ADDRESS: usize = 2000;
/// In the icon theme.
const ICON: &str = "internet-web-browser";

/// All that is sent away for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inquiry {
    pub rules: String,
    pub question: String,
}

impl Inquiry {
    /// `clock` is day and time for the user. Nothing if there is nothing to look up.
    pub fn new(question: &str, clock: &str) -> Option<Self> {
        let question: String = question.trim().chars().take(LONGEST_QUESTION).collect();
        (!question.is_empty()).then(|| Self {
            rules: format!("{}\n\nDate and time: {clock}", RULES.trim()),
            question,
        })
    }
}

/// A page that an answer is based on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    host: String,
    address: String,
}

impl Source {
    /// Only ordinary, encrypted pages on the internet. The browser will open this, so it must not be
    /// able to mean anything else, and the user has to see where it leads.
    pub fn new(address: &str) -> Option<Self> {
        let rest = address.strip_prefix("https://")?;
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let host = rest[..end].to_ascii_lowercase();
        let label = |label: &str| {
            let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
            !label.is_empty() && label.chars().all(plain)
        };
        // An address made of numbers could be a device at home
        let last = host.rsplit('.').next()?;
        let named = last.starts_with(|c: char| c.is_ascii_alphabetic());
        if !named || !host.contains('.') || !host.split('.').all(label) {
            return None;
        }
        let mut address = format!("https://{host}");
        for c in rest[end..].chars() {
            if c.is_control() || c.is_whitespace() || "\"<>\\^`{|}".contains(c) {
                return None;
            }
            if c.is_ascii() {
                address.push(c);
            } else {
                let mut bytes = [0; 4];
                for byte in c.encode_utf8(&mut bytes).bytes() {
                    address.push_str(&format!("%{byte:02X}"));
                }
            }
        }
        (address.len() <= LONGEST_ADDRESS).then_some(Self { host, address })
    }

    fn name(&self) -> &str {
        self.host.strip_prefix("www.").unwrap_or(&self.host)
    }
}

/// What came of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Finding {
    pub said: String,
    /// In the order in which the answer uses them.
    pub sources: Vec<Source>,
}

impl Finding {
    /// The sites to click on, each of them once.
    pub fn card(&self) -> Option<Card> {
        let mut rows: Vec<Row> = Vec::new();
        for source in &self.sources {
            if rows.len() < SHOWN && rows.iter().all(|row| row.name != source.name()) {
                rows.push(Row {
                    name: source.name().to_owned(),
                    icon: ICON.to_owned(),
                    press: Press::Visit(source.address.clone()),
                    ..Row::default()
                });
            }
        }
        (!rows.is_empty()).then(|| Card::new(Kind::Sources, rows))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_pages_can_be_opened() {
        let address = |text| Source::new(text).map(|source| source.address);
        for good in [
            "https://www.trthaber.com/haber/spor-1.html?a=1&b=%20#x",
            "https://tr.wikipedia.org",
            "https://xn--mnchen-3ya.de/",
        ] {
            assert_eq!(address(good).as_deref(), Some(good));
        }
        assert_eq!(
            address("https://TR.wikipedia.org/wiki/Çay").as_deref(),
            Some("https://tr.wikipedia.org/wiki/%C3%87ay")
        );
        let long = format!("https://a.com/{}", "a".repeat(LONGEST_ADDRESS));
        for bad in [
            "",
            "https://",
            "http://example.com/",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://localhost/",
            "https://192.168.1.1/",
            "https://0x7f.1/",
            "https://[::1]/",
            "https://example.com:8080/",
            "https://bank.com@evil.com/",
            "https://bank.com\\@evil.com/",
            "https://bаnk.com/",
            "https://example..com/",
            "https://example.com./",
            "https://example.com/a b",
            "https://example.com/\n",
            "https://example.com/\"x",
            &long,
        ] {
            assert_eq!(address(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_card_shows_each_site_once() {
        let sources = |addresses: &[&str]| Finding {
            said: "Evet.".into(),
            sources: addresses.iter().filter_map(|a| Source::new(a)).collect(),
        };
        assert_eq!(sources(&["http://a.com"]).card(), None);
        let all = ["https://www.a.com/1", "https://a.com/2", "https://b.org/"];
        let card = sources(&all).card().unwrap();
        let names: Vec<_> = card.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["a.com", "b.org"]);
        assert_eq!(card.rows[0].press, Press::Visit(all[0].into()));
        let many = ["a", "b", "c", "d", "e"].map(|name| format!("https://{name}.com/"));
        let many = sources(&many.each_ref().map(String::as_str));
        assert_eq!(many.card().unwrap().rows.len(), SHOWN);
    }

    #[test]
    fn sends_nothing_but_the_question_and_the_time() {
        let inquiry = Inquiry::new(" Maç kaç kaç bitti? ", "Thursday, 2026-12-24, 21:00").unwrap();
        assert_eq!(inquiry.question, "Maç kaç kaç bitti?");
        assert!(inquiry.rules.ends_with("Thursday, 2026-12-24, 21:00"));
        assert_eq!(Inquiry::new(" \n", ""), None);
    }
}
