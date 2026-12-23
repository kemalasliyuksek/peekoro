//! Runs a program that answers on its standard output.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use std::{env, thread};

/// Far more than any answer has.
const LONGEST: u64 = 4 * 1024 * 1024;

/// Blocks until the program ends, for `patience` at most.
pub fn output(program: &Path, args: &[&str], patience: Duration) -> io::Result<String> {
    let mut command = Command::new(program);
    command
        .args(args)
        // Nothing there belongs to a project
        .current_dir(env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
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
}
