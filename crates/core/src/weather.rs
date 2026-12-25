//! The weather at the place the user chose, and what of it is worth mentioning.

/// Older than this, it says nothing about now any more.
const FRESH_FOR: u64 = 2 * 60 * 60;
use crate::acts::Act;
use crate::timers::written_day;
use crate::words::Text;

/// How far ahead rain or snow is worth a word, in seconds.
const SOON: u64 = 2 * 60 * 60;
/// Percent from which it is likely enough to mention.
const LIKELY: u8 = 60;
const HOUR: u64 = 60 * 60;
/// Forecasts waver, and showers come and go. One announcement has to do for this long.
const QUIET_FOR: u64 = 3 * HOUR;
const DAY: i64 = 24 * 60 * 60;
/// One column of the page stands for so many hours, and there are so many columns.
const TOGETHER: u64 = 3;
const COLUMNS: u64 = 8;
const WEEK: usize = 7;
/// How many blocks show where the temperatures of a day lie in the week.
pub const BLOCKS: u8 = 13;
/// Felt temperatures.
const COLD: f32 = 3.0;
const WARM: f32 = 28.0;

/// From the best to the worst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sky {
    Clear,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

impl Sky {
    /// From the WMO code that weather services use.
    pub fn from_wmo(code: u8) -> Option<Self> {
        Some(match code {
            0 | 1 => Sky::Clear,
            2 | 3 => Sky::Cloudy,
            45 | 48 => Sky::Fog,
            51..=67 | 80..=82 => Sky::Rain,
            71..=77 | 85 | 86 => Sky::Snow,
            95..=99 => Sky::Storm,
            _ => return None,
        })
    }

    fn name(self) -> Text {
        Text::new(match self {
            Sky::Clear => "sky-clear",
            Sky::Cloudy => "sky-cloudy",
            Sky::Fog => "sky-fog",
            Sky::Rain => "sky-rain",
            Sky::Snow => "sky-snow",
            Sky::Storm => "sky-storm",
        })
    }

    pub fn is_wet(self) -> bool {
        matches!(self, Sky::Rain | Sky::Snow | Sky::Storm)
    }
}

/// Times are seconds since 1970, temperatures are Celsius.
#[derive(Debug, Clone, PartialEq)]
pub struct Weather {
    pub taken: u64,
    pub temp: f32,
    pub feels: f32,
    pub sky: Sky,
    pub day: bool,
    /// Percent.
    pub humidity: Option<u8>,
    /// Kilometres per hour.
    pub wind: Option<f32>,
    /// Seconds the clock of the place is ahead of UTC.
    pub offset: i64,
    pub hours: Vec<Hour>,
    /// From today on.
    pub days: Vec<Day>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Day {
    /// Since 1970, on the clock of the place.
    pub number: i64,
    pub sky: Sky,
    pub low: f32,
    pub high: f32,
    /// Percent, of rain or snow.
    pub chance: Option<u8>,
    /// Millimetres, of rain or melted snow.
    pub rain: Option<f32>,
    /// The highest UV index.
    pub uv: Option<f32>,
    /// Missing where the sun stays up or down.
    pub sunrise: Option<u64>,
    pub sunset: Option<u64>,
}

impl Day {
    /// For an AI, and short, because every word of it is paid for with every question.
    pub fn describe(&self) -> String {
        let sky = match self.sky {
            Sky::Clear => "clear",
            Sky::Cloudy => "cloudy",
            Sky::Fog => "fog",
            Sky::Rain => "rain",
            Sky::Snow => "snow",
            Sky::Storm => "storm",
        };
        let (low, high) = (self.low.round() as i32, self.high.round() as i32);
        let chance = self.chance.map(|chance| format!(", {chance}%"));
        let day = written_day(self.number);
        format!(
            "{day}: {low} to {high} °C, {sky}{}",
            chance.unwrap_or_default()
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hour {
    pub from: u64,
    pub sky: Sky,
    pub temp: f32,
    /// The sun is up.
    pub day: bool,
    /// Percent.
    pub chance: u8,
}

/// Three hours in one: how warm it is when they begin, and the worst that falls in them.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// On the clock of the place, such as 09.
    pub hour: String,
    pub sky: Sky,
    pub temp: f32,
    pub day: bool,
    pub chance: u8,
}

/// The first block that is lit for a day, and the first one after it that is not.
pub fn blocks(days: &[Day]) -> Vec<(u8, u8)> {
    let coldest = days.iter().map(|day| day.low).fold(f32::MAX, f32::min);
    let warmest = days.iter().map(|day| day.high).fold(f32::MIN, f32::max);
    let range = (warmest - coldest).max(1.0);
    let place = |temp: f32| ((temp - coldest) / range * f32::from(BLOCKS)).round() as u8;
    let lit = |day: &Day| {
        let from = place(day.low).min(BLOCKS - 1);
        (from, place(day.high).clamp(from + 1, BLOCKS))
    };
    days.iter().map(lit).collect()
}

impl Weather {
    pub fn is_fresh(&self, now: u64) -> bool {
        now.abs_diff(self.taken) < FRESH_FOR
    }

    /// The rain, snow or storm that is about to begin, and in how many minutes. Nothing while it is
    /// already coming down.
    pub fn coming(&self, now: u64) -> Option<(Sky, u64)> {
        if self.sky.is_wet() || !self.is_fresh(now) {
            return None;
        }
        self.hours
            .iter()
            .filter(|hour| hour.from + HOUR > now && hour.from <= now + SOON)
            .find(|hour| hour.sky.is_wet() && hour.chance >= LIKELY)
            .map(|hour| (hour.sky, hour.from.saturating_sub(now) / 60))
    }
}

/// What the page shows.
impl Weather {
    fn local(&self, at: u64) -> i64 {
        at as i64 + self.offset
    }

    /// The next 24 hours.
    pub fn columns(&self, now: u64) -> Vec<Column> {
        let hours = self.hours.iter().filter(|hour| hour.from + HOUR > now);
        let Some(start) = hours.clone().map(|hour| hour.from).next() else {
            return Vec::new();
        };
        (0..COLUMNS)
            .filter_map(|index| {
                let from = start + index * TOGETHER * HOUR;
                let within = from..from + TOGETHER * HOUR;
                let part = hours.clone().filter(|hour| within.contains(&hour.from));
                let first = part.clone().next()?;
                let worst = part.clone().map(|hour| hour.sky).filter(|sky| sky.is_wet());
                Some(Column {
                    hour: format!("{:02}", self.local(from).rem_euclid(DAY) / HOUR as i64),
                    sky: worst.max().unwrap_or(first.sky),
                    temp: first.temp,
                    day: first.day,
                    chance: part.map(|hour| hour.chance).max()?,
                })
            })
            .collect()
    }

    /// Today and the days after it. The answer may be from before midnight.
    pub fn week(&self, now: u64) -> &[Day] {
        let today = self.local(now).div_euclid(DAY);
        let start = self.days.partition_point(|day| day.number < today);
        let days = &self.days[start..];
        &days[..days.len().min(WEEK)]
    }

    /// Names and values, only of what is known.
    pub fn facts(&self, now: u64) -> Vec<(Text, Text)> {
        let today = self.week(now).first();
        let time = |at: u64| {
            let minutes = self.local(at).rem_euclid(DAY) / 60;
            Text::Exactly(format!("{:02}:{:02}", minutes / 60, minutes % 60))
        };
        let whole = |id, value: f32| Text::new(id).number("n", value.round() as i32);
        let fact = |name, value: Option<Text>| Some((Text::new(name), value?));
        // Two columns, filled row by row
        [
            fact("fact-wind", self.wind.map(|wind| whole("fact-kmh", wind))),
            fact("fact-sunrise", today.and_then(|day| day.sunrise).map(time)),
            fact(
                "fact-humidity",
                self.humidity
                    .map(|part| Text::new("percent").number("n", part)),
            ),
            fact("fact-sunset", today.and_then(|day| day.sunset).map(time)),
            fact(
                "fact-uv",
                today.and_then(|day| day.uv).map(|uv| {
                    let level = match uv.round() as i32 {
                        ..=2 => "fact-uv_low",
                        3..=5 => "fact-uv_moderate",
                        6..=7 => "fact-uv_high",
                        8..=10 => "fact-uv_higher",
                        _ => "fact-uv_extreme",
                    };
                    whole(level, uv)
                }),
            ),
            fact(
                "fact-rain",
                today.and_then(|day| day.rain).map(|rain| {
                    let text = if rain > 0.0 && rain < 9.95 {
                        format!("{rain:.1}")
                    } else {
                        format!("{rain:.0}")
                    };
                    Text::new("fact-mm").number("n", text)
                }),
            ),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Below the name of the place, next to the temperature.
    pub fn outlook(&self) -> Text {
        let (temp, feels) = (self.temp.round() as i32, self.feels.round() as i32);
        if feels == temp {
            self.sky.name()
        } else {
            Text::new("sky-feels")
                .text("sky", self.sky.name())
                .number("feels", feels)
        }
    }
}

impl Weather {
    /// What Peeko does about it, if anything.
    pub fn act(&self, now: u64) -> Option<Act> {
        if !self.is_fresh(now) {
            return None;
        }
        match self.coming(now).map_or(self.sky, |(sky, _)| sky) {
            Sky::Rain | Sky::Storm => Some(Act::Rain),
            Sky::Snow => Some(Act::Snow),
            _ if self.feels <= COLD => Some(Act::Cold),
            Sky::Clear if self.day && self.feels >= WARM => Some(Act::Sun),
            _ => None,
        }
    }

    /// What Peeko says about what is coming.
    pub fn news(&self, now: u64) -> Option<Text> {
        let (sky, minutes) = self.coming(now)?;
        let lines = match sky {
            Sky::Snow => ["say-snow-now", "say-snow-soon", "say-snow-later"],
            Sky::Storm => ["say-storm-now", "say-storm-soon", "say-storm-later"],
            _ => ["say-rain-now", "say-rain-soon", "say-rain-later"],
        };
        Some(Text::new(match minutes {
            0..=15 => lines[0],
            16..=60 => lines[1],
            _ => lines[2],
        }))
    }

    /// How it is right now, in a few words.
    pub fn summary(&self) -> Text {
        let (temp, feels) = (self.temp.round() as i32, self.feels.round() as i32);
        let text = if feels == temp {
            Text::new("outside")
        } else {
            Text::new("outside-feels").number("feels", feels)
        };
        text.number("temp", temp).text("sky", self.sky.name())
    }
}

/// Remembers what has been announced.
#[derive(Debug, Default)]
pub struct Herald(Option<u64>);

impl Herald {
    /// Whether what is coming should be announced now.
    pub fn is_due(&mut self, weather: &Weather, now: u64) -> bool {
        let due = weather.coming(now).is_some()
            && self.0.is_none_or(|last| now.abs_diff(last) >= QUIET_FOR);
        if due {
            self.0 = Some(now);
        }
        due
    }
}

/// Where the weather is asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub name: String,
    latitude: f64,
    longitude: f64,
}

impl Place {
    pub fn new(name: &str, latitude: f64, longitude: f64) -> Option<Self> {
        // The name ends up in a file with one value per line
        let name: String = name
            .chars()
            .filter(|c| !c.is_control() && !matches!(c, '"' | '|'))
            .collect();
        let name = name.trim();
        let known = (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude);
        // About a kilometre: enough for the weather, and all the service gets to know
        let round = |degrees: f64| (degrees * 100.0).round() / 100.0;
        (known && !name.is_empty()).then(|| Self {
            name: name.into(),
            latitude: round(latitude),
            longitude: round(longitude),
        })
    }

    pub fn latitude(&self) -> f64 {
        self.latitude
    }

    pub fn longitude(&self) -> f64 {
        self.longitude
    }

    /// Reads it from the text of the settings file.
    pub fn parse(text: &str) -> Option<Self> {
        let value = text.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "place").then(|| value.trim().trim_matches('"'))
        })?;
        let mut parts = value.split('|');
        let (name, latitude, longitude) = (parts.next()?, parts.next()?, parts.next()?);
        Self::new(name, latitude.parse().ok()?, longitude.parse().ok()?)
    }

    pub fn to_text(&self) -> String {
        let Self {
            name,
            latitude,
            longitude,
        } = self;
        format!("place = \"{name}|{latitude}|{longitude}\"\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use crate::words::{Language, Words};

    const NOW: u64 = 1_800_000_000;

    fn dry(hours: &[(i64, Sky, u8)]) -> Weather {
        Weather {
            taken: NOW,
            temp: 12.0,
            feels: 10.0,
            sky: Sky::Cloudy,
            day: true,
            humidity: Some(82),
            wind: Some(13.6),
            offset: 3 * 60 * 60,
            days: Vec::new(),
            hours: hours
                .iter()
                .map(|&(minutes, sky, chance)| Hour {
                    from: NOW.saturating_add_signed(minutes * 60),
                    sky,
                    temp: minutes as f32 / 60.0,
                    day: false,
                    chance,
                })
                .collect(),
        }
    }

    fn day(number: i64, low: f32, high: f32) -> Day {
        Day {
            number,
            sky: Sky::Cloudy,
            low,
            high,
            chance: None,
            rain: Some(0.44),
            uv: Some(5.6),
            sunrise: Some(NOW),
            sunset: None,
        }
    }

    #[test]
    fn three_hours_become_one_without_hiding_the_rain() {
        // 11:00 at the place, and the hour before is over
        let mut hours: Vec<_> = (-1..30).map(|at| (at * 60, Sky::Clear, 5)).collect();
        hours[3] = (120, Sky::Storm, 40);
        hours[4] = (180, Sky::Rain, 70);
        hours[5] = (240, Sky::Snow, 20);
        let columns = dry(&hours).columns(NOW);
        let shown: Vec<_> = columns
            .iter()
            .map(|column| (column.hour.as_str(), column.sky, column.temp, column.chance))
            .collect();
        assert_eq!(shown.len(), 8);
        assert_eq!(shown[0], ("11", Sky::Storm, 0.0, 40));
        assert_eq!(shown[1], ("14", Sky::Snow, 3.0, 70));
        assert_eq!(shown[7], ("08", Sky::Clear, 21.0, 5));
        // Half an hour later it is still the same hour
        assert_eq!(dry(&hours).columns(NOW + 1800)[0].hour, "11");
        assert_eq!(dry(&[]).columns(NOW), []);
    }

    #[test]
    fn a_gap_in_the_hours_does_not_move_the_others() {
        let hours = [(0, Sky::Clear, 0), (400, Sky::Clear, 0)];
        let columns = dry(&hours).columns(NOW);
        let shown: Vec<_> = columns.iter().map(|column| column.hour.as_str()).collect();
        assert_eq!(shown, ["11", "17"]);
    }

    #[test]
    fn the_week_begins_today_by_the_clock_of_the_place() {
        let today = NOW as i64 / DAY;
        let days = (today - 1..today + 12).map(|number| day(number, 1.0, 2.0));
        let mut weather = Weather {
            days: days.collect(),
            ..dry(&[])
        };
        let numbers = |weather: &Weather| {
            let days = weather.week(NOW).iter();
            days.map(|day| day.number - today).collect::<Vec<_>>()
        };
        assert_eq!(numbers(&weather), [0, 1, 2, 3, 4, 5, 6]);
        weather.offset = -9 * 60 * 60;
        assert_eq!(numbers(&weather)[0], -1);
        weather.days.clear();
        assert_eq!(weather.week(NOW), []);
    }

    #[test]
    fn the_blocks_show_where_a_day_lies_in_the_week() {
        let week = [
            (4.0, 9.0),
            (0.0, 4.0),
            (1.0, 7.0),
            (4.0, 13.0),
            (12.9, 13.0),
        ];
        let days = week.map(|(low, high)| day(0, low, high));
        let expected = [(4, 9), (0, 4), (1, 7), (4, 13), (12, 13)];
        assert_eq!(blocks(&days), expected);
        // Something is never shown as nothing
        assert_eq!(blocks(&[day(0, -5.0, -5.0)]), [(0, 1)]);
        assert_eq!(blocks(&[]), []);
    }

    #[test]
    fn tells_only_facts_it_knows() {
        let words = Words::new(Language::English);
        let mut weather = Weather {
            days: vec![day(NOW as i64 / DAY, 1.0, 2.0)],
            ..dry(&[])
        };
        let told = |weather: &Weather| {
            let facts = weather.facts(NOW).into_iter();
            facts
                .map(|(name, value)| format!("{}: {}", words.say(&name), words.say(&value)))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            told(&weather),
            [
                "Wind: 14 km/h",
                "Sunrise: 11:00",
                "Humidity: 82%",
                "UV: 6, high",
                "Rain or snow: 0.4 mm"
            ]
        );
        weather.days.clear();
        weather.wind = None;
        assert_eq!(told(&weather), ["Humidity: 82%"]);
    }

    #[test]
    fn announces_only_likely_rain_that_begins_soon() {
        let rain = |minutes, chance| dry(&[(minutes, Sky::Rain, chance)]).coming(NOW);
        assert_eq!(rain(50, 80), Some((Sky::Rain, 50)));
        assert_eq!(rain(-20, 80), Some((Sky::Rain, 0)), "this hour");
        assert_eq!(rain(-70, 80), None, "over");
        assert_eq!(rain(50, 40), None);
        assert_eq!(rain(180, 90), None);
        let later = dry(&[(10, Sky::Cloudy, 90), (70, Sky::Snow, 70)]);
        assert_eq!(later.coming(NOW), Some((Sky::Snow, 70)));
    }

    #[test]
    fn says_nothing_new_while_it_rains_or_when_the_news_is_old() {
        let mut weather = dry(&[(30, Sky::Rain, 90)]);
        weather.sky = Sky::Rain;
        assert_eq!(weather.coming(NOW), None);
        let old = dry(&[(180, Sky::Rain, 90)]);
        assert!(!old.is_fresh(NOW + FRESH_FOR));
        assert_eq!(old.coming(NOW + FRESH_FOR), None);
    }

    #[test]
    fn announces_a_shower_once() {
        let mut herald = Herald::default();
        assert!(!herald.is_due(&dry(&[]), NOW));
        let mut weather = dry(&[(30, Sky::Rain, 90)]);
        assert!(herald.is_due(&weather, NOW));
        assert!(!herald.is_due(&weather, NOW + 600));
        weather.taken += QUIET_FOR;
        weather.hours[0].from += QUIET_FOR;
        assert!(herald.is_due(&weather, NOW + QUIET_FOR));
    }

    #[test]
    fn tells_a_day_in_a_few_words() {
        let mut day = Day {
            number: 20_819,
            sky: Sky::Snow,
            low: -3.6,
            high: -0.4,
            chance: Some(83),
            ..day(0, 0.0, 0.0)
        };
        assert_eq!(day.describe(), "Friday, 2027-01-01: -4 to 0 °C, snow, 83%");
        day.chance = None;
        assert_eq!(day.describe(), "Friday, 2027-01-01: -4 to 0 °C, snow");
    }

    #[test]
    fn dresses_for_the_weather() {
        let act = |sky, feels, day| {
            Weather {
                sky,
                feels,
                day,
                ..dry(&[])
            }
            .act(NOW)
        };
        assert_eq!(act(Sky::Storm, 20.0, true), Some(Act::Rain));
        assert_eq!(act(Sky::Snow, -5.0, true), Some(Act::Snow));
        assert_eq!(act(Sky::Cloudy, -5.0, false), Some(Act::Cold));
        assert_eq!(act(Sky::Clear, 30.0, true), Some(Act::Sun));
        assert_eq!(act(Sky::Clear, 30.0, false), None, "no sunglasses at night");
        assert_eq!(act(Sky::Cloudy, 15.0, true), None);
        let coming = dry(&[(30, Sky::Rain, 90)]);
        assert_eq!(coming.act(NOW), Some(Act::Rain));
        assert_eq!(coming.act(NOW + FRESH_FOR), None);
    }

    #[test]
    fn announces_every_kind_of_wet() {
        for sky in [Sky::Rain, Sky::Snow, Sky::Storm] {
            for minutes in [0, 40, 100] {
                assert!(dry(&[(minutes, sky, 90)]).news(NOW).is_some());
            }
        }
        assert_eq!(dry(&[]).news(NOW), None);
    }

    #[test]
    fn a_place_survives_being_written_down_next_to_the_settings() {
        for (name, latitude, longitude) in [
            ("Iğdır", 39.9237, 44.045),
            ("St. John's #1", -33.0, -180.0),
            ("a = \"b\" | c\nd", 0.0, 0.004),
        ] {
            let place = Place::new(name, latitude, longitude).unwrap();
            let text = Settings::default().to_text() + &place.to_text();
            assert_eq!(Place::parse(&text), Some(place));
            assert_eq!(Settings::parse(&text), Settings::default());
        }
    }

    #[test]
    fn a_damaged_place_is_no_place() {
        for text in [
            "",
            "place = \"\"",
            "place = \"Ankara\"",
            "place = \"Ankara|91|0\"",
            "place = \"Ankara|NaN|0\"",
            "place = \"|1|2\"",
        ] {
            assert_eq!(Place::parse(text), None, "{text}");
        }
    }

    #[test]
    fn unknown_codes_are_not_guessed() {
        assert_eq!(Sky::from_wmo(63), Some(Sky::Rain));
        assert_eq!(Sky::from_wmo(75), Some(Sky::Snow));
        assert_eq!(Sky::from_wmo(42), None);
    }
}
