//! What AI agents are doing on this computer, and how much of their plan is used up.

use crate::acts::Act;
use crate::words::Text;

/// Percent of a limit from which it is nearly used up.
pub const LOW: u8 = 90;

/// The most important first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// It cannot go on without the user.
    Waiting,
    Working,
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    /// The folder it works in.
    pub folder: String,
    pub state: State,
    /// Its last reply is a question. It has stopped working, but it waits all the same.
    pub asks: bool,
}

impl Session {
    pub fn waits(&self) -> bool {
        self.state == State::Waiting || self.state == State::Idle && self.asks
    }
}

/// Whose plan a limit belongs to. Several have a limit of a week, for example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Claude,
    /// Google's models, as Antigravity counts them.
    Gemini,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub service: Service,
    /// `SESSION`, `WEEK` or what the service calls it.
    pub name: String,
    /// How much of it is used.
    pub percent: u8,
    /// Seconds since 1970.
    pub resets: Option<u64>,
}

/// The limits that every plan has.
pub const SESSION: &str = "session";
pub const WEEK: &str = "week";

impl Limit {
    pub fn label(&self) -> Text {
        match self.name.as_str() {
            SESSION => Text::new("limit-session"),
            WEEK => Text::new("limit-week"),
            name => Text::Exactly(name.into()),
        }
    }
}

/// Rows about Claude on the bubble's page, besides the one that counts the rest.
const ROWS: usize = 5;
const MOST_LIMITS: usize = 3;

pub fn shown_limits(limits: &[Limit]) -> &[Limit] {
    &limits[..limits.len().min(MOST_LIMITS)]
}

/// What Peeko shows about them now and then.
pub fn acts<'a>(sessions: &[Session], limits: impl IntoIterator<Item = &'a Limit>) -> Vec<Act> {
    let any = |state| sessions.iter().any(|session| session.state == state);
    let low = limits.into_iter().any(|limit| limit.percent >= LOW);
    let cases = [
        (any(State::Waiting), Act::Ask),
        (low, Act::Hungry),
        (any(State::Working), Act::Work),
    ];
    cases
        .into_iter()
        .filter_map(|(so, act)| so.then_some(act))
        .collect()
}

/// The sessions worth a row, and a line about the others if there are any.
pub fn overview<'a>(sessions: &'a [Session], limits: &[Limit]) -> (Vec<&'a Session>, Option<Text>) {
    let busy = sessions.iter().filter(|s| s.state != State::Idle || s.asks);
    let mut busy: Vec<_> = busy.collect();
    busy.sort_by_key(|session| !session.waits());
    let idle = sessions.len() - busy.len();
    let room = ROWS - shown_limits(limits).len();
    let more = busy.len().saturating_sub(room);
    busy.truncate(room);
    let (resting, working) = (idle as u64, more as u64);
    let note = match (busy.is_empty(), more, idle) {
        (true, _, 0) => Text::new("note-no_sessions"),
        (true, _, _) => Text::new("note-resting").count("idle", resting),
        (false, 0, 0) => return (busy, None),
        (false, 0, _) => Text::new("note-and_idle").count("idle", resting),
        (false, _, 0) => Text::new("note-and_busy").count("busy", working),
        (false, _, _) => Text::new("note-and_both")
            .count("busy", working)
            .count("idle", resting),
    };
    (busy, Some(note))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::{Language, Words};

    fn said(note: Option<Text>) -> String {
        note.map_or_else(String::new, |note| Words::new(Language::English).say(&note))
    }

    fn sessions(states: &[State]) -> Vec<Session> {
        let session = |(i, &state): (usize, &State)| Session {
            id: i.to_string(),
            folder: format!("project-{i}"),
            state,
            asks: false,
        };
        states.iter().enumerate().map(session).collect()
    }

    fn limits(count: usize) -> Vec<Limit> {
        let limit = Limit {
            service: Service::Claude,
            name: WEEK.into(),
            percent: 50,
            resets: None,
        };
        vec![limit; count]
    }

    #[test]
    fn those_who_wait_come_first_and_the_rest_is_counted() {
        use State::*;
        let sessions = sessions(&[Idle, Working, Working, Waiting, Working, Idle]);
        let (busy, note) = overview(&sessions, &limits(2));
        let ids: Vec<_> = busy.iter().map(|session| session.id.as_str()).collect();
        assert_eq!(ids, ["3", "1", "2"]);
        assert_eq!(said(note), "and 1 more busy, 2 resting");
    }

    #[test]
    fn the_page_never_has_more_rows_than_fit() {
        let sessions = sessions(&[State::Working; 9]);
        for count in 0..6 {
            let limits = limits(count);
            let (busy, _) = overview(&sessions, &limits);
            assert_eq!(busy.len() + shown_limits(&limits).len(), ROWS);
        }
    }

    #[test]
    fn shows_only_what_is_the_case() {
        use State::*;
        let mut limits = limits(2);
        assert_eq!(acts(&sessions(&[Idle, Idle]), &limits), []);
        assert_eq!(acts(&sessions(&[Idle, Working]), &limits), [Act::Work]);
        limits[1].percent = LOW;
        let all = [Act::Ask, Act::Hungry, Act::Work];
        assert_eq!(acts(&sessions(&[Working, Waiting]), &limits), all);
        assert_eq!(acts(&[], &limits), [Act::Hungry]);
    }

    #[test]
    fn an_empty_page_says_so() {
        assert_eq!(said(overview(&[], &[]).1), "No session is open.");
        let resting = sessions(&[State::Idle; 12]);
        assert_eq!(said(overview(&resting, &[]).1), "12 sessions, all resting.");
        let one = sessions(&[State::Idle]);
        assert_eq!(said(overview(&one, &[]).1), "One session, resting.");
    }

    #[test]
    fn a_question_counts_as_waiting_only_at_rest() {
        let session = |id: &str, state, asks| Session {
            id: id.into(),
            folder: id.into(),
            state,
            asks,
        };
        let sessions = [
            session("a", State::Working, false),
            session("b", State::Idle, true),
            session("c", State::Idle, false),
            session("d", State::Working, true),
        ];
        let (busy, rest) = overview(&sessions, &[]);
        let seen: Vec<_> = busy.iter().map(|s| (&*s.id, s.waits())).collect();
        assert_eq!(seen, [("b", true), ("a", false), ("d", false)]);
        assert_eq!(said(rest), "and 1 resting");
    }
}
