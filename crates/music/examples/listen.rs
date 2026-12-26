//! Prints what the players say, at the start and after every change. With arguments it does those
//! things to what plays, one after the other, and prints what has come of each: `listen
//! seek=30000 volume=40 mute=1 hold`.

use std::thread;
use std::time::Duration;

use peekoro_core::music::{Player, Press, State};
use peekoro_music::Players;

fn main() {
    let (players, signals) = Players::connect().expect("a session bus");
    let steps: Vec<String> = std::env::args().skip(1).collect();
    println!("{:#?}", players.read(true));
    if steps.is_empty() {
        for () in signals {
            println!("{:#?}", players.read(true));
        }
        return;
    }
    let playing = |player: &Player| player.state == State::Playing;
    let Some(player) = players.read(true).into_iter().find(playing) else {
        return println!("nothing plays");
    };
    for step in steps {
        let (name, value) = step.split_once('=').unwrap_or((&step, "0"));
        let press = Press::read(name, value.parse().unwrap_or(f64::NAN));
        let Some(press) = press else {
            println!("{step}: unknown");
            continue;
        };
        players.press(&player, press);
        thread::sleep(Duration::from_secs(1));
        let now = players.read(true);
        println!("{step}: {:?}", now.iter().find(|now| now.id == player.id));
    }
}
