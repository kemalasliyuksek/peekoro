//! Asks Open-Meteo for the weather. Another service only has to offer the same two functions.
//!
//! Its free service is for non-commercial use, and it asks for a visible link next to its data:
//! <https://open-meteo.com/en/terms>. The places come from GeoNames.

use std::fmt;
use std::time::Duration;

use peekoro_core::weather::{Hour, Place, Sky, Weather};
use serde::Deserialize;

const FORECAST: &str = "https://api.open-meteo.com/v1/forecast";
const SEARCH: &str = "https://geocoding-api.open-meteo.com/v1/search";
const TIMEOUT: Duration = Duration::from_secs(15);
/// The answers have a few kilobytes.
const LONGEST: u64 = 256 * 1024;
/// Some of them look the same, so more are asked for than shown.
const ASKED: &str = "10";
const SHOWN: usize = 3;

#[derive(Debug)]
pub enum Error {
    /// No connection, or the service refused.
    Unreachable(Box<ureq::Error>),
    /// The answer makes no sense.
    Unclear,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Unreachable(error) => write!(f, "{error}"),
            Error::Unclear => write!(f, "unexpected answer"),
        }
    }
}

impl std::error::Error for Error {}

/// A place to choose from, with what tells it apart from others of the same name.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub place: Place,
    pub region: String,
    people: u32,
}

/// Blocks until the answer is there.
pub fn weather(place: &Place) -> Result<Weather, Error> {
    let text = get(
        FORECAST,
        &[
            ("latitude", &place.latitude().to_string()),
            ("longitude", &place.longitude().to_string()),
            (
                "current",
                "temperature_2m,apparent_temperature,weather_code,is_day",
            ),
            ("hourly", "precipitation_probability,weather_code"),
            ("forecast_hours", "6"),
            ("timeformat", "unixtime"),
        ],
    )?;
    read_weather(&text).ok_or(Error::Unclear)
}

/// Blocks until the answers are there. `languages` are two-letter codes. The service only knows the
/// names of a place in the language it is asked in, so someone who writes in another one than the
/// system's would find villages instead of the city.
pub fn search(name: &str, languages: &[String]) -> Result<Vec<Found>, Error> {
    let mut answers = Vec::new();
    for language in languages {
        let query = [("name", name), ("count", ASKED), ("language", language)];
        answers.push(read_places(&get(SEARCH, &query)?).ok_or(Error::Unclear)?);
    }
    Ok(choose(answers))
}

/// The biggest places first, each one once.
fn choose(answers: Vec<Vec<Found>>) -> Vec<Found> {
    let mut chosen: Vec<Found> = Vec::new();
    for found in answers.into_iter().flatten() {
        let same = |f: &Found| {
            let spot = |f: &Found| (f.place.latitude(), f.place.longitude());
            spot(f) == spot(&found)
                || (&f.place.name, &f.region) == (&found.place.name, &found.region)
        };
        if !chosen.iter().any(same) {
            chosen.push(found);
        }
    }
    chosen.sort_by_key(|found| std::cmp::Reverse(found.people));
    chosen.truncate(SHOWN);
    chosen
}

fn get(url: &str, query: &[(&str, &str)]) -> Result<String, Error> {
    let unreachable = |error| Error::Unreachable(Box::new(error));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .https_only(true)
        .user_agent(concat!("Peekoro/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let request = agent.get(url).query_pairs(query.iter().copied());
    let mut response = request.call().map_err(unreachable)?;
    let body = response.body_mut().with_config().limit(LONGEST);
    body.read_to_string().map_err(unreachable)
}

fn read_weather(text: &str) -> Option<Weather> {
    #[derive(Deserialize)]
    struct Answer {
        current: Current,
        hourly: Hourly,
    }
    #[derive(Deserialize)]
    struct Current {
        time: u64,
        temperature_2m: f32,
        apparent_temperature: f32,
        weather_code: u8,
        is_day: u8,
    }
    #[derive(Deserialize)]
    struct Hourly {
        time: Vec<u64>,
        precipitation_probability: Vec<Option<u8>>,
        weather_code: Vec<Option<u8>>,
    }

    let Answer { current, hourly } = serde_json::from_str(text).ok()?;
    let hours = hourly
        .time
        .into_iter()
        .zip(hourly.precipitation_probability)
        .zip(hourly.weather_code)
        // An hour the service knows nothing about is left out
        .filter_map(|((from, chance), code)| {
            Some(Hour {
                from,
                sky: Sky::from_wmo(code?)?,
                chance: chance?,
            })
        })
        .collect();
    Some(Weather {
        taken: current.time,
        temp: current.temperature_2m,
        feels: current.apparent_temperature,
        sky: Sky::from_wmo(current.weather_code)?,
        day: current.is_day != 0,
        hours,
    })
}

fn read_places(text: &str) -> Option<Vec<Found>> {
    #[derive(Deserialize)]
    struct Answer {
        // Missing when nothing was found
        #[serde(default)]
        results: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        name: String,
        latitude: f64,
        longitude: f64,
        country: Option<String>,
        admin1: Option<String>,
        population: Option<u32>,
    }

    let answer: Answer = serde_json::from_str(text).ok()?;
    let mut found: Vec<Found> = Vec::new();
    for entry in answer.results {
        let Some(place) = Place::new(&entry.name, entry.latitude, entry.longitude) else {
            continue;
        };
        let mut region: Vec<String> = [entry.admin1, entry.country]
            .into_iter()
            .flatten()
            .filter(|part| *part != entry.name)
            .collect();
        region.dedup();
        found.push(Found {
            place,
            region: region.join(", "),
            people: entry.population.unwrap_or(0),
        });
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_weather_and_skips_unknown_hours() {
        let text = r#"{"latitude":51.49,"utc_offset_seconds":0,
            "current":{"time":1800000000,"interval":900,"temperature_2m":-3.2,
                "apparent_temperature":-8.3,"weather_code":3,"is_day":0},
            "hourly":{"time":[1799998200,1800001800,1800005400],
                "precipitation_probability":[0,null,85],"weather_code":[3,61,73]}}"#;
        let weather = read_weather(text).unwrap();
        assert_eq!((weather.temp, weather.feels), (-3.2, -8.3));
        assert_eq!((weather.sky, weather.day), (Sky::Cloudy, false));
        assert_eq!(weather.hours.len(), 2);
        assert_eq!(weather.coming(1_800_000_000), Some((Sky::Snow, 90)));
    }

    #[test]
    fn an_answer_that_makes_no_sense_is_refused() {
        for text in ["", "<html>", "{}", r#"{"error":true,"reason":"limit"}"#] {
            assert_eq!(read_weather(text), None);
        }
        assert_eq!(read_places("<html>"), None);
    }

    #[test]
    fn places_with_the_same_name_can_be_told_apart() {
        let text = r#"{"results":[
            {"name":"Londra","latitude":51.50853,"longitude":-0.12574,"country":"Birleşik Krallık","admin1":"İngiltere"},
            {"name":"London","latitude":42.98339,"longitude":-81.23304,"country":"Kanada","admin1":"Ontario"},
            {"name":"Singapore","latitude":1.28967,"longitude":103.85007,"country":"Singapore"},
            {"name":"Nowhere","latitude":100.0,"longitude":0.0}]}"#;
        let found = read_places(text).unwrap();
        let regions: Vec<_> = found.iter().map(|f| f.region.as_str()).collect();
        assert_eq!(
            regions,
            ["İngiltere, Birleşik Krallık", "Ontario, Kanada", ""]
        );
        assert_eq!(found[0].place.latitude(), 51.51);
        assert_eq!(read_places(r#"{"generationtime_ms":0.5}"#), Some(vec![]));
    }

    #[test]
    fn the_city_comes_before_villages_that_sound_like_it() {
        let place = |name: &str, latitude, region: &str, people| Found {
            place: Place::new(name, latitude, 10.0).unwrap(),
            region: region.into(),
            people,
        };
        let english = vec![
            place("Londra", 26.5, "India", 0),
            place("Londra", 27.5, "India", 0),
        ];
        let turkish = vec![
            place("Londra", 51.5, "İngiltere", 9_000_000),
            place("Londra", 26.5, "Hindistan", 0),
        ];
        let chosen = choose(vec![english, turkish]);
        let regions: Vec<_> = chosen.iter().map(|f| f.region.as_str()).collect();
        assert_eq!(regions, ["İngiltere", "India"]);
    }

    #[test]
    #[ignore = "needs the internet"]
    fn the_service_still_answers_like_this() {
        let found = search("Londra", &["en".into(), "tr".into()]).unwrap();
        assert_eq!(found[0].place.latitude(), 51.51);
        assert!(!weather(&found[0].place).unwrap().hours.is_empty());
    }
}
