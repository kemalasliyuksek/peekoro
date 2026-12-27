//! How full the disk is on which the system and the user's files are.

use crate::words::Text;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
/// Below both, there is little room: 5 percent of a big disk are still a lot, and 20 GB are all
/// that some small ones ever have.
const LITTLE_SHARE: f64 = 0.05;
const LITTLE: f64 = 20.0 * GIB;
/// Only with this much more there is room again, or Peeko would come out for every file.
const ROOM: f64 = 1.25;

/// In bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disk {
    pub used: u64,
    /// What the user can still write. Some systems keep a part for themselves.
    pub free: u64,
}

impl Disk {
    /// The one that will be full first. Nothing is known about one without any size.
    pub fn fullest(disks: impl IntoIterator<Item = Disk>) -> Option<Self> {
        let real = disks.into_iter().filter(|disk| disk.size() > 0.0);
        real.max_by(|a, b| a.percent().total_cmp(&b.percent()))
    }

    fn size(self) -> f64 {
        self.used as f64 + self.free as f64
    }

    pub fn percent(self) -> f32 {
        (self.used as f64 / self.size().max(1.0) * 100.0) as f32
    }

    fn limit(self) -> f64 {
        (self.size() * LITTLE_SHARE).min(LITTLE)
    }

    /// Whether there is little room left.
    pub fn is_short(self) -> bool {
        (self.free as f64) < self.limit()
    }

    /// Whether the user has made room since it was short.
    pub fn has_room(self) -> bool {
        self.free as f64 >= self.limit() * ROOM
    }

    /// What is free, in the steps of 1024 that file managers count in.
    pub fn room(self) -> Text {
        let gigabytes = self.free as f64 / GIB;
        let (unit, value) = if gigabytes < 999.5 {
            ("size-gb", gigabytes)
        } else {
            ("size-tb", gigabytes / 1024.0)
        };
        let digits = if value >= 9.95 {
            format!("{value:.0}")
        } else {
            format!("{value:.1}")
        };
        Text::new(unit).number("n", digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::{Language, Words};

    fn disk(size: f64, free: f64) -> Disk {
        Disk {
            used: ((size - free) * GIB) as u64,
            free: (free * GIB) as u64,
        }
    }

    #[test]
    fn little_room_is_little_on_any_disk() {
        for (size, free, short, room) in [
            (952.0, 143.0, false, true),
            (952.0, 21.0, false, false),
            (952.0, 19.0, true, false),
            (952.0, 25.0, false, true),
            (100.0, 6.0, false, false),
            (100.0, 4.9, true, false),
            (100.0, 6.3, false, true),
            (100.0, 0.0, true, false),
        ] {
            let disk = disk(size, free);
            let seen = (disk.is_short(), disk.has_room());
            assert_eq!(seen, (short, room), "{free} of {size}");
        }
    }

    #[test]
    fn the_fullest_one_counts() {
        let (system, home) = (disk(50.0, 10.0), disk(900.0, 90.0));
        assert_eq!(Disk::fullest([system, home]), Some(home));
        assert_eq!(home.percent().round(), 90.0);
        let nothing = Disk { used: 0, free: 0 };
        assert_eq!(Disk::fullest([nothing]), None);
        assert_eq!(Disk::fullest([]), None);
    }

    #[test]
    fn room_is_written_short_enough_for_the_panel() {
        let words = Words::new(Language::English);
        let said = |free| words.say(&disk(9000.0, free).room());
        let seen = [0.0, 0.44, 9.96, 143.2, 999.0, 1000.0, 1900.0].map(said);
        let expected = [
            "0.0 GB", "0.4 GB", "10 GB", "143 GB", "999 GB", "1.0 TB", "1.9 TB",
        ];
        assert_eq!(seen, expected);
    }
}
