//! Talks with Peeko in a terminal.
//!
//! cargo run -p peekoro-chat --example talk -- key       keeps a key in the system's password store
//! cargo run -p peekoro-chat --example talk              talks, with that key
//! cargo run -p peekoro-chat --example talk -- forget    forgets the key

use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};
use std::{env, thread};

use peekoro_chat::{Key, answer, key};
use peekoro_core::chat::{Personality, Sight, Talk, Trouble};
use peekoro_core::words::{Language, Words};
use peekoro_system::Sampler;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().nth(1).as_deref() {
        None => talk()?,
        Some("key") => {
            let text = rpassword::prompt_password("Key (stays hidden): ")?;
            key::save(&Key::new(&text).ok_or("That is not a key.")?)?;
            println!("Kept in the system's password store.");
        }
        Some("forget") => key::forget()?,
        Some(other) => return Err(format!("{other}? Only key or forget.").into()),
    }
    Ok(())
}

fn talk() -> io::Result<()> {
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
        let sight = Sight {
            vitals: sampler.sample(),
            ..Sight::default()
        };
        let Some(question) = talk.ask(&text, Personality::default(), &sight) else {
            continue;
        };
        let begun = Instant::now();
        match answer(&key, &question) {
            Ok(said) => {
                println!("Peeko: {said} [{:.1} s]", begun.elapsed().as_secs_f32());
                talk.answered(&text, &said);
            }
            Err(error) => {
                complain(error);
            }
        }
    }
}
