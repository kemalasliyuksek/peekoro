//! What every program has a graphics card do. The kernel counts it for each time the card was
//! opened: <https://docs.kernel.org/gpu/drm-usage-stats.html>

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Nanoseconds of work by engine, such as the one for drawing or for videos.
pub type Engines = HashMap<String, u64>;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Client {
    /// The process that has it open.
    pub pid: u32,
    pub engines: Engines,
}

/// By the number the kernel gives them. Several files, also of several processes, can belong to one.
pub type Clients = HashMap<u64, Client>;

/// Everybody who has the card at this address open, as far as the kernel lets us see it.
pub fn clients(proc: &Path, address: &str) -> Clients {
    let mut clients = Clients::new();
    for process in fs::read_dir(proc).into_iter().flatten().flatten() {
        let name = process.file_name();
        let Some(pid) = name.to_str().and_then(|name| name.parse().ok()) else {
            continue;
        };
        let files = fs::read_dir(process.path().join("fd"));
        for file in files.into_iter().flatten().flatten() {
            // Nearly all of them are something else, and this is the cheapest way to know
            let target = fs::read_link(file.path());
            if !target.is_ok_and(|target| target.starts_with("/dev/dri")) {
                continue;
            }
            let info = process.path().join("fdinfo").join(file.file_name());
            let info = fs::read_to_string(info).unwrap_or_default();
            if let Some((id, engines)) = client(&info, address) {
                let known = clients.entry(id).or_insert(Client { pid, engines });
                // Always the same one, whatever the order
                known.pid = known.pid.min(pid);
            }
        }
    }
    clients
}

fn client(info: &str, address: &str) -> Option<(u64, Engines)> {
    let field = |name: &str| {
        let mut fields = info.lines().filter_map(|line| line.split_once(':'));
        fields.find(|(key, _)| *key == name).map(|(_, v)| v.trim())
    };
    if field("drm-pdev")? != address {
        return None;
    }
    let id = field("drm-client-id")?.parse().ok()?;
    let mut engines = Engines::new();
    for (key, value) in info.lines().filter_map(|line| line.split_once(':')) {
        let Some(engine) = key.strip_prefix("drm-engine-") else {
            continue;
        };
        // How many there are of an engine stands under a name that begins the same way
        let Some(worked) = value.trim().strip_suffix(" ns") else {
            continue;
        };
        let Ok(worked) = worked.trim().parse::<u64>() else {
            continue;
        };
        let several = field(&format!("drm-engine-capacity-{engine}"));
        let several = several.and_then(|n| n.parse().ok()).unwrap_or(1).max(1);
        engines.insert(engine.to_owned(), worked / several);
    }
    Some((id, engines))
}

/// What was worked between two looks. Who is new has started at zero, and the kernel may count
/// backwards for a moment.
pub fn worked(before: &Clients, now: &Clients) -> Vec<(u32, Engines)> {
    let worked = now.iter().map(|(id, client)| {
        let before = before.get(id).map(|client| &client.engines);
        let engines = client.engines.iter().map(|(name, &now)| {
            let before = before.and_then(|engines| engines.get(name));
            (name.clone(), now.saturating_sub(*before.unwrap_or(&0)))
        });
        (client.pid, engines.collect())
    });
    worked.collect()
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    use super::*;

    const CARD: &str = "0000:69:00.0";

    fn info(id: u64, card: &str, gfx: u64) -> String {
        format!(
            "pos:\t0\nflags:\t02100002\ndrm-driver:\tamdgpu\ndrm-client-id:\t{id}\n\
             drm-pdev:\t{card}\ndrm-memory-vram:\t5 KiB\ndrm-engine-gfx:\t{gfx} ns\n\
             drm-engine-dec:\t400 ns\ndrm-engine-capacity-dec:\t2\n"
        )
    }

    struct Proc(PathBuf);

    impl Proc {
        fn new(files: &[(u32, u32, &str, String)]) -> Self {
            let root =
                std::env::temp_dir().join(format!("peekoro-graphics-{}", std::process::id()));
            for (pid, fd, target, info) in files {
                let process = root.join(pid.to_string());
                fs::create_dir_all(process.join("fd")).unwrap();
                fs::create_dir_all(process.join("fdinfo")).unwrap();
                symlink(target, process.join(format!("fd/{fd}"))).unwrap();
                fs::write(process.join(format!("fdinfo/{fd}")), info).unwrap();
            }
            fs::create_dir_all(root.join("self/fd")).unwrap();
            Self(root)
        }
    }

    impl Drop for Proc {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn counts_everybody_once_and_only_on_this_card() {
        let render = "/dev/dri/renderD128";
        let proc = Proc::new(&[
            (70, 4, render, info(8, CARD, 1000)),
            // The same one twice, and handed on to another process
            (70, 5, render, info(8, CARD, 1000)),
            (90, 3, render, info(8, CARD, 1000)),
            (90, 4, "/dev/dri/card1", info(9, CARD, 50)),
            (90, 5, render, info(10, "0000:01:00.0", 7)),
            (90, 6, "/dev/dri/renderD129", "pos:\t0\n".into()),
            (91, 1, "/home/x/dri", info(11, CARD, 7)),
        ]);
        let clients = clients(&proc.0, CARD);
        assert_eq!(clients.len(), 2);
        assert_eq!((clients[&8].pid, clients[&9].pid), (70, 90));
        let engines = [("gfx".to_owned(), 1000), ("dec".to_owned(), 200)];
        assert_eq!(clients[&8].engines, Engines::from(engines));
    }

    #[test]
    fn never_counts_backwards() {
        let look = |all: &[(u64, u64)]| -> Clients {
            let all = all.iter().map(|&(id, gfx)| {
                let engines = Engines::from([("gfx".to_owned(), gfx)]);
                (id, Client { pid: 1, engines })
            });
            all.collect()
        };
        let before = look(&[(1, 500), (2, 500)]);
        let worked = worked(&before, &look(&[(1, 900), (2, 499), (3, 30)]));
        let mut worked: Vec<u64> = worked.iter().map(|(_, engines)| engines["gfx"]).collect();
        worked.sort();
        assert_eq!(worked, [0, 30, 400]);
    }
}
