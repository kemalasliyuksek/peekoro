//! Google's Antigravity, which tells how much of the plan for Gemini is used. It is only ever asked
//! through its own program and over the protocol it offers to other programs (`agy acp`): its
//! sign-in is none of our business, and Google wants no other program to use it.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{fs, io};

use peekoro_core::agents::{Limit, SESSION, Service, WEEK};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::command::{self, Dialogue};
use crate::{Error, time};

/// Normally six seconds.
const PATIENCE: Duration = Duration::from_secs(40);
/// Answers without asking a model, so it costs nothing of the plan.
const COMMAND: &str = "usage";
/// Where the name of our conversation is written down.
const NOTE: &str = "conversation";

/// It answers only in a conversation, and keeps each of them. So there is one for all questions.
pub struct Antigravity {
    /// Belongs to Peeko alone: what lies in it could be read as part of a project.
    folder: PathBuf,
    conversation: Option<String>,
    /// One that cannot be opened is replaced once and no more, or they would pile up.
    replaced: bool,
}

impl Antigravity {
    pub fn new(folder: PathBuf) -> Self {
        let note = fs::read_to_string(folder.join(NOTE)).ok();
        let conversation = note.map(|name| name.trim().to_owned());
        Self {
            folder,
            conversation: conversation.filter(|name| !name.is_empty()),
            replaced: false,
        }
    }

    /// Changes whenever somebody works with it. Cheap enough to look at all the time.
    pub fn trace(&self) -> Option<SystemTime> {
        let folder = command::home()?.join(".gemini");
        let programs = ["antigravity-cli", "antigravity"];
        let talks = programs.map(|program| folder.join(program).join("conversations"));
        let own = self.conversation.as_deref();
        talks.iter().filter_map(|talks| trace_in(talks, own)).max()
    }

    /// What the plan allows for Gemini and how much of it is used. Costs nothing of it.
    pub fn limits(&mut self) -> Result<Vec<Limit>, Error> {
        let program = command::find("agy").ok_or(Error::Missing)?;
        fs::create_dir_all(&self.folder).map_err(Error::Failed)?;
        let dialogue = Dialogue::start(&program, &["acp"], &self.folder, PATIENCE);
        let mut line = Line {
            dialogue: dialogue.map_err(Error::Failed)?,
            asked: 0,
            offers: false,
            said: String::new(),
        };
        line.ask(
            "initialize",
            json!({"protocolVersion": 1, "clientCapabilities": {}}),
        )?;
        let conversation = self.open(&mut line)?;
        line.wait_for_offer()?;
        line.said.clear();
        let prompt = json!([{"type": "text", "text": format!("/{COMMAND}")}]);
        line.ask(
            "session/prompt",
            json!({"sessionId": conversation, "prompt": prompt}),
        )?;
        read_limits(&line.said)
    }

    fn open(&mut self, line: &mut Line) -> Result<String, Error> {
        let folder = self.folder.to_string_lossy().into_owned();
        if let Some(name) = &self.conversation {
            let known = json!({"sessionId": name, "cwd": folder, "mcpServers": []});
            match line.ask("session/resume", known) {
                Ok(_) => return Ok(name.clone()),
                // The user may have deleted it
                Err(Error::Refused(_)) if !self.replaced => self.replaced = true,
                Err(error) => return Err(error),
            }
        }
        let new = line.ask("session/new", json!({"cwd": folder, "mcpServers": []}))?;
        let name = new["sessionId"].as_str().ok_or(Error::Unclear)?.to_owned();
        self.conversation = Some(name.clone());
        fs::write(self.folder.join(NOTE), &name).map_err(Error::Failed)?;
        Ok(name)
    }
}

/// When a conversation other than our own was written to last.
fn trace_in(talks: &Path, own: Option<&str>) -> Option<SystemTime> {
    let others = fs::read_dir(talks).ok()?.flatten().filter(|entry| {
        let name = entry.file_name();
        own.is_none_or(|own| !name.to_string_lossy().starts_with(own))
    });
    others
        .filter_map(|entry| entry.metadata().ok()?.modified().ok())
        .max()
}

/// The Agent Client Protocol, as far as it is needed here.
struct Line {
    dialogue: Dialogue,
    asked: u64,
    /// Whether our command is among those it knows. Any other text would go to a model.
    offers: bool,
    said: String,
}

#[derive(Deserialize)]
struct Message {
    id: Option<Value>,
    method: Option<String>,
    #[serde(default)]
    params: Value,
    #[serde(default)]
    result: Value,
    error: Option<Refusal>,
}

#[derive(Deserialize)]
struct Refusal {
    message: String,
}

impl Line {
    fn ask(&mut self, method: &str, params: Value) -> Result<Value, Error> {
        self.asked += 1;
        let id = self.asked;
        let question = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        self.dialogue
            .say(&question.to_string())
            .map_err(Error::Failed)?;
        loop {
            let message = self.hear()?;
            if message.method.is_some() || message.id != Some(id.into()) {
                continue;
            }
            return match message.error {
                Some(refusal) => Err(Error::Refused(refusal.message)),
                None => Ok(message.result),
            };
        }
    }

    fn hear(&mut self) -> Result<Message, Error> {
        let line = self.dialogue.hear().map_err(Error::Failed)?;
        let message: Message = serde_json::from_str(&line).map_err(|_| Error::Unclear)?;
        let update = &message.params["update"];
        match update["sessionUpdate"].as_str() {
            Some("available_commands_update") => {
                let commands = update["availableCommands"].as_array();
                let mut commands = commands.into_iter().flatten();
                self.offers = commands.any(|command| command["name"] == COMMAND);
            }
            Some("agent_message_chunk") => {
                self.said += update["content"]["text"].as_str().unwrap_or_default();
            }
            _ => {}
        }
        Ok(message)
    }

    /// It comes shortly after the conversation was opened. Older versions never offer it.
    fn wait_for_offer(&mut self) -> Result<(), Error> {
        while !self.offers {
            self.hear().map_err(|error| match error {
                Error::Failed(error) if error.kind() == io::ErrorKind::TimedOut => Error::Unclear,
                error => error,
            })?;
        }
        Ok(())
    }
}

/// The answer is meant for people: a list of models, each with a list of what is left. The limits
/// of the other models Antigravity has are left out.
fn read_limits(text: &str) -> Result<Vec<Limit>, Error> {
    let mut gemini = false;
    let mut limits: Vec<Limit> = Vec::new();
    for line in text.lines() {
        if line.starts_with("- ") || line.starts_with('#') {
            gemini = line.contains("**Gemini");
        } else if let Some(limit) = line.trim_start().strip_prefix("- ").filter(|_| gemini) {
            limits.extend(read_limit(limit));
        }
    }
    if limits.is_empty() {
        return Err(Error::Unclear);
    }
    // As those of Claude
    limits.sort_by_key(|limit| limit.name != SESSION);
    Ok(limits)
}

/// Such as "Weekly Limit Remaining: 95% (resets 2027-01-05 11:06 UTC)".
fn read_limit(text: &str) -> Option<Limit> {
    let (name, rest) = text.split_once(':')?;
    let name = match name {
        "Five Hour Limit Remaining" => SESSION,
        "Weekly Limit Remaining" => WEEK,
        _ => return None,
    };
    let (left, rest) = rest.split_once('%')?;
    let left: f64 = left.trim().parse().ok()?;
    if !(0.0..=100.0).contains(&left) {
        return None;
    }
    let reset = rest.trim().strip_prefix("(resets ");
    let reset = reset.and_then(|reset| reset.strip_suffix(" UTC)"));
    let reset = reset.map(|reset| format!("{}:00Z", reset.replace(' ', "T")));
    Some(Limit {
        service: Service::Gemini,
        name: name.into(),
        percent: (100.0 - left).round() as u8,
        resets: reset.and_then(|reset| time::seconds(&reset)),
    })
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    const ANSWER: &str = "### Session\n- Context: 0 / 1048576 tokens (0%)\n- Total tokens: 0\n\n\
        ### Quota\n- **Gemini Models**\n  \
        - Weekly Limit Remaining: 96% (resets 2027-01-05 11:06 UTC)\n  \
        - Five Hour Limit Remaining: 84.6% (resets 2026-12-29 16:06 UTC)\n\
        - **Claude and GPT models**\n  - Weekly Limit Remaining: 100%\n  \
        - Five Hour Limit Remaining: 12%";

    fn seen(text: &str) -> Vec<(String, u8, Option<u64>)> {
        let limits = read_limits(text).unwrap_or_default();
        assert!(limits.iter().all(|limit| limit.service == Service::Gemini));
        limits
            .into_iter()
            .map(|l| (l.name, l.percent, l.resets))
            .collect()
    }

    #[test]
    fn reads_only_what_is_left_for_gemini() {
        let expected = [
            (SESSION.into(), 15, Some(1_798_560_360)),
            (WEEK.into(), 4, Some(1_799_147_160)),
        ];
        assert_eq!(seen(ANSWER), expected);
    }

    #[test]
    fn leaves_out_what_it_does_not_understand() {
        let with = |limit: &str| seen(&format!("### Quota\n- **Gemini Models**\n  - {limit}"));
        let week = |percent, resets| vec![(WEEK.to_owned(), percent, resets)];
        assert_eq!(with("Weekly Limit Remaining: 100%"), week(0, None));
        // Without a zone it could be any time
        for reset in ["2027-01-05 14:06 +03", "soon UTC", "2027-01-05 14:06"] {
            let line = format!("Weekly Limit Remaining: 0% (resets {reset})");
            assert_eq!(with(&line), week(100, None), "{reset}");
        }
        for limit in [
            "Weekly Limit Remaining: 120 remaining",
            "Weekly Limit Remaining: quota info unavailable",
            "Weekly Limit Remaining: 140%",
            "Weekly Limit Remaining: NaN%",
            "Monthly Limit Remaining: 50%",
        ] {
            assert_eq!(with(limit), [], "{limit}");
        }
        for text in [
            "",
            "Please sign in",
            "- **Claude and GPT models**\n  - Weekly Limit Remaining: 9%",
        ] {
            assert!(matches!(read_limits(text), Err(Error::Unclear)), "{text}");
        }
    }

    #[test]
    fn its_own_questions_leave_no_trace() {
        let talks = env::temp_dir().join(format!("peekoro-trace-{}", std::process::id()));
        fs::create_dir_all(&talks).unwrap();
        fs::write(talks.join("own.db"), "").unwrap();
        fs::write(talks.join("own.db-wal"), "").unwrap();
        assert_eq!(trace_in(&talks, Some("own")), None);
        assert!(trace_in(&talks, None).is_some());
        fs::write(talks.join("other.db"), "").unwrap();
        assert!(trace_in(&talks, Some("own")).is_some());
        fs::remove_dir_all(&talks).unwrap();
    }

    #[test]
    #[ignore = "asks the real Antigravity"]
    fn asks_again_in_the_same_conversation() {
        let folder = env::temp_dir().join(format!("peekoro-agy-{}", std::process::id()));
        let mut first = Antigravity::new(folder.clone());
        println!("{:?}", first.limits().unwrap());
        let mut second = Antigravity::new(folder.clone());
        assert!(second.conversation.is_some());
        assert_eq!(second.conversation, first.conversation);
        second.limits().unwrap();
        assert_eq!(second.conversation, first.conversation);
        let args = [
            "conversations",
            "clean",
            "--yes",
            &second.conversation.unwrap(),
        ];
        command::output(&command::find("agy").unwrap(), &args, PATIENCE).unwrap();
        fs::remove_dir_all(&folder).unwrap();
    }
}
