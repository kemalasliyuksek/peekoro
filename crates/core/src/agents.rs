//! What AI agents are doing on this computer, and how much of their plan is used up.

use crate::acts::Act;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub name: String,
    /// How much of it is used.
    pub percent: u8,
    /// Seconds since 1970.
    pub resets: Option<u64>,
}

/// Rows of the bubble's page, besides the one that counts the rest.
const ROWS: usize = 5;
const MOST_LIMITS: usize = 3;

pub fn shown_limits(limits: &[Limit]) -> &[Limit] {
    &limits[..limits.len().min(MOST_LIMITS)]
}

/// What Peeko shows about them now and then.
pub fn acts(sessions: &[Session], limits: &[Limit]) -> Vec<Act> {
    let any = |state| sessions.iter().any(|session| session.state == state);
    let low = limits.iter().any(|limit| limit.percent >= LOW);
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

/// The sessions worth a row, and a line about the others.
pub fn overview<'a>(sessions: &'a [Session], limits: &[Limit]) -> (Vec<&'a Session>, String) {
    let mut busy: Vec<_> = sessions.iter().filter(|s| s.state != State::Idle).collect();
    busy.sort_by_key(|session| session.state);
    let idle = sessions.len() - busy.len();
    let room = ROWS - shown_limits(limits).len();
    let more = busy.len().saturating_sub(room);
    busy.truncate(room);
    let note = match (busy.is_empty(), more, idle) {
        (true, _, 0) => "No session is open.".into(),
        (true, _, 1) => "One session, resting.".into(),
        (true, _, idle) => format!("{idle} sessions, all resting."),
        (false, 0, 0) => String::new(),
        (false, 0, idle) => format!("and {idle} resting"),
        (false, more, 0) => format!("and {more} more busy"),
        (false, more, idle) => format!("and {more} more busy, {idle} resting"),
    };
    (busy, note)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sessions(states: &[State]) -> Vec<Session> {
        let session = |(i, &state): (usize, &State)| Session {
            id: i.to_string(),
            folder: format!("project-{i}"),
            state,
        };
        states.iter().enumerate().map(session).collect()
    }

    fn limits(count: usize) -> Vec<Limit> {
        let limit = Limit {
            name: "Week".into(),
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
        assert_eq!(note, "and 1 more busy, 2 resting");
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
        assert_eq!(overview(&[], &[]).1, "No session is open.");
        let resting = sessions(&[State::Idle; 12]);
        assert_eq!(overview(&resting, &[]).1, "12 sessions, all resting.");
    }
}
