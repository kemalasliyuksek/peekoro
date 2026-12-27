//! Asks Frankfurter what money costs. Another service only has to offer the same function.
//!
//! It is free for every use and blends the rates of many central banks, once a day:
//! <https://frankfurter.dev/>. These are not the prices of a bank or a shop.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use peekoro_core::rates::{COINS, CURRENCIES, GOLD, GRAPH, Money, Rates};
pub use peekoro_web::Error;
use serde::Deserialize;

const RATES: &str = "https://api.frankfurter.dev/v2/rates";
/// Some more than are shown: one to compare with, and some on which nothing was published.
const DAYS: u64 = GRAPH as u64 + 3;

/// Blocks until the answer is there. Always the same question, whatever the user wants to see.
pub fn rates() -> Result<Rates, Error> {
    ask(|query| peekoro_web::get(RATES, query))
}

fn ask(get: impl Fn(&[(&str, &str)]) -> Result<String, Error>) -> Result<Rates, Error> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let today = since.unwrap_or(Duration::ZERO).as_secs() / (24 * 60 * 60);
    let from = date(today.saturating_sub(DAYS));
    let of = |codes: &str| {
        // Prices in gold would be tiny numbers with few digits, so it is the other way round
        let query = [("base", GOLD.code()), ("quotes", codes), ("from", &from)];
        read(&get(&query)?).ok_or(Error::Unclear)
    };
    let currencies = CURRENCIES.map(Money::code).join(",");
    let coins = COINS.map(Money::code).join(",");
    match of(&format!("{currencies},{coins}")) {
        // It refuses everything for one code it does not know, and coins come and go
        Err(Error::Refused(400..500)) => of(&currencies),
        answer => answer,
    }
}

fn read(text: &str) -> Option<Rates> {
    #[derive(Deserialize)]
    struct Entry {
        date: String,
        quote: String,
        rate: f64,
    }

    let entries: Vec<Entry> = serde_json::from_str(text).ok()?;
    let mut rates = Rates::default();
    for Entry { date, quote, rate } in entries {
        if let Some(money) = Money::from_code(&quote) {
            rates.add(&date, money, rate);
        }
    }
    (!rates.is_empty()).then_some(rates)
}

/// From days since 1970. The algorithm: <https://howardhinnant.github.io/date_algorithms.html>
fn date(days: u64) -> String {
    let days = days + 719_468;
    let of_era = days % 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year + days / 146_097 * 400 + u64::from(month <= 2);
    format!("{year}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use peekoro_core::rates::USD;
    use peekoro_core::words::Text;

    #[test]
    fn reads_the_rates_and_skips_what_it_does_not_know() {
        let text = r#"[
            {"date":"2026-12-23","base":"XAU","quote":"TRY","rate":185189},
            {"date":"2026-12-23","base":"XAU","quote":"USD","rate":3597.38},
            {"date":"2026-12-23","base":"XAU","quote":"XYZ","rate":1.5}]"#;
        let rows = read(text).unwrap().rows(CURRENCIES[0], &[Some(USD)]);
        assert_eq!(rows[0].price, Text::new("price").number("n", "51.48"));
    }

    #[test]
    fn a_coin_that_is_gone_does_not_take_the_currencies_along() {
        let asked = RefCell::new(Vec::new());
        let get = |status: u16| {
            asked.take();
            ask(|query| {
                let coins = query[1].1.contains("BTC");
                asked.borrow_mut().push(coins);
                if coins {
                    return Err(Error::Refused(status));
                }
                Ok(r#"[{"date":"2026-12-23","quote":"TRY","rate":185189}]"#.into())
            })
        };
        assert!(get(422).is_ok());
        assert_eq!(asked.borrow()[..], [true, false]);
        assert!(matches!(get(503), Err(Error::Refused(503))));
        assert_eq!(asked.borrow()[..], [true], "it is only out of order");
    }

    #[test]
    fn an_answer_that_makes_no_sense_is_refused() {
        for text in ["", "<html>", "[]", r#"{"status":422,"message":"invalid"}"#] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn knows_the_calendar() {
        let seen = [0, 11_016, 11_017, 20_810, 20_819].map(date);
        let expected = [
            "1970-01-01",
            "2000-02-29",
            "2000-03-01",
            "2026-12-23",
            "2027-01-01",
        ];
        assert_eq!(seen, expected);
    }

    #[test]
    #[ignore = "needs the internet"]
    fn the_service_still_answers_like_this() {
        let rates = rates().unwrap();
        let all = CURRENCIES.into_iter().skip(1).chain([GOLD]).chain(COINS);
        for money in all {
            let rows = rates.rows(CURRENCIES[0], &[Some(money)]);
            println!("{:?} {rows:?}", rates.last());
            assert_eq!(rows[0].graph.len(), GRAPH, "{money:?}");
        }
    }
}
