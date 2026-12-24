//! What other money and gold cost.

use std::collections::BTreeMap;

use crate::acts::Act;

/// A currency by its code, or gold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(&'static str);

pub const USD: Money = Money("USD");
pub const EUR: Money = Money("EUR");
pub const GOLD: Money = Money("XAU");

/// Everything that can be chosen, in this order.
pub const CURRENCIES: [Money; 30] = [
    Money("TRY"),
    EUR,
    USD,
    Money("GBP"),
    Money("CHF"),
    Money("JPY"),
    Money("CNY"),
    Money("CAD"),
    Money("AUD"),
    Money("SEK"),
    Money("NOK"),
    Money("DKK"),
    Money("PLN"),
    Money("CZK"),
    Money("HUF"),
    Money("RON"),
    Money("UAH"),
    Money("RUB"),
    Money("GEL"),
    Money("AZN"),
    Money("KZT"),
    Money("AED"),
    Money("SAR"),
    Money("ILS"),
    Money("EGP"),
    Money("INR"),
    Money("KRW"),
    Money("BRL"),
    Money("MXN"),
    Money("ZAR"),
];

const GRAMS_PER_OUNCE: f64 = 31.103_476_8;
/// Days in the little graph.
pub const GRAPH: usize = 7;
/// Its height in cells.
const LEVELS: f64 = 5.0;
/// A graph never magnifies more than this share of the value, so that a quiet week looks quiet.
const QUIET: f64 = 0.01;

/// Percent in a day from which a change is worth a word.
const BIG: f64 = 2.0;

impl Money {
    pub fn from_code(code: &str) -> Option<Self> {
        let all = CURRENCIES.into_iter().chain([GOLD]);
        all.into_iter().find(|money| money.0 == code)
    }

    pub fn code(self) -> &'static str {
        self.0
    }

    pub fn name(self) -> &'static str {
        if self == GOLD { "Gold 1 g" } else { self.0 }
    }
}

/// The rates of some days: how much of each currency an ounce of gold costs. Everything is worked
/// out from this, so one question answers all that can be chosen, and tells nobody the choice.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rates(BTreeMap<Date, BTreeMap<Money, f64>>);

/// Year, month, day
pub type Date = (u16, u8, u8);

/// Something that changed a lot in a day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jump {
    /// The day of the rates.
    pub day: Date,
    pub act: Act,
    pub line: String,
}

/// One line about something and what it costs.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: &'static str,
    pub price: String,
    /// Percent since the day before.
    pub change: Option<f64>,
    /// Heights from 0 to 4, the last day at the end.
    pub graph: Vec<u8>,
}

pub fn date(text: &str) -> Option<Date> {
    let mut parts = text.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    let date: Date = (year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
    let real = (1..=12).contains(&date.1) && (1..=31).contains(&date.2);
    (parts.next().is_none() && real).then_some(date)
}

impl Rates {
    /// `date` is like 2026-12-23. What makes no sense is left out.
    pub fn add(&mut self, day: &str, money: Money, per_ounce: f64) {
        if let Some(date) = date(day).filter(|_| per_ounce.is_finite() && per_ounce > 0.0) {
            self.0.entry(date).or_default().insert(money, per_ounce);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The price of `money` on every day it is known.
    fn prices(&self, money: Money, home: Money) -> Vec<(Date, f64)> {
        let price = |day: &BTreeMap<Money, f64>| {
            let ounce = day.get(&home)?;
            Some(if money == GOLD {
                ounce / GRAMS_PER_OUNCE
            } else {
                ounce / day.get(&money)?
            })
        };
        let days = self.0.iter();
        days.filter_map(|(&date, day)| Some((date, price(day)?)))
            .collect()
    }

    fn row(&self, money: Money, home: Money) -> Option<Row> {
        let prices: Vec<f64> = self.prices(money, home).iter().map(|p| p.1).collect();
        let &last = prices.last()?;
        let before = prices.len().checked_sub(2).map(|i| prices[i]);
        Some(Row {
            name: money.name(),
            price: written(last),
            change: before.map(|before| (last / before - 1.0) * 100.0),
            graph: graph(&prices[prices.len().saturating_sub(GRAPH)..]),
        })
    }

    /// Everything the user wants to see, each once. Nobody needs the price of their own money.
    pub fn rows(&self, home: Money, shown: &[Option<Money>]) -> Vec<Row> {
        let mut seen = vec![home];
        let mut rows = Vec::new();
        for &money in shown.iter().flatten() {
            if !seen.contains(&money) {
                seen.push(money);
                rows.extend(self.row(money, home));
            }
        }
        rows
    }

    /// The biggest change of today, or else of yesterday, if it is worth a word. The rates of a new
    /// day are there early in the morning, before everybody has heard about the evening.
    /// `now` is in seconds since 1970.
    pub fn jump(&self, home: Money, shown: &[Option<Money>], now: u64) -> Option<Jump> {
        let today = (now / 86_400) as i64;
        let shown: Vec<_> = shown.iter().copied().flatten().collect();
        let recent = self.0.keys().rev().copied();
        recent
            .take_while(|&day| today - days(day) <= 1)
            .find_map(|day| self.jump_on(day, home, &shown))
    }

    fn jump_on(&self, day: Date, home: Money, shown: &[Money]) -> Option<Jump> {
        let changes = shown.iter().filter_map(|&money| {
            let prices = self.prices(money, home);
            let at = prices.iter().position(|price| price.0 == day)?;
            let before = prices[at.checked_sub(1)?].1;
            Some((money, prices[at].1, (prices[at].1 / before - 1.0) * 100.0))
        });
        let big = changes.filter(|(_, _, change)| change.abs() >= BIG);
        let (money, price, change) = big.max_by(|a, b| a.2.abs().total_cmp(&b.2.abs()))?;
        let (act, verb) = if change > 0.0 {
            (Act::Rise, "rose")
        } else {
            (Act::Sink, "fell")
        };
        let (name, one) = if money == GOLD {
            ("Gold", "A gram")
        } else {
            (money.code(), "It")
        };
        let (change, price, home) = (change.abs(), written(price), home.code());
        let line = format!("{name} {verb} {change:.1}% in a day.\n{one} costs {price} {home}.");
        Some(Jump { day, act, line })
    }

    /// The last day, like 23 Dec.
    pub fn day(&self) -> Option<String> {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let (&(_, month, day), _) = self.0.last_key_value()?;
        Some(format!("{day} {}", MONTHS[usize::from(month) - 1]))
    }
}

/// Since 1970. Howard Hinnant's days_from_civil.
fn days((year, month, day): Date) -> i64 {
    let (year, month, day) = (i64::from(year), i64::from(month), i64::from(day));
    // The year begins in March, so that the leap day is its last one
    let year = if month <= 2 { year - 1 } else { year };
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let era = year.div_euclid(400);
    let year = year.rem_euclid(400);
    era * 146_097 + year * 365 + year / 4 - year / 100 + day_of_year - 719_468
}

/// Like 2026-12-23.
pub fn written_day((year, month, day): Date) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// What Peeko shows about them now and then.
pub fn acts(rows: &[Row]) -> Vec<Act> {
    let changes: Vec<f64> = rows.iter().filter_map(|row| row.change).collect();
    let cases = [
        (changes.iter().any(|&change| change >= BIG), Act::Rise),
        (changes.iter().any(|&change| change <= -BIG), Act::Sink),
    ];
    let mut acts: Vec<_> = cases
        .into_iter()
        .filter_map(|(so, act)| so.then_some(act))
        .collect();
    if acts.is_empty() && !changes.is_empty() {
        acts.push(Act::Toss);
    }
    acts
}

fn graph(prices: &[f64]) -> Vec<u8> {
    let highest = prices.iter().copied().fold(f64::MIN, f64::max);
    let lowest = prices.iter().copied().fold(f64::MAX, f64::min);
    let range = (highest - lowest).max(highest * QUIET);
    let bottom = (highest + lowest - range) / 2.0;
    let level = |price: &f64| ((price - bottom) / range * (LEVELS - 1.0)).round() as u8;
    prices.iter().map(level).collect()
}

/// With as many digits as say something.
fn written(price: f64) -> String {
    if price >= 999.5 {
        let digits = format!("{price:.0}");
        let mut text = String::new();
        for (i, digit) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                text.push(',');
            }
            text.push(digit);
        }
        text
    } else if price >= 1.0 {
        format!("{price:.2}")
    } else {
        let zeros = (-price.log10()).floor().clamp(0.0, 8.0) as usize;
        format!("{price:.*}", zeros + 4)
    }
}

/// With a sign, and nothing that would only be noise.
pub fn written_change(percent: f64) -> String {
    let text = format!("{percent:+.2}%");
    if text == "+0.00%" || text == "-0.00%" {
        "0.00%".into()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRY: Money = CURRENCIES[0];

    /// Real answers of 22 and 23 December 2026.
    fn rates() -> Rates {
        let mut rates = Rates::default();
        for (day, money, ounce) in [
            ("2026-12-23", TRY, 185_189.0),
            ("2026-12-23", USD, 3597.38),
            ("2026-12-23", EUR, 3364.26),
            ("2026-12-22", TRY, 185_990.0),
            ("2026-12-22", USD, 3614.64),
        ] {
            rates.add(day, money, ounce);
        }
        rates
    }

    #[test]
    fn works_everything_out_from_gold() {
        let rows = rates().rows(TRY, &[Some(USD), Some(EUR), Some(GOLD)]);
        let seen: Vec<_> = rows.iter().map(|r| (r.name, &*r.price)).collect();
        assert_eq!(
            seen,
            [("USD", "51.48"), ("EUR", "55.05"), ("Gold 1 g", "5,954")]
        );
        let changes: Vec<_> = rows.iter().map(|r| r.change.map(written_change)).collect();
        assert_eq!(
            changes,
            [Some("+0.05%".into()), None, Some("-0.43%".into())]
        );
        assert_eq!(rates().day().as_deref(), Some("23 Dec"));
        let lira = rates().rows(USD, &[Some(TRY)]);
        assert_eq!(lira[0].price, "0.01943");
    }

    #[test]
    fn shows_everything_once_and_never_the_own_money() {
        let shown = [Some(USD), None, Some(USD), Some(TRY), Some(CURRENCIES[5])];
        let rows = rates().rows(TRY, &shown);
        assert_eq!(rows.len(), 1, "and leaves out what is not known");
        assert!(Rates::default().rows(TRY, &shown).is_empty());
        assert_eq!(Rates::default().day(), None);
    }

    #[test]
    fn leaves_out_what_makes_no_sense() {
        let mut rates = Rates::default();
        for day in ["", "2026-13-01", "2026-12", "2026-12-23-1", "yesterday"] {
            rates.add(day, USD, 1.0);
        }
        for ounce in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            rates.add("2026-12-23", USD, ounce);
        }
        assert!(rates.is_empty());
    }

    #[test]
    fn a_big_change_makes_waves() {
        let after = |changes: &[Option<f64>]| {
            let row = |&change: &Option<f64>| Row {
                name: "USD",
                price: String::new(),
                change,
                graph: Vec::new(),
            };
            acts(&changes.iter().map(row).collect::<Vec<_>>())
        };
        assert_eq!(after(&[Some(1.99), Some(-1.99), None]), [Act::Toss]);
        assert_eq!(after(&[Some(0.1), Some(2.0)]), [Act::Rise]);
        assert_eq!(after(&[Some(-2.0), None]), [Act::Sink]);
        assert_eq!(after(&[Some(-3.0), Some(4.0)]), [Act::Rise, Act::Sink]);
        assert_eq!(after(&[None]), [], "nothing is known about the day before");
        assert_eq!(after(&[]), []);
    }

    /// Seconds since 1970 on the evening of 23 December 2026.
    const NOW: u64 = 1_798_056_000;

    fn moved(money: Money, ounce: f64) -> Rates {
        let mut rates = rates();
        rates.add("2026-12-23", money, ounce);
        rates
    }

    #[test]
    fn counts_the_days() {
        assert_eq!(days((1970, 1, 1)), 0);
        assert_eq!(days((2000, 2, 29)), 11_016);
        assert_eq!(days((2000, 3, 1)), 11_017);
        assert_eq!(days((2026, 12, 23)), (NOW / 86_400) as i64);
        assert_eq!(date(&written_day((2026, 2, 3))), Some((2026, 2, 3)));
    }

    #[test]
    fn a_big_change_is_news_until_the_day_after() {
        let shown = [Some(USD), Some(EUR), Some(GOLD)];
        assert_eq!(rates().jump(TRY, &shown, NOW), None);
        let rates = moved(USD, 3400.0);
        let jump = rates.jump(TRY, &shown, NOW).unwrap();
        assert_eq!((jump.day, jump.act), ((2026, 12, 23), Act::Rise));
        assert_eq!(jump.line, "USD rose 5.9% in a day.\nIt costs 54.47 TRY.");
        assert_eq!(rates.jump(TRY, &shown, NOW + 86_400), Some(jump));
        assert_eq!(rates.jump(TRY, &shown, NOW + 2 * 86_400), None, "too old");
        assert_eq!(rates.jump(TRY, &[Some(EUR)], NOW), None, "not chosen");
        assert_eq!(rates.jump(USD, &shown, NOW).unwrap().act, Act::Sink);
    }

    #[test]
    fn the_biggest_change_has_the_word() {
        let mut rates = moved(USD, 3700.0);
        rates.add("2026-12-23", TRY, 170_000.0);
        let jump = rates.jump(TRY, &[Some(USD), Some(GOLD)], NOW).unwrap();
        assert_eq!(jump.line, "USD fell 10.7% in a day.\nIt costs 45.95 TRY.");
        let jump = rates.jump(TRY, &[Some(GOLD)], NOW).unwrap();
        assert_eq!(
            jump.line,
            "Gold fell 8.6% in a day.\nA gram costs 5,466 TRY."
        );
    }

    #[test]
    fn a_quiet_morning_does_not_hide_the_evening_before() {
        let mut rates = moved(USD, 3400.0);
        let morning = NOW + 40_000;
        rates.add("2026-12-24", TRY, 185_200.0);
        let evening = rates.jump(TRY, &[Some(USD)], morning).unwrap();
        assert_eq!(evening.day, (2026, 12, 23), "nothing known about today");
        rates.add("2026-12-24", USD, 3401.0);
        assert_eq!(rates.jump(TRY, &[Some(USD)], morning), Some(evening));
        rates.add("2026-12-24", USD, 3800.0);
        let today = rates.jump(TRY, &[Some(USD)], morning).unwrap();
        assert_eq!((today.day, today.act), ((2026, 12, 24), Act::Sink));
    }

    #[test]
    fn the_longest_news_fits_the_bubble() {
        let mut rates = Rates::default();
        rates.add("2026-12-22", CURRENCIES[26], 5_000_000.0);
        rates.add("2026-12-23", CURRENCIES[26], 6_000_000.0);
        let line = rates.jump(CURRENCIES[26], &[Some(GOLD)], NOW).unwrap().line;
        assert!(line.lines().all(|line| line.len() <= 26), "{line}");
    }

    #[test]
    fn a_quiet_week_looks_quiet() {
        assert_eq!(graph(&[51.41, 51.42, 51.45, 51.48]), [2, 2, 2, 2]);
        assert_eq!(graph(&[100.0, 105.0, 110.0]), [0, 2, 4]);
        assert_eq!(graph(&[7.0]), [2]);
    }

    #[test]
    fn writes_as_many_digits_as_say_something() {
        let seen = [
            1.0,
            51.479,
            999.4,
            999.7,
            5954.0,
            1_234_567.8,
            0.298,
            0.0007,
        ]
        .map(written);
        let expected = [
            "1.00",
            "51.48",
            "999.40",
            "1,000",
            "5,954",
            "1,234,568",
            "0.2980",
            "0.0007000",
        ];
        assert_eq!(seen, expected);
        assert_eq!(written_change(-0.001), "0.00%");
    }
}
