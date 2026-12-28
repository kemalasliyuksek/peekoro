//! Talks with Peeko in a terminal.
//!
//! cargo run -p peekoro-chat --example talk -- key       keeps a key in the system's password store
//! cargo run -p peekoro-chat --example talk              talks, with that key
//! cargo run -p peekoro-chat --example talk -- notes     the same, and takes notes until it ends
//! cargo run -p peekoro-chat --example talk -- forget    forgets the key

use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};
use std::{env, thread};

use peekoro_chat::{Key, answer, key, look_up};
use peekoro_core::alarms::{self, Alarms};
use peekoro_core::chat::{Personality, Sight, Talk, Trouble};
use peekoro_core::memory::Notes;
use peekoro_core::rates::Money;
use peekoro_core::research::Inquiry;
use peekoro_core::settings::Settings;
use peekoro_core::shells::Shells;
use peekoro_core::timers::Timers;
use peekoro_core::words::{Language, Words};
use peekoro_system::Sampler;

/// The clock stands still, at the time Peeko is told below.
const NOW: u64 = 1_798_146_000_000;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().nth(1).as_deref() {
        None => talk(None)?,
        Some("notes") => talk(Some(Notes::default()))?,
        Some("key") => {
            let text = rpassword::prompt_password("Key (stays hidden): ")?;
            key::save(&Key::new(&text).ok_or("That is not a key.")?)?;
            println!("Kept in the system's password store.");
        }
        Some("forget") => key::forget()?,
        Some(other) => return Err(format!("{other}? Only key, notes or forget.").into()),
    }
    Ok(())
}

fn talk(mut notes: Option<Notes>) -> io::Result<()> {
    let tags = env::var("LANG").into_iter();
    let words = Words::new(Language::preferred(tags));
    let complain = |error: peekoro_chat::Error| {
        println!("Peeko: {} [{error}]", words.say(&error.trouble.text()));
        error.trouble
    };
    let key = match key::load() {
        Ok(key) => key,
        Err(error) => {
            if complain(error) == Trouble::NoKey {
                println!("Run this again with: key");
            }
            return Ok(());
        }
    };
    let mut sampler = Sampler::default();
    sampler.look_closely();
    let mut talk = Talk::default();
    let (mut timers, mut repeats) = (Timers::default(), Alarms::default());
    let looks = Settings::default().looks(|thing| Shells::default().has(thing));
    loop {
        print!("You: ");
        io::stdout().flush()?;
        let mut text = String::new();
        if io::stdin().lock().read_line(&mut text)? == 0 {
            return Ok(());
        }
        // The load is a difference between two readings
        sampler.sample();
        thread::sleep(Duration::from_millis(400));
        let running = [timers.describe(NOW, &|_| 0), repeats.describe()].concat();
        let sight = Sight {
            timers: &running,
            vitals: sampler.sample(),
            exchange: Money::from_code("TRY").map(|own| ((2026, 12, 24), own)),
            clock: "Thursday, 2026-12-24, 21:00",
            apps: true,
            web: true,
            usage: true,
            acts: true,
            music: true,
            computer: true,
            looks: &looks,
            ..Sight::default()
        };
        let Some(question) = talk.ask(&text, Personality::default(), &sight, notes.as_ref()) else {
            continue;
        };
        let begun = Instant::now();
        let (reply, spent) = answer(&key, &question);
        match reply {
            Ok(reply) => {
                let (said, time) = (&reply.text, begun.elapsed().as_secs_f32());
                println!(
                    "Peeko: {said} [{time:.1} s, {:.2} cents, {spent:?}]",
                    spent.micros() as f64 / 1e4
                );
                let (wishes, conversions, apps) = (&reply.wishes, &reply.conversions, &reply.apps);
                if let Some(act) = reply.act {
                    println!("Does: {}", act.name());
                }
                let deeds = &reply.deeds;
                if !(reply.orders.is_empty() && reply.changes.is_empty() && deeds.is_empty()) {
                    println!("{:?} {:?} {deeds:?}", reply.orders, reply.changes);
                }
                if let Some(part) = reply.usage {
                    println!("Shows who uses the {}", part.name());
                }
                if !(wishes.is_empty() && conversions.is_empty() && apps.is_empty()) {
                    println!("{wishes:?} {conversions:?} {apps:?}");
                }
                if let Err(problem) = alarms::fulfil(&mut timers, &mut repeats, wishes, NOW, &|_| 0)
                {
                    println!("Not done: {}", words.say(&problem.text()));
                }
                let inquiry = reply.search.as_deref();
                if let Some(inquiry) = inquiry.and_then(|q| Inquiry::new(q, sight.clock)) {
                    println!("Looking up: {}", inquiry.question);
                    let begun = Instant::now();
                    let (finding, spent) = look_up(&key, &inquiry);
                    let time = begun.elapsed().as_secs_f32();
                    println!(
                        "[{time:.1} s, {:.2} cents, {spent:?}]",
                        spent.micros() as f64 / 1e4
                    );
                    match finding {
                        Ok(finding) => println!("Peeko: {}\n{:#?}", finding.said, finding.sources),
                        Err(error) => {
                            complain(error);
                        }
                    }
                }
                talk.answered(&text, said, reply.act);
                if let Some(notes) = &mut notes {
                    let sent = notes.clone();
                    let change = notes.update(&sent, &reply.remember, &reply.forget);
                    if change.is_some() {
                        println!("{}", notes.describe());
                    }
                }
            }
            Err(error) => {
                complain(error);
            }
        }
    }
}
