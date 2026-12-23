//! Claude Code. It is only ever asked through its own program: its sign-in is none of our business.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};

use peekoro_core::agents::{Limit, Session, State};
use serde::Deserialize;

use crate::{Error, command, time};

/// Normally a fraction of a second, or two to three with a question to the server.
const PATIENCE: Duration = Duration::from_secs(30);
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
    let own = env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    let folder = own.or_else(|| Some(home()?.join(".claude")))?;
    trace_in(&folder.join("sessions"))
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
    read_sessions(&ask(&["agents", "--json"])?)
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
        (None, "session") => "5 hours".into(),
        (None, "weekly") => "Week".into(),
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
                ("5 hours", 84, Some(1_798_033_800)),
                ("Week", 58, None),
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
