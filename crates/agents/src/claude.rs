//! Claude Code. It is only ever asked through its own program: its sign-in is none of our business.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};

use peekoro_core::agents::{Limit, SESSION, Session, State, WEEK};
use serde::Deserialize;

use crate::{Error, command, time};

/// Normally a fraction of a second, or two to three with a question to the server.
const PATIENCE: Duration = Duration::from_secs(30);
/// More than enough for the last reply and what is noted down after it.
const END: u64 = 256 * 1024;
const PROGRAM: &str = if cfg!(windows) {
    "claude.exe"
} else {
    "claude"
};

fn home() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(name).map(PathBuf::from)
}

fn program() -> Result<PathBuf, Error> {
    let path = env::var_os("PATH").unwrap_or_default();
    // Programs that start with the desktop often do not know the user's own folder
    let own = home().map(|home| home.join(".local/bin"));
    env::split_paths(&path)
        .chain(own)
        .map(|folder| folder.join(PROGRAM))
        .find(|file| file.is_file())
        .ok_or(Error::Missing)
}

fn ask(args: &[&str]) -> Result<String, Error> {
    command::output(&program()?, args, PATIENCE).map_err(Error::Failed)
}

/// Changes whenever a session begins, ends or does something else. Cheap enough to look at all
/// the time. What the files say is not meant for others, so it only tells when to ask.
pub fn trace() -> Option<(usize, SystemTime)> {
    trace_in(&folder()?.join("sessions"))
}

fn folder() -> Option<PathBuf> {
    let own = env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    own.or_else(|| Some(home()?.join(".claude")))
}

fn trace_in(folder: &Path) -> Option<(usize, SystemTime)> {
    let changes: Vec<_> = fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| entry.ok()?.metadata().ok()?.modified().ok())
        .collect();
    Some((changes.len(), changes.into_iter().max()?))
}

/// Every open session, wherever it runs on this computer.
pub fn sessions() -> Result<Vec<Session>, Error> {
    let mut sessions = read_sessions(&ask(&["agents", "--json"])?)?;
    let talks = folder().map(|folder| folder.join("projects"));
    for session in sessions.iter_mut().filter(|s| s.state == State::Idle) {
        session.asks = talks
            .as_deref()
            .and_then(|talks| end_of_talk(talks, &session.id))
            .is_some_and(|end| ends_with_question(&end));
    }
    Ok(sessions)
}

/// Whoever asks in plain words counts as idle, so the last reply has to tell. This is Claude
/// Code's own file and may change: then nobody seems to ask, and nothing else breaks.
fn end_of_talk(talks: &Path, id: &str) -> Option<String> {
    // It becomes part of a path
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let name = format!("{id}.jsonl");
    let folders = fs::read_dir(talks).ok()?.flatten();
    let file = folders
        .map(|f| f.path().join(&name))
        .find(|f| f.is_file())?;
    read_end(&file).ok()
}

/// A talk can have many megabytes.
fn read_end(file: &Path) -> io::Result<String> {
    let mut file = File::open(file)?;
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(END)))?;
    let mut end = Vec::new();
    file.take(END).read_to_end(&mut end)?;
    Ok(String::from_utf8_lossy(&end).into_owned())
}

fn ends_with_question(talk: &str) -> bool {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Entry {
        r#type: String,
        #[serde(default)]
        is_sidechain: bool,
        message: Option<Message>,
    }
    #[derive(Deserialize)]
    struct Message {
        content: serde_json::Value,
    }

    // Much else is written down in between, and the first line may be cut
    let last = talk
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .find(|entry| !entry.is_sidechain && matches!(&*entry.r#type, "assistant" | "user"));
    let Some(Entry {
        r#type,
        message: Some(message),
        ..
    }) = last
    else {
        return false;
    };
    let parts = message.content.as_array();
    let text = parts.and_then(|parts| parts.last()?.get("text")?.as_str());
    r#type == "assistant"
        && text.is_some_and(|text| {
            let text =
                text.trim_end_matches(|c: char| c.is_whitespace() || "*_`\"')”’»".contains(c));
            text.ends_with(['?', '？', '؟'])
        })
}

/// What the plan allows and how much of it is used. Costs nothing of it.
pub fn limits() -> Result<Vec<Limit>, Error> {
    read_limits(&ask(&[
        "-p",
        "/usage",
        "--output-format",
        "stream-json",
        "--verbose",
        // Leaves no trace and starts nothing of the user's
        "--no-session-persistence",
        "--setting-sources",
        "",
        "--strict-mcp-config",
        "--tools",
        "",
    ])?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSession {
    cwd: String,
    session_id: Option<String>,
    id: Option<String>,
    pid: Option<u32>,
    status: Option<String>,
    state: Option<String>,
}

fn read_sessions(text: &str) -> Result<Vec<Session>, Error> {
    let raw: Vec<RawSession> = serde_json::from_str(text).map_err(|_| Error::Unclear)?;
    Ok(raw.into_iter().map(session).collect())
}

fn session(raw: RawSession) -> Session {
    let state = match (raw.status.as_deref(), raw.state.as_deref()) {
        (Some("waiting"), _) | (_, Some("blocked")) => State::Waiting,
        (Some("busy"), _) | (_, Some("working")) => State::Working,
        _ => State::Idle,
    };
    let folder = raw.cwd.trim_end_matches(['/', '\\']);
    let folder = folder.rsplit(['/', '\\']).next().unwrap_or_default();
    let pid = raw.pid.map(|pid| pid.to_string());
    Session {
        id: raw.session_id.or(raw.id).or(pid).unwrap_or_default(),
        folder: if folder.is_empty() { "/" } else { folder }.into(),
        state,
        asks: false,
    }
}

#[derive(Deserialize)]
struct Line {
    usage_report: Option<Report>,
}

#[derive(Deserialize)]
struct Report {
    rate_limits: Option<Limits>,
}

#[derive(Deserialize)]
struct Limits {
    limits: Option<Vec<RawLimit>>,
}

#[derive(Deserialize)]
struct RawLimit {
    group: String,
    percent: f64,
    resets_at: Option<String>,
    scope: Option<Scope>,
}

#[derive(Deserialize)]
struct Scope {
    model: Option<Named>,
    surface: Option<Named>,
}

#[derive(Deserialize)]
struct Named {
    display_name: String,
}

fn read_limits(text: &str) -> Result<Vec<Limit>, Error> {
    let report = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Line>(line).ok()?.usage_report)
        .next_back()
        .ok_or(Error::Unclear)?;
    // Without a plan there are none
    let limits = report.rate_limits.and_then(|limits| limits.limits);
    Ok(limits.unwrap_or_default().into_iter().map(limit).collect())
}

fn limit(raw: RawLimit) -> Limit {
    let scope = raw.scope.and_then(|scope| scope.model.or(scope.surface));
    let name = match (scope, raw.group.as_str()) {
        (Some(scope), _) => scope.display_name,
        (None, "session") => SESSION.into(),
        (None, "weekly") => WEEK.into(),
        (None, other) => other.into(),
    };
    Limit {
        name,
        percent: raw.percent.round().clamp(0.0, 100.0) as u8,
        resets: raw.resets_at.as_deref().and_then(time::seconds),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_sessions_are_doing() {
        let text = r#"[
            {"pid": 1, "cwd": "/home/me/peekoro", "kind": "interactive", "startedAt": 1,
             "sessionId": "a", "name": "x", "status": "busy"},
            {"pid": 2, "cwd": "C:\\work\\shop\\", "kind": "interactive", "startedAt": 1,
             "sessionId": "b", "status": "waiting", "waitingFor": "permission prompt"},
            {"id": "c", "cwd": "/", "kind": "background", "startedAt": 1, "state": "blocked"},
            {"id": "d", "cwd": "/x", "kind": "background", "startedAt": 1, "state": "working"},
            {"pid": 3, "cwd": "/x", "kind": "interactive", "startedAt": 1, "status": "napping"}
        ]"#;
        let sessions = read_sessions(text).unwrap();
        let seen: Vec<_> = sessions
            .iter()
            .map(|s| (s.id.as_str(), s.folder.as_str(), s.state))
            .collect();
        assert_eq!(
            seen,
            [
                ("a", "peekoro", State::Working),
                ("b", "shop", State::Waiting),
                ("c", "/", State::Waiting),
                ("d", "x", State::Working),
                ("3", "x", State::Idle),
            ]
        );
        assert!(read_sessions("[]").unwrap().is_empty());
        assert!(read_sessions("error: unknown option").is_err());
    }

    #[test]
    fn knows_a_question_from_other_replies() {
        let said = |who: &str, side: bool, part: &str| {
            format!(
                r#"{{"type":"{who}","isSidechain":{side},"message":{{"role":"{who}","content":[{part}]}}}}"#
            )
        };
        let text = |text: &str| format!(r#"{{"type":"text","text":"{text}"}}"#);
        let asked = said("assistant", false, &text("Done.\\n\\nShall I go on?"));
        let notes = "{\"type\":\"system\"}\n{\"type\":\"last-prompt\",\"x\":\"?\"}\n";
        assert!(ends_with_question(&asked));
        assert!(ends_with_question(&format!("cut\"}}\n{asked}\n{notes}")));
        for end in ["**Devam edeyim mi?** ", "(Really?)", "続けますか？"] {
            assert!(
                ends_with_question(&said("assistant", false, &text(end))),
                "{end}"
            );
        }

        let tool = r#"{"type":"tool_use","name":"Bash","input":{"text":"?"}}"#;
        let answered = r#"{"type":"user","message":{"role":"user","content":"Why?"}}"#;
        let helper = said("assistant", true, &text("Fine."));
        assert!(ends_with_question(&format!("{asked}\n{helper}")));
        for last in [
            said("assistant", false, &text("Why? Because.")),
            said("assistant", false, tool),
            said("user", false, &text("Why?")),
            answered.into(),
        ] {
            assert!(!ends_with_question(&format!("{asked}\n{last}")), "{last}");
        }
        assert!(!ends_with_question("") && !ends_with_question("not json?"));
    }

    #[test]
    fn reads_only_the_end_of_the_right_talk() {
        let talks = env::temp_dir().join(format!("peekoro-talks-{}", std::process::id()));
        let folder = talks.join("-home-me");
        fs::create_dir_all(&folder).unwrap();
        let long = "ü".repeat(END as usize);
        fs::write(folder.join("a-1.jsonl"), format!("{long}end")).unwrap();
        fs::write(talks.join("b.jsonl"), "outside").unwrap();
        let end = end_of_talk(&talks, "a-1").unwrap();
        assert!(end.ends_with("üend") && end.chars().count() < long.len());
        for id in ["", "b", "../b", "a-1.jsonl"] {
            assert_eq!(end_of_talk(&talks, id), None, "{id}");
        }
        fs::remove_dir_all(&talks).unwrap();
    }

    #[test]
    fn reads_the_limits_among_other_lines() {
        let text = concat!(
            r#"{"type":"system","subtype":"init"}"#,
            "\nnot json\n",
            r#"{"type":"assistant","usage_report":{"session":{},"rate_limits":{"limits":["#,
            r#"{"kind":"session","group":"session","percent":84,"#,
            r#""resets_at":"2026-12-23T13:50:00+00:00","scope":null,"severity":"warning"},"#,
            r#"{"kind":"weekly_all","group":"weekly","percent":57.6,"resets_at":null},"#,
            r#"{"kind":"weekly_scoped","group":"weekly","percent":130,"resets_at":"soon","#,
            r#""scope":{"model":{"display_name":"Opus"},"surface":null}}],"#,
            r#""extra_usage":null}}}"#,
            "\n",
            r#"{"type":"result","is_error":false}"#,
        );
        let limits = read_limits(text).unwrap();
        let seen: Vec<_> = limits
            .iter()
            .map(|l| (l.name.as_str(), l.percent, l.resets))
            .collect();
        assert_eq!(
            seen,
            [
                (SESSION, 84, Some(1_798_033_800)),
                (WEEK, 58, None),
                ("Opus", 100, None),
            ]
        );
    }

    #[test]
    fn no_plan_is_not_an_error_but_no_report_is() {
        let none = r#"{"type":"assistant","usage_report":{"session":{},"rate_limits":null}}"#;
        assert!(read_limits(none).unwrap().is_empty());
        assert!(read_limits(r#"{"type":"result"}"#).is_err());
    }

    #[test]
    #[ignore = "needs Claude Code, signed in"]
    fn claude_code_still_answers_like_this() {
        println!("{:?}", trace().unwrap());
        println!("{:?}", sessions().unwrap());
        println!("{:?}", limits().unwrap());
    }
}
