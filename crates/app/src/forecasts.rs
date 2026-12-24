//! Keeps the weather up to date in the background, and looks for places.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime};
use std::{env, thread};

use peekoro_core::weather::{Place, Weather};
use peekoro_weather::{Error, Found};

/// The service itself has something new every 15 minutes.
const EVERY: Duration = Duration::from_secs(30 * 60);
const AGAIN: Duration = Duration::from_secs(5 * 60);
/// How often to look at the clock. Waiting for the whole time at once would not count the time in
/// which the computer slept.
const GLANCE: Duration = Duration::from_secs(60);

pub enum Report {
    Weather(Place, Weather),
    Found(String, Result<Vec<Found>, Error>),
}

enum Wish {
    Place(Option<Place>),
    Search {
        name: String,
        languages: Vec<String>,
    },
}

/// Stops when dropped, after what it is just asking for.
pub struct Forecasts(Sender<Wish>);

/// Each one once, and that of the system's region if it is another one. Every language is asked for
/// on its own.
fn with_regional(mut languages: Vec<String>) -> Vec<String> {
    let regional = ["LC_ALL", "LC_TIME", "LC_NUMERIC", "LC_MONETARY"]
        .into_iter()
        .filter_map(|name| env::var(name).ok())
        .filter_map(|locale| Some(locale.split_once('_')?.0.to_owned()))
        .find(|language| !languages.contains(language));
    languages.extend(regional);
    languages.dedup();
    languages
}

impl Forecasts {
    pub fn start(place: Option<Place>, report: impl Fn(Report) + Send + 'static) -> Self {
        let (wishes, inbox) = mpsc::channel();
        thread::spawn(move || {
            let mut place = place;
            let mut asked: Option<(SystemTime, Duration)> = None;
            loop {
                let due = asked.is_none_or(|(at, pause)| {
                    // A clock that was set back is no reason to wait longer
                    at.elapsed().map_or(true, |elapsed| elapsed >= pause)
                });
                if let Some(place) = place.as_ref().filter(|_| due) {
                    let answer = peekoro_weather::weather(place);
                    let pause = if answer.is_ok() { EVERY } else { AGAIN };
                    asked = Some((SystemTime::now(), pause));
                    match answer {
                        Ok(weather) => report(Report::Weather(place.clone(), weather)),
                        Err(error) => eprintln!("peekoro: no weather: {error}"),
                    }
                }
                match inbox.recv_timeout(GLANCE) {
                    Ok(Wish::Place(new)) => {
                        place = new;
                        asked = None;
                    }
                    Ok(Wish::Search { name, languages }) => {
                        let found = peekoro_weather::search(&name, &with_regional(languages));
                        report(Report::Found(name, found));
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        Self(wishes)
    }

    pub fn set_place(&self, place: Option<Place>) {
        // Fails only when the thread is gone
        let _ = self.0.send(Wish::Place(place));
    }

    pub fn search(&self, name: String, languages: Vec<String>) {
        let _ = self.0.send(Wish::Search { name, languages });
    }
}
