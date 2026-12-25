//! Asks Open-Meteo for the weather. Another service only has to offer the same two functions.
//!
//! Its free service is for non-commercial use, and it asks for a visible link next to its data:
//! <https://open-meteo.com/en/terms>. The places come from GeoNames.

use peekoro_core::weather::{Day, Hour, Place, Sky, Weather};
pub use peekoro_web::Error;
use peekoro_web::get;
use serde::Deserialize;

const FORECAST: &str = "https://api.open-meteo.com/v1/forecast";
const SEARCH: &str = "https://geocoding-api.open-meteo.com/v1/search";
/// Some of them look the same, so more are asked for than shown.
const ASKED: &str = "10";
const SHOWN: usize = 3;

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
                "temperature_2m,apparent_temperature,weather_code,is_day,relative_humidity_2m,wind_speed_10m",
            ),
            (
                "hourly",
                "precipitation_probability,weather_code,temperature_2m,is_day",
            ),
            // A day, also with an answer that is two hours old
            ("forecast_hours", "26"),
            (
                "daily",
                "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,precipitation_sum,uv_index_max,sunrise,sunset",
            ),
            // The most there is
            ("forecast_days", "16"),
            // Otherwise a day would begin at midnight in London
            ("timezone", "auto"),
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

fn read_weather(text: &str) -> Option<Weather> {
    #[derive(Deserialize)]
    struct Answer {
        current: Current,
        hourly: Hourly,
        #[serde(default)]
        utc_offset_seconds: i64,
        daily: Daily,
    }
    #[derive(Deserialize)]
    struct Current {
        time: u64,
        temperature_2m: f32,
        apparent_temperature: f32,
        weather_code: u8,
        is_day: u8,
        relative_humidity_2m: Option<u8>,
        wind_speed_10m: Option<f32>,
    }
    #[derive(Deserialize)]
    struct Hourly {
        time: Vec<u64>,
        precipitation_probability: Vec<Option<u8>>,
        weather_code: Vec<Option<u8>>,
        temperature_2m: Vec<Option<f32>>,
        is_day: Vec<Option<u8>>,
    }

    #[derive(Deserialize)]
    struct Daily {
        time: Vec<i64>,
        weather_code: Vec<Option<u8>>,
        temperature_2m_max: Vec<Option<f32>>,
        temperature_2m_min: Vec<Option<f32>>,
        precipitation_probability_max: Vec<Option<u8>>,
        #[serde(default)]
        precipitation_sum: Vec<Option<f32>>,
        #[serde(default)]
        uv_index_max: Vec<Option<f32>>,
        #[serde(default)]
        sunrise: Vec<Option<u64>>,
        #[serde(default)]
        sunset: Vec<Option<u64>>,
    }

    fn at<T: Copy>(values: &[Option<T>], index: usize) -> Option<T> {
        values.get(index).copied().flatten()
    }

    let Answer {
        current,
        hourly,
        utc_offset_seconds,
        daily,
    } = serde_json::from_str(text).ok()?;
    // Where the sun stays up or down all day, the service says that it rises at midnight
    let turns = |i| Some(at(&daily.sunrise, i)? as i64 > *daily.time.get(i)?);
    let sun = |times, i| at(times, i).filter(|_| turns(i) == Some(true));
    let days = daily.time.iter().enumerate();
    let days = days
        .filter_map(|(i, midnight)| {
            Some(Day {
                // The offset is that of today, and an hour of summer time more or less would be on
                // the wrong side of midnight
                number: (midnight + utc_offset_seconds + 12 * 60 * 60).div_euclid(24 * 60 * 60),
                sky: Sky::from_wmo(at(&daily.weather_code, i)?)?,
                low: at(&daily.temperature_2m_min, i)?,
                high: at(&daily.temperature_2m_max, i)?,
                chance: at(&daily.precipitation_probability_max, i),
                rain: at(&daily.precipitation_sum, i),
                uv: at(&daily.uv_index_max, i),
                sunrise: sun(&daily.sunrise, i),
                sunset: sun(&daily.sunset, i),
            })
        })
        .collect();
    let hours = hourly
        .time
        .iter()
        .enumerate()
        // An hour the service knows nothing about is left out
        .filter_map(|(i, &from)| {
            Some(Hour {
                from,
                sky: Sky::from_wmo(at(&hourly.weather_code, i)?)?,
                temp: at(&hourly.temperature_2m, i)?,
                day: at(&hourly.is_day, i)? != 0,
                chance: at(&hourly.precipitation_probability, i)?,
            })
        })
        .collect();
    Some(Weather {
        taken: current.time,
        temp: current.temperature_2m,
        feels: current.apparent_temperature,
        sky: Sky::from_wmo(current.weather_code)?,
        day: current.is_day != 0,
        humidity: current.relative_humidity_2m,
        wind: current.wind_speed_10m,
        offset: utc_offset_seconds,
        hours,
        days,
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
        let text = r#"{"latitude":51.49,"utc_offset_seconds":10800,
            "current":{"time":1800000000,"interval":900,"temperature_2m":-3.2,
                "apparent_temperature":-8.3,"weather_code":3,"is_day":0,
                "relative_humidity_2m":82,"wind_speed_10m":13.7},
            "hourly":{"time":[1799998200,1800001800,1800005400],
                "precipitation_probability":[0,null,85],"weather_code":[3,61,73],
                "temperature_2m":[-3.0,-3.5,-4.0],"is_day":[1,0,0]},
            "daily":{"time":[1798059600,1798146000,1798236000,1798318800],
                "weather_code":[3,80,71,null],"temperature_2m_max":[10.7,14.7,1.0,2.0],
                "temperature_2m_min":[1.1,4.0,-2.2,1.0],
                "precipitation_probability_max":[10,83,null,5],
                "precipitation_sum":[0.4,6.0,null,0.0],"uv_index_max":[1.45,null,0.5,1.0],
                "sunrise":[1798087260,1798146000,1798260000,1798346400],
                "sunset":[1798120260,1798232400,1798293000,1798379400]}}"#;
        let weather = read_weather(text).unwrap();
        assert_eq!((weather.temp, weather.feels), (-3.2, -8.3));
        assert_eq!((weather.sky, weather.day), (Sky::Cloudy, false));
        assert_eq!((weather.humidity, weather.wind), (Some(82), Some(13.7)));
        assert_eq!(weather.offset, 10_800);
        let hours = weather.hours.iter().map(|hour| (hour.temp, hour.day));
        assert_eq!(hours.collect::<Vec<_>>(), [(-3.0, true), (-4.0, false)]);
        assert_eq!(
            (weather.days[0].rain, weather.days[0].uv),
            (Some(0.4), Some(1.45))
        );
        assert_eq!(weather.days[0].sunrise, Some(1_798_087_260));
        assert_eq!(
            (weather.days[1].sunrise, weather.days[1].sunset),
            (None, None)
        );
        assert_eq!(weather.coming(1_800_000_000), Some((Sky::Snow, 90)));
        let days = weather
            .days
            .iter()
            .map(|day| (day.number, day.sky, day.chance));
        // 24 December 2026 in Istanbul. The third begins an hour late, as after summer time
        let expected = [
            (20_811, Sky::Cloudy, Some(10)),
            (20_812, Sky::Rain, Some(83)),
            (20_813, Sky::Snow, None),
        ];
        assert_eq!(days.collect::<Vec<_>>(), expected);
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
        let weather = weather(&found[0].place).unwrap();
        assert_eq!(weather.columns(weather.taken).len(), 8);
        assert_eq!(weather.week(weather.taken).len(), 7);
        assert_eq!(weather.facts(weather.taken).len(), 6);
        // It knows nothing about the last two days of some places in the morning
        assert!((14..=16).contains(&weather.days.len()));
        assert_eq!(weather.days[0].number as u64, weather.taken / 86_400);
    }
}
