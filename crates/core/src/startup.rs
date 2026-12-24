//! What tells a system to start Peekoro together with the computer.

/// Names Peekoro to the system.
pub const ID: &str = "dev.peekoro.app";
/// Given to Peekoro when nobody has asked to see it.
pub const QUIET: &str = "--background";

/// For the autostart folder of Linux desktops.
pub fn desktop_entry(program: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Peekoro\nExec={} {QUIET}\nIcon={ID}\n",
        quoted(program)
    )
}

/// Whether the entry still counts. Desktops switch one off by hiding it.
pub fn is_active(entry: &str) -> bool {
    !entry
        .lines()
        .filter_map(|line| line.split_once('='))
        .any(|(key, value)| key.trim() == "Hidden" && value.trim() == "true")
}

/// As the values of `Exec` want it: escaped for the quotes, and then once more for the file.
fn quoted(program: &str) -> String {
    let mut text = String::from("\"");
    for letter in program.chars() {
        match letter {
            '\\' => text.push_str(r"\\\\"),
            '"' | '`' | '$' => {
                text.push_str(r"\\");
                text.push(letter);
            }
            '%' => text.push_str("%%"),
            _ => text.push(letter),
        }
    }
    text.push('"');
    text
}

/// For the `LaunchAgents` folder of macOS.
pub fn launch_agent(program: &str) -> String {
    let program = program
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{ID}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{program}</string>
        <string>{QUIET}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_is_started_from_any_folder() {
        let exec = |program| {
            let entry = desktop_entry(program);
            let line = entry.lines().find_map(|line| line.strip_prefix("Exec="));
            line.unwrap().to_owned()
        };
        assert_eq!(exec("/opt/peekoro"), r#""/opt/peekoro" --background"#);
        assert_eq!(exec("/my pets/50%"), r#""/my pets/50%%" --background"#);
        assert_eq!(exec(r#"/a$b"c`"#), r#""/a\\$b\\"c\\`" --background"#);
        assert_eq!(exec(r"/a\b"), r#""/a\\\\b" --background"#);
    }

    #[test]
    fn a_hidden_entry_is_off() {
        let entry = desktop_entry("/opt/peekoro");
        assert!(is_active(&entry));
        assert!(is_active(&(entry.clone() + "Hidden=false\n")));
        assert!(!is_active(&(entry + "Hidden=true\n")));
    }

    #[test]
    fn a_launch_agent_is_proper_xml() {
        let agent = launch_agent("/Users/a&b/<peekoro>");
        assert!(agent.contains("<string>/Users/a&amp;b/&lt;peekoro&gt;</string>"));
        assert!(agent.contains("<string>--background</string>"));
    }
}
