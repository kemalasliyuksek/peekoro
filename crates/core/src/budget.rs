//! What the chat has cost this month. The prices are those of the usual model, so it is close but
//! not exact: the account itself has the last word.

/// Year and month by the user's clock.
pub type Month = (i64, i64);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Purse {
    month: Month,
    /// Millionths of a dollar.
    spent: u64,
}

impl Purse {
    pub fn spend(&mut self, micros: u64, month: Month) {
        self.spent = self.spent_in(month).saturating_add(micros);
        self.month = month;
    }

    fn spent_in(&self, month: Month) -> u64 {
        if self.month == month { self.spent } else { 0 }
    }

    /// Whether so many dollars are used up.
    pub fn is_empty(&self, dollars: Option<u8>, month: Month) -> bool {
        dollars.is_some_and(|most| self.spent_in(month) >= u64::from(most) * 1_000_000)
    }

    /// In dollars, rounded up to whole cents.
    pub fn written(&self, month: Month) -> String {
        let cents = self.spent_in(month).div_ceil(10_000);
        format!("{}.{:02}", cents / 100, cents % 100)
    }

    pub fn to_text(&self) -> String {
        format!("{}-{:02} {}\n", self.month.0, self.month.1, self.spent)
    }

    pub fn parse(text: &str) -> Self {
        let read = || {
            let (month, spent) = text.trim().split_once(' ')?;
            let (year, month) = month.split_once('-')?;
            Some(Self {
                month: (year.parse().ok()?, month.parse().ok()?),
                spent: spent.parse().ok()?,
            })
        };
        read().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECEMBER: Month = (2026, 12);
    const JANUARY: Month = (2027, 1);

    #[test]
    fn starts_anew_every_month() {
        let mut purse = Purse::default();
        purse.spend(1_999_999, DECEMBER);
        assert!(!purse.is_empty(Some(2), DECEMBER));
        purse.spend(1, DECEMBER);
        assert!(purse.is_empty(Some(2), DECEMBER));
        assert!(!purse.is_empty(None, DECEMBER));
        assert!(!purse.is_empty(Some(2), JANUARY));
        purse.spend(3, JANUARY);
        assert_eq!(purse.written(JANUARY), "0.01");
        assert_eq!(purse.written(DECEMBER), "0.00");
    }

    #[test]
    fn survives_being_written_down() {
        let mut purse = Purse::default();
        purse.spend(1_234_567, DECEMBER);
        assert_eq!(Purse::parse(&purse.to_text()), purse);
        assert_eq!(purse.written(DECEMBER), "1.24");
        for damaged in ["", "2026-12", "x-y 3", "2026-12 -4"] {
            assert_eq!(Purse::parse(damaged), Purse::default());
        }
    }
}
