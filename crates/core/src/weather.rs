//! The weather at the place the user chose, and what of it is worth mentioning.

/// Older than this, it says nothing about now any more.
const FRESH_FOR: u64 = 2 * 60 * 60;
/// How far ahead rain or snow is worth a word, in seconds.
const SOON: u64 = 2 * 60 * 60;
/// Percent from which it is likely enough to mention.
const LIKELY: u8 = 60;
const HOUR: u64 = 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    pub hours: Vec<Hour>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hour {
    pub from: u64,
    pub sky: Sky,
    /// Percent.
    pub chance: u8,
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

    const NOW: u64 = 1_800_000_000;

    fn dry(hours: &[(i64, Sky, u8)]) -> Weather {
        Weather {
            taken: NOW,
            temp: 12.0,
            feels: 10.0,
            sky: Sky::Cloudy,
            day: true,
            hours: hours
                .iter()
                .map(|&(minutes, sky, chance)| Hour {
                    from: NOW.saturating_add_signed(minutes * 60),
                    sky,
                    chance,
                })
                .collect(),
        }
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
