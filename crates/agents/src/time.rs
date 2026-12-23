/// Seconds since 1970 of a time like "2026-12-23T13:50:00+00:00".
pub fn seconds(text: &str) -> Option<u64> {
    let (date, time) = text.split_once('T')?;
    let zone = time.find(['Z', '+', '-'])?;
    let (clock, east) = (&time[..zone], offset(&time[zone..])?);
    let [year, month, day] = numbers(date, '-')?;
    let [hour, minute, second] = numbers(clock.split('.').next()?, ':')?;
    let valid = (1..=12).contains(&month) && (1..=31).contains(&day);
    if !valid || hour > 23 || minute > 59 || second > 60 || !(1970..=9999).contains(&year) {
        return None;
    }
    // Counts years from March, so that a leap day is the last of its year
    let year = if month > 2 { year } else { year - 1 };
    let days_before = year * 365 + year / 4 - year / 100 + year / 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = days_before + day_of_year - 719_468;
    let local = days * 86_400 + hour * 3600 + minute * 60 + second;
    u64::try_from(local - east).ok()
}

fn offset(text: &str) -> Option<i64> {
    if text == "Z" {
        return Some(0);
    }
    let sign = if text.starts_with('-') { -1 } else { 1 };
    let [hours, minutes] = numbers(&text[1..], ':')?;
    Some(sign * (hours * 3600 + minutes * 60))
}

fn numbers<const N: usize>(text: &str, separator: char) -> Option<[i64; N]> {
    let parts: Option<Vec<i64>> = text
        .split(separator)
        .map(|part| part.parse::<u32>().ok().map(i64::from))
        .collect();
    parts?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::seconds;

    #[test]
    fn reads_times_of_any_zone() {
        for (text, expected) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2000-02-29T12:00:00Z", 951_825_600),
            ("2026-12-23T13:50:00+00:00", 1_798_033_800),
            ("2026-12-23T16:50:00.123+03:00", 1_798_033_800),
            ("2026-12-23T08:50:00-05:00", 1_798_033_800),
        ] {
            assert_eq!(seconds(text), Some(expected), "{text}");
        }
    }

    #[test]
    fn refuses_what_is_not_a_time() {
        for text in [
            "",
            "tomorrow",
            "2026-13-01T00:00:00Z",
            "2026-12-23",
            "2026-12-23T13:50:00",
            "2026-12-23T13:50Z",
            "2026-12-23T1é:50:00Z",
            "99999999999-01-01T00:00:00Z",
            "1970-01-01T00:00:00+03:00",
        ] {
            assert_eq!(seconds(text), None, "{text}");
        }
    }
}
