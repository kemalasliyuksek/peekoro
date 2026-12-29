//! Runs a program that answers on its standard output.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use std::{env, thread};

/// Far more than any answer has.
const LONGEST: u64 = 4 * 1024 * 1024;

/// How long a program may take to end once nobody talks to it any more.
const FAREWELL: Duration = Duration::from_secs(3);

pub fn home() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(name).map(PathBuf::from)
}

/// `name` is without the `.exe` it has on Windows.
pub fn find(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    let path = env::var_os("PATH").unwrap_or_default();
    // Programs that start with the desktop often do not know the user's own folder
    let own = home().map(|home| home.join(".local/bin"));
    env::split_paths(&path)
        .chain(own)
        .map(|folder| folder.join(&file))
        .find(|file| file.is_file())
}

fn quiet(program: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// Blocks until the program ends, for `patience` at most.
pub fn output(program: &Path, args: &[&str], patience: Duration) -> io::Result<String> {
    let mut command = quiet(program, args);
    // Nothing there belongs to a project
    command.current_dir(env::temp_dir()).stdin(Stdio::null());
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let (done, answer) = mpsc::channel();
    thread::spawn(move || {
        let mut text = String::new();
        let read = stdout.take(LONGEST).read_to_string(&mut text);
        // Fails only when nobody waits any more
        let _ = done.send(read.map(|_| text));
    });
    let answer = answer.recv_timeout(patience);
    if answer.is_err() {
        // It may just have ended by itself
        let _ = child.kill();
    }
    let status = child.wait()?;
    let text = answer.map_err(|_| io::ErrorKind::TimedOut)??;
    if !status.success() {
        return Err(io::Error::other(status.to_string()));
    }
    Ok(text)
}

/// A program that is asked and answers line by line. It ends when this is dropped.
pub struct Dialogue {
    child: Child,
    /// Nothing once it was closed, which asks the program to end.
    questions: Option<ChildStdin>,
    answers: Receiver<io::Result<String>>,
    until: Instant,
}

impl Dialogue {
    /// Everything together may take `patience` at most.
    pub fn start(
        program: &Path,
        args: &[&str],
        folder: &Path,
        patience: Duration,
    ) -> io::Result<Self> {
        let mut command = quiet(program, args);
        // Times come in the zone of the program
        command.env("TZ", "UTC").current_dir(folder);
        let mut child = command.stdin(Stdio::piped()).spawn()?;
        let questions = child.stdin.take();
        let (line, answers) = mpsc::channel();
        if let Some(stdout) = child.stdout.take() {
            thread::spawn(move || {
                let lines = BufReader::new(stdout.take(LONGEST)).lines();
                // Fails only when nobody waits any more
                let _ = lines.map(|text| line.send(text)).find(Result::is_err);
            });
        }
        Ok(Self {
            child,
            questions,
            answers,
            until: Instant::now() + patience,
        })
    }

    pub fn say(&mut self, line: &str) -> io::Result<()> {
        let questions = self.questions.as_mut().ok_or(io::ErrorKind::BrokenPipe)?;
        writeln!(questions, "{line}")?;
        questions.flush()
    }

    pub fn hear(&mut self) -> io::Result<String> {
        let left = self.until.saturating_duration_since(Instant::now());
        self.answers
            .recv_timeout(left)
            .map_err(|error| match error {
                RecvTimeoutError::Timeout => io::ErrorKind::TimedOut,
                RecvTimeoutError::Disconnected => io::ErrorKind::UnexpectedEof,
            })?
    }
}

impl Drop for Dialogue {
    fn drop(&mut self) {
        self.questions = None;
        let until = Instant::now() + FAREWELL;
        while matches!(self.child.try_wait(), Ok(None)) {
            if Instant::now() >= until {
                let _ = self.child.kill();
                let _ = self.child.wait();
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn shell(script: &str, millis: u64) -> io::Result<String> {
        let patience = Duration::from_millis(millis);
        output(Path::new("/bin/sh"), &["-c", script], patience)
    }

    #[test]
    fn gives_the_answer_or_the_reason() {
        assert_eq!(shell("echo hello", 5000).unwrap(), "hello\n");
        assert!(shell("exit 3", 5000).is_err());
        let late = shell("exec sleep 5", 50).unwrap_err();
        assert_eq!(late.kind(), io::ErrorKind::TimedOut);
    }

    #[test]
    fn talks_line_by_line_and_not_for_ever() {
        let start = |script: &str, millis| {
            let (shell, patience) = (Path::new("/bin/sh"), Duration::from_millis(millis));
            Dialogue::start(shell, &["-c", script], &env::temp_dir(), patience).unwrap()
        };
        let mut echo = start("while read x; do echo \"$x in $TZ\"; done", 5000);
        for word in ["one", "two"] {
            echo.say(word).unwrap();
            assert_eq!(echo.hear().unwrap(), format!("{word} in UTC"));
        }
        let mut mute = start("exec sleep 1", 50);
        assert_eq!(mute.hear().unwrap_err().kind(), io::ErrorKind::TimedOut);
        let mut gone = start("exit 0", 5000);
        let end = gone.hear().unwrap_err().kind();
        assert_eq!(end, io::ErrorKind::UnexpectedEof);
    }
}
