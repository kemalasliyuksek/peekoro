//! What the pages of the panel show, and in which order they and their tabs stand.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Computer,
    Agents,
    Rates,
    Weather,
    Tools,
}

impl Page {
    pub const ALL: [Page; 5] = [
        Page::Computer,
        Page::Agents,
        Page::Rates,
        Page::Weather,
        Page::Tools,
    ];

    /// Its name in the file.
    pub fn key(self) -> &'static str {
        match self {
            Page::Computer => "panel_computer",
            Page::Agents => "panel_agents",
            Page::Rates => "panel_rates",
            Page::Weather => "panel_weather",
            Page::Tools => "panel_tools",
        }
    }

    /// Among the tabs in the file, and in QML.
    pub fn name(self) -> &'static str {
        match self {
            Page::Computer => "computer",
            Page::Agents => "agents",
            Page::Rates => "rates",
            Page::Weather => "weather",
            Page::Tools => "tools",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.name() == name)
    }
}

/// What the user can hide or move. Never where data comes from and how old it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Cpu,
    Integrated,
    Gpu,
    Ram,
    Disk,
    Battery,
    Network,
    Fans,
    Sessions,
    Limits,
    Gemini,
    Graph,
    Change,
    Hours,
    Facts,
    Days,
    Clock,
    Focus,
    Countdown,
    Alarm,
    Stopwatch,
    Repeats,
}

/// What stands in front of a hidden one, in the file and for QML.
const HIDDEN: char = '-';

impl Piece {
    /// As they are without any changes, page by page.
    const ALL: [Piece; 22] = [
        Piece::Cpu,
        Piece::Integrated,
        Piece::Gpu,
        Piece::Ram,
        Piece::Disk,
        Piece::Battery,
        Piece::Network,
        Piece::Fans,
        Piece::Sessions,
        Piece::Limits,
        Piece::Gemini,
        Piece::Graph,
        Piece::Change,
        Piece::Hours,
        Piece::Facts,
        Piece::Days,
        Piece::Clock,
        Piece::Focus,
        Piece::Countdown,
        Piece::Alarm,
        Piece::Stopwatch,
        Piece::Repeats,
    ];

    fn page(self) -> Page {
        match self {
            Piece::Cpu
            | Piece::Integrated
            | Piece::Gpu
            | Piece::Ram
            | Piece::Disk
            | Piece::Battery
            | Piece::Network
            | Piece::Fans => Page::Computer,
            Piece::Sessions | Piece::Limits | Piece::Gemini => Page::Agents,
            Piece::Graph | Piece::Change => Page::Rates,
            Piece::Hours | Piece::Facts | Piece::Days => Page::Weather,
            Piece::Clock
            | Piece::Focus
            | Piece::Countdown
            | Piece::Alarm
            | Piece::Stopwatch
            | Piece::Repeats => Page::Tools,
        }
    }

    /// In the file and in QML.
    pub fn name(self) -> &'static str {
        match self {
            Piece::Cpu => "cpu",
            Piece::Integrated => "igpu",
            Piece::Gpu => "gpu",
            Piece::Ram => "ram",
            Piece::Disk => "disk",
            Piece::Battery => "battery",
            Piece::Network => "network",
            Piece::Fans => "fans",
            Piece::Sessions => "sessions",
            Piece::Limits => "limits",
            Piece::Gemini => "gemini",
            Piece::Graph => "graph",
            Piece::Change => "change",
            Piece::Hours => "hours",
            Piece::Facts => "facts",
            Piece::Days => "days",
            Piece::Clock => "clock",
            Piece::Focus => "focus",
            Piece::Countdown => "countdown",
            Piece::Alarm => "alarm",
            Piece::Stopwatch => "stopwatch",
            Piece::Repeats => "repeats",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|piece| piece.name() == name)
    }
}

/// What the order of the tabs is called in the file.
pub const TABS: &str = "panel_tabs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Every piece once and whether it is shown. Those of a page are always next to each other.
    pieces: [(Piece, bool); Piece::ALL.len()],
    /// Every page once, also those that are off.
    tabs: [Page; Page::ALL.len()],
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            pieces: Piece::ALL.map(|piece| (piece, true)),
            tabs: Page::ALL,
        }
    }
}

impl Layout {
    pub fn shows(&self, piece: Piece) -> bool {
        self.pieces.contains(&(piece, true))
    }

    pub fn show(&mut self, piece: Piece, shown: bool) {
        let place = self.place(piece);
        self.pieces[place].1 = shown;
    }

    /// Changes places with the one above or below, if there is one on the same page.
    pub fn shift(&mut self, piece: Piece, up: bool) {
        let from = self.place(piece);
        let to = if up {
            from.checked_sub(1)
        } else {
            Some(from + 1)
        };
        let other = to.and_then(|to| Some((to, self.pieces.get(to)?.0)));
        if let Some((to, _)) = other.filter(|(_, other)| other.page() == piece.page()) {
            self.pieces.swap(from, to);
        }
    }

    /// Changes places with the tab before or after it, if there is one.
    pub fn shift_tab(&mut self, page: Page, up: bool) {
        let from = self.tabs.iter().position(|other| *other == page);
        let to = from.and_then(|from| from.checked_add_signed(if up { -1 } else { 1 }));
        if let Some((from, to)) = from.zip(to).filter(|(_, to)| *to < self.tabs.len()) {
            self.tabs.swap(from, to);
        }
    }

    pub fn tabs(&self) -> impl Iterator<Item = &'static str> {
        self.tabs.iter().map(|page| page.name())
    }

    pub fn read_tabs(&mut self, text: &str) {
        let tabs = arranged(text, Page::ALL, Page::from_name);
        for (place, (page, _)) in self.tabs.iter_mut().zip(tabs) {
            *place = page;
        }
    }

    fn place(&self, piece: Piece) -> usize {
        let place = self.pieces.iter().position(|(other, _)| *other == piece);
        place.expect("every piece has a place")
    }

    /// All names, the hidden ones with a mark.
    pub fn names(&self) -> impl Iterator<Item = String> {
        self.pieces.iter().map(written)
    }

    /// The names of one page as they are in the file.
    pub fn written(&self, page: Page) -> String {
        let pieces = self.pieces.iter().filter(|(piece, _)| piece.page() == page);
        pieces.map(written).collect::<Vec<_>>().join(", ")
    }

    pub fn read(&mut self, page: Page, text: &str) {
        let usual = Piece::ALL.into_iter().filter(|piece| piece.page() == page);
        let own = |name: &str| Piece::from_name(name).filter(|piece| piece.page() == page);
        let pieces = arranged(text, usual, own);
        let places = self.pieces.iter_mut();
        let places = places.filter(|(piece, _)| piece.page() == page);
        for (place, piece) in places.zip(pieces) {
            *place = piece;
        }
    }
}

/// All of `usual` once, in the order of the names in `text`, and whether each is shown. What is
/// unknown is left out. What is missing, such as something newer than the file, stands behind the
/// one it usually follows.
fn arranged<T: Copy + PartialEq>(
    text: &str,
    usual: impl IntoIterator<Item = T>,
    named: impl Fn(&str) -> Option<T>,
) -> Vec<(T, bool)> {
    let mut all: Vec<(T, bool)> = Vec::new();
    for name in text.split(',').map(str::trim) {
        let shown = !name.starts_with(HIDDEN);
        if let Some(one) = named(name.trim_start_matches(HIDDEN))
            && !all.iter().any(|(other, _)| *other == one)
        {
            all.push((one, shown));
        }
    }
    let mut before = None;
    for one in usual {
        let place = |wanted| all.iter().position(|(other, _)| *other == wanted);
        if place(one).is_none() {
            let at = before.and_then(place).map_or(0, |place| place + 1);
            all.insert(at, (one, true));
        }
        before = Some(one);
    }
    all
}

fn written((piece, shown): &(Piece, bool)) -> String {
    let mark = if *shown { "" } else { "-" };
    format!("{mark}{}", piece.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(page: Page, text: &str) -> String {
        let mut layout = Layout::default();
        layout.read(page, text);
        let mut all: Vec<_> = layout
            .pieces
            .iter()
            .map(|(piece, _)| piece.name())
            .collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), Piece::ALL.len(), "every piece is there once");
        layout.written(page)
    }

    #[test]
    fn a_page_keeps_its_order_and_what_is_hidden() {
        let own = "fans, -cpu, igpu, gpu, ram, disk, -battery, network";
        assert_eq!(read(Page::Computer, own), own);
        assert_eq!(
            read(Page::Weather, "days, -hours, facts"),
            "days, -hours, facts"
        );
    }

    #[test]
    fn a_damaged_page_still_has_everything_once() {
        let usual = Layout::default().written(Page::Computer);
        assert_eq!(read(Page::Computer, ""), usual);
        assert_eq!(read(Page::Computer, "days, limits, nonsense, , --"), usual);
        assert_eq!(
            read(Page::Agents, "-limits, limits, sessions"),
            "-limits, gemini, sessions"
        );
    }

    #[test]
    fn what_is_new_comes_behind_the_one_it_usually_follows() {
        assert_eq!(
            read(Page::Computer, "battery, -ram, gpu, igpu, cpu"),
            "battery, network, fans, -ram, disk, gpu, igpu, cpu"
        );
        assert_eq!(read(Page::Weather, "days, facts"), "hours, days, facts");
    }

    #[test]
    fn every_tab_stays_there_once() {
        let read = |text: &str| {
            let mut layout = Layout::default();
            layout.read_tabs(text);
            layout.tabs().collect::<Vec<_>>().join(", ")
        };
        let own = "weather, rates, tools, computer, agents";
        assert_eq!(read(own), own);
        assert_eq!(read(""), "computer, agents, rates, weather, tools");
        assert_eq!(
            read("rates, cpu, rates"),
            "computer, agents, rates, weather, tools"
        );
        assert_eq!(
            read("weather, computer"),
            "weather, tools, computer, agents, rates"
        );

        let mut layout = Layout::default();
        layout.shift_tab(Page::Computer, true);
        layout.shift_tab(Page::Tools, false);
        assert_eq!(layout, Layout::default());
        layout.shift_tab(Page::Weather, true);
        layout.shift_tab(Page::Computer, false);
        let tabs: Vec<_> = layout.tabs().collect();
        assert_eq!(tabs, ["agents", "computer", "weather", "rates", "tools"]);
    }

    #[test]
    fn nothing_leaves_its_page() {
        let mut layout = Layout::default();
        layout.shift(Piece::Fans, false);
        layout.shift(Piece::Sessions, true);
        layout.shift(Piece::Cpu, true);
        layout.shift(Piece::Days, false);
        layout.shift(Piece::Clock, true);
        assert_eq!(layout, Layout::default());
        for _ in 0..10 {
            layout.shift(Piece::Fans, true);
        }
        let names: Vec<_> = layout.names().collect();
        assert_eq!(names[..3], ["fans", "cpu", "igpu"]);
        assert_eq!(names[8], "sessions");
        layout.shift(Piece::Fans, false);
        layout.show(Piece::Fans, false);
        assert!(!layout.shows(Piece::Fans) && layout.shows(Piece::Cpu));
        assert!(
            layout
                .written(Page::Computer)
                .starts_with("cpu, -fans, igpu")
        );
    }
}
