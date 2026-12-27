//! What other money, gold and coins cost.

use std::collections::BTreeMap;

use crate::acts::Act;
use crate::words::{Text, Words};

/// A currency or a coin by its code, or gold.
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

/// Only those for which the service has more than one source: what it works out of several is its
/// own and may be sold, and one source that is wrong does not decide the price.
pub const COINS: [Money; 6] = [
    Money("BTC"),
    Money("ETH"),
    Money("SOL"),
    Money("XRP"),
    Money("LTC"),
    Money("BCH"),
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
/// The same for a coin. In 2026 Bitcoin moved by 2 percent on 100 days, and by 7 on 6 of them.
const BIG_FOR_COIN: f64 = 7.0;

impl Money {
    pub fn from_code(code: &str) -> Option<Self> {
        let all = CURRENCIES.into_iter().chain([GOLD]).chain(COINS);
        all.into_iter().find(|money| money.0 == code)
    }

    pub fn code(self) -> &'static str {
        self.0
    }

    pub fn is_coin(self) -> bool {
        COINS.contains(&self)
    }

    /// Whether somebody can have it as their own money, in which prices are told.
    pub fn is_currency(self) -> bool {
        CURRENCIES.contains(&self)
    }

    /// Percent in a day from which a change is worth a word.
    fn big(self) -> f64 {
        if self.is_coin() { BIG_FOR_COIN } else { BIG }
    }

    pub fn name(self) -> Text {
        if self == GOLD {
            Text::new("money-gold")
        } else {
            Text::Exactly(self.0.into())
        }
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
    pub line: Text,
}

/// One line about something and what it costs.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub money: Money,
    /// The day of the price. Coins are a day behind the currencies.
    pub day: Date,
    pub price: Text,
    /// Percent since the day before.
    pub change: Option<f64>,
    /// Heights from 0 to 4, the last day at the end.
    pub graph: Vec<u8>,
}

/// What an AI wants to have worked out, before anything of it was looked at.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversion {
    pub amount: f64,
    /// Codes of currencies or coins. Gold is counted in grams.
    pub from: String,
    pub to: String,
}

/// More than all the money there is, in any currency.
const MOST: f64 = 1e18;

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

    /// At the rates of the last day on which both are known.
    fn convert(&self, wish: &Conversion) -> Option<(Text, Text)> {
        let money = |code: &str| Money::from_code(&code.trim().to_ascii_uppercase());
        let (from, to) = (money(&wish.from)?, money(&wish.to)?);
        let per_ounce = |day: &BTreeMap<Money, f64>, money| {
            if money == GOLD {
                Some(GRAMS_PER_OUNCE)
            } else {
                day.get(&money).copied()
            }
        };
        let mut days = self.0.values().rev();
        let rate = days.find_map(|day| Some(per_ounce(day, to)? / per_ounce(day, from)?))?;
        let sense = wish.amount > 0.0 && wish.amount <= MOST;
        let amount = |digits: String, money: Money| {
            let unit = if money == GOLD { "g" } else { money.code() };
            Text::new("amount").number("n", digits).name("unit", unit)
        };
        sense.then(|| {
            let result = amount(written(wish.amount * rate), to);
            (amount(wish.amount.to_string(), from), result)
        })
    }

    /// Puts the results where an AI has left room for them: {1} for the first, and so on. It never
    /// works them out by itself. Whatever goes wrong is said in our own words.
    pub fn fill(&self, answer: &str, wishes: &[Conversion], words: &Words) -> Result<String, Text> {
        let failed = || Text::new("say-no_conversion");
        let results: Option<Vec<_>> = wishes.iter().map(|wish| self.convert(wish)).collect();
        let results = results.ok_or_else(failed)?;
        let mut filled = answer.to_owned();
        let mut forgotten = false;
        for (i, (_, result)) in results.iter().enumerate() {
            let room = format!("{{{}}}", i + 1);
            forgotten |= !filled.contains(&room);
            filled = filled.replace(&room, &words.say(result));
        }
        if forgotten {
            let line = |(given, result): &(Text, Text)| {
                let line = Text::new("say-converted");
                words.say(
                    &line
                        .text("given", given.clone())
                        .text("result", result.clone()),
                )
            };
            return Ok(results.iter().map(line).collect::<Vec<_>>().join(" "));
        }
        let left = (0..10).any(|i| filled.contains(&format!("{{{i}}}")));
        if left { Err(failed()) } else { Ok(filled) }
    }

    fn row(&self, money: Money, home: Money) -> Option<Row> {
        let (days, prices): (Vec<_>, Vec<_>) = self.prices(money, home).into_iter().unzip();
        let (&day, &last) = (days.last()?, prices.last()?);
        let before = prices.len().checked_sub(2).map(|i| prices[i]);
        Some(Row {
            money,
            day,
            price: Text::new("price").number("n", written(last)),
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
        let big = changes.filter(|(money, _, change)| change.abs() >= money.big());
        let (money, price, change) = big.max_by(|a, b| a.2.abs().total_cmp(&b.2.abs()))?;
        let (act, words) = match (money == GOLD, change > 0.0) {
            (false, true) => (Act::Rise, "say-rate-rose"),
            (false, false) => (Act::Sink, "say-rate-fell"),
            (true, true) => (Act::Rise, "say-gold-rose"),
            (true, false) => (Act::Sink, "say-gold-fell"),
        };
        let line = Text::new(words)
            .name("name", money.code())
            .number("change", format!("{:.1}", change.abs()))
            .number("price", written(price))
            .name("home", home.code());
        Some(Jump { day, act, line })
    }

    pub fn last(&self) -> Option<Date> {
        self.0.last_key_value().map(|(&date, _)| date)
    }

    /// In which money the rows are, and of which day.
    pub fn note(&self, home: Money, rows: &[Row]) -> Option<Text> {
        let latest = |coins: bool| {
            let rows = rows.iter().filter(|row| row.money.is_coin() == coins);
            rows.map(|row| row.day).max()
        };
        let (others, coins) = (latest(false), latest(true));
        let day = others.or(coins).or_else(|| self.last())?;
        let behind = coins.filter(|&coins| coins != day);
        let note = if behind.is_some() {
            "note-rates_coins"
        } else {
            "note-rates"
        };
        let note = Text::new(note)
            .text("home", home.name())
            .text("date", shown_day(day));
        Some(match behind {
            Some(day) => note.text("coins", shown_day(day)),
            None => note,
        })
    }
}

/// Since 1970. Howard Hinnant's days_from_civil.
pub(crate) fn days((year, month, day): Date) -> i64 {
    let (year, month, day) = (i64::from(year), i64::from(month), i64::from(day));
    // The year begins in March, so that the leap day is its last one
    let year = if month <= 2 { year - 1 } else { year };
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let era = year.div_euclid(400);
    let year = year.rem_euclid(400);
    era * 146_097 + year * 365 + year / 4 - year / 100 + day_of_year - 719_468
}

/// Without the year.
fn shown_day((_, month, day): Date) -> Text {
    let (month, day) = (month.into(), day.into());
    Text::new("date").count("month", month).count("day", day)
}

/// Like 2026-12-23.
pub fn written_day((year, month, day): Date) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// What Peeko shows about them now and then.
pub fn acts(rows: &[Row]) -> Vec<Act> {
    let changes = rows
        .iter()
        .filter_map(|row| Some((row.money.big(), row.change?)));
    let changes: Vec<(f64, f64)> = changes.collect();
    let cases = [
        (changes.iter().any(|&(big, c)| c >= big), Act::Rise),
        (changes.iter().any(|&(big, c)| c <= -big), Act::Sink),
    ];
    let mut acts: Vec<_> = cases
        .into_iter()
        .filter_map(|(so, act)| so.then_some(act))
        .collect();
    // It says that all is calm, which 5 percent are not, even for a coin
    let calm = changes.iter().all(|(_, change)| change.abs() < BIG);
    if calm && !changes.is_empty() {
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
        format!("{price:.0}")
    } else if price >= 1.0 {
        format!("{price:.2}")
    } else {
        let zeros = (-price.log10()).floor().clamp(0.0, 8.0) as usize;
        format!("{price:.*}", zeros + 4)
    }
}

/// With a sign, and nothing that would only be noise.
pub fn written_change(percent: f64) -> Text {
    let digits = format!("{:.2}", percent.abs());
    let sign = match digits.as_str() {
        "0.00" => "",
        _ if percent > 0.0 => "+",
        _ => "-",
    };
    Text::new("change").name("sign", sign).number("n", digits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::{Language, Words};

    fn said(text: &Text) -> String {
        Words::new(Language::English).say(text)
    }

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
        let seen: Vec<_> = rows
            .iter()
            .map(|r| (said(&r.money.name()), said(&r.price)))
            .collect();
        assert_eq!(
            seen,
            [("USD", "51.48"), ("EUR", "55.05"), ("Gold 1 g", "5,954")]
                .map(|(name, price)| (name.to_owned(), price.to_owned()))
        );
        let change = |r: &Row| r.change.map(|change| said(&written_change(change)));
        let changes: Vec<_> = rows.iter().map(change).collect();
        assert_eq!(
            changes,
            [Some("+0.05%".into()), None, Some("-0.43%".into())]
        );
        let note = rates().note(TRY, &rows).unwrap();
        assert_eq!(said(&note), "In TRY on 23 Dec,");
        let lira = rates().rows(USD, &[Some(TRY)]);
        assert_eq!(said(&lira[0].price), "0.01943");
    }

    fn wish(amount: f64, from: &str, to: &str) -> Conversion {
        Conversion {
            amount,
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn converts_money_and_gold() {
        let worth = |amount, from, to| {
            let texts = rates().convert(&wish(amount, from, to))?;
            Some((said(&texts.0), said(&texts.1)))
        };
        let pair = |given: &str, result: &str| Some((given.to_owned(), result.to_owned()));
        assert_eq!(worth(15.0, "USD", "TRY"), pair("15 USD", "772.18 TRY"));
        assert_eq!(
            worth(1500.5, "try", " usd "),
            pair("1,500.5 TRY", "29.15 USD")
        );
        assert_eq!(worth(100.0, "EUR", "USD"), pair("100 EUR", "106.93 USD"));
        assert_eq!(worth(2.0, "XAU", "TRY"), pair("2 g", "11,908 TRY"));
        assert_eq!(worth(11_908.0, "TRY", "XAU"), pair("11,908 TRY", "2.00 g"));
        assert_eq!(worth(7.0, "USD", "USD"), pair("7 USD", "7.00 USD"));
        for (amount, from, to) in [
            (0.0, "USD", "TRY"),
            (-5.0, "USD", "TRY"),
            (f64::NAN, "USD", "TRY"),
            (f64::INFINITY, "USD", "TRY"),
            (1.0, "BTC", "TRY"),
            (1.0, "USD", ""),
            (1.0, "GBP", "TRY"),
        ] {
            assert_eq!(worth(amount, from, to), None, "{amount} {from} {to}");
        }
        // The lira is there first on a new day
        let mut early = rates();
        early.add("2026-12-24", TRY, 999_999.0);
        assert_eq!(
            early.convert(&wish(15.0, "USD", "TRY")),
            rates().convert(&wish(15.0, "USD", "TRY")),
            "never from two different days"
        );
    }

    #[test]
    fn puts_the_results_into_the_answer() {
        let words = Words::new(Language::Turkish);
        let fill = |answer: &str, wishes: &[Conversion]| rates().fill(answer, wishes, &words);
        let (lira, euro) = (wish(1500.0, "USD", "TRY"), wish(15.0, "USD", "EUR"));
        let both = [lira.clone(), euro];
        assert_eq!(
            fill("1500 dolar {1}, 15 dolar {2} ediyor.", &both).as_deref(),
            Ok("1500 dolar 77.218 TRY, 15 dolar 14,03 EUR ediyor.")
        );
        // What it says by itself may be wrong, so it is not shown
        assert_eq!(
            fill("60.000 lira eder.", std::slice::from_ref(&lira)).as_deref(),
            Ok("1.500 USD = 77.218 TRY")
        );
        assert_eq!(fill("Selam {ad}!", &[]).as_deref(), Ok("Selam {ad}!"));
        let failed = Err(Text::new("say-no_conversion"));
        assert_eq!(fill("{1} eder.", &[]), failed);
        assert_eq!(fill("{1} ve {2} eder.", &[lira]), failed);
        assert_eq!(fill("{1} eder.", &[wish(1.0, "BTC", "TRY")]), failed);
        let none = Rates::default().fill("{1}", &both, &words);
        assert_eq!(none, failed);
    }

    #[test]
    fn shows_everything_once_and_never_the_own_money() {
        let shown = [Some(USD), None, Some(USD), Some(TRY), Some(CURRENCIES[5])];
        let rows = rates().rows(TRY, &shown);
        assert_eq!(rows.len(), 1, "and leaves out what is not known");
        assert!(Rates::default().rows(TRY, &shown).is_empty());
        assert_eq!(Rates::default().note(TRY, &[]), None);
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
                money: USD,
                day: (2026, 12, 23),
                price: Text::new("price"),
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

    /// With a real answer about Bitcoin. That of the 23rd is there only on the 24th.
    fn with_coins() -> Rates {
        let mut rates = rates();
        rates.add("2026-12-21", TRY, 187_593.0);
        rates.add("2026-12-21", BTC, 0.080975);
        rates.add("2026-12-22", BTC, 0.078253);
        rates
    }

    const BTC: Money = COINS[0];

    #[test]
    fn a_coin_has_the_price_of_its_own_day() {
        let rates = with_coins();
        let rows = rates.rows(TRY, &[Some(USD), Some(BTC)]);
        assert_eq!((rows[0].day, rows[1].day), ((2026, 12, 23), (2026, 12, 22)));
        assert_eq!(said(&rows[1].money.name()), "BTC");
        assert_eq!(said(&rows[1].price), "2,376,778");
        assert_eq!(rows[1].change.map(|c| c.round()), Some(3.0));
        let note = |rows: &[Row]| said(&rates.note(TRY, rows).unwrap());
        assert_eq!(note(&rows), "In TRY, 23 Dec, coins 22 Dec,");
        assert_eq!(note(&rows[1..]), "In TRY on 22 Dec,", "only coins");
        assert_eq!(note(&[]), "In TRY on 23 Dec,");
        let worth = rates.convert(&wish(0.1, "btc", "TRY")).unwrap();
        assert_eq!(said(&worth.0), "0.1 BTC");
        assert_eq!(said(&worth.1), "237,678 TRY");
        let little = rates.convert(&wish(100.0, "TRY", "BTC")).unwrap().1;
        assert_eq!(said(&little), "0.00004207 BTC");
    }

    #[test]
    fn a_coin_has_to_move_more_to_be_news() {
        let after = |ounce: f64| {
            let mut rates = with_coins();
            rates.add("2026-12-23", BTC, ounce);
            let jump = rates
                .jump(TRY, &[Some(BTC)], NOW)
                .map(|jump| said(&jump.line));
            (jump, acts(&rates.rows(TRY, &[Some(BTC)])))
        };
        assert_eq!(after(0.0774), (None, vec![Act::Toss]));
        assert_eq!(after(0.0740), (None, vec![]), "neither calm nor big");
        let line = "BTC rose 10.7% in a day.\nIt costs 2,630,526 TRY.";
        assert_eq!(after(0.0704), (Some(line.into()), vec![Act::Rise]));
        assert_eq!(after(0.0900).1, [Act::Sink]);
    }

    #[test]
    fn an_ai_knows_every_code() {
        let actions = include_str!("../persona/actions.md");
        for money in CURRENCIES.into_iter().chain([GOLD]).chain(COINS) {
            assert!(actions.contains(money.code()), "{money:?}");
        }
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
        assert_eq!(
            said(&jump.line),
            "USD rose 5.9% in a day.\nIt costs 54.47 TRY."
        );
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
        assert_eq!(
            said(&jump.line),
            "USD fell 10.7% in a day.\nIt costs 45.95 TRY."
        );
        let jump = rates.jump(TRY, &[Some(GOLD)], NOW).unwrap();
        assert_eq!(
            said(&jump.line),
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
        let line = said(&rates.jump(CURRENCIES[26], &[Some(GOLD)], NOW).unwrap().line);
        assert!(line.lines().all(|line| line.len() <= 26), "{line}");
        rates.add("2026-12-22", BTC, 0.05);
        rates.add("2026-12-23", BTC, 0.0384);
        for language in Language::ALL {
            let jump = rates.jump(CURRENCIES[26], &[Some(BTC)], NOW).unwrap();
            let line = Words::new(language).say(&jump.line);
            assert!(line.lines().all(|l| l.chars().count() <= 26), "{line}");
        }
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
            "1000",
            "5954",
            "1234568",
            "0.2980",
            "0.0007000",
        ];
        assert_eq!(seen, expected);
        assert_eq!(said(&written_change(-0.001)), "0.00%");
    }
}
