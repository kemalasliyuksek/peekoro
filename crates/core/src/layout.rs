//! What the pages of the panel show, and in which order.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Computer,
    Agents,
    Rates,
    Weather,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Computer, Page::Agents, Page::Rates, Page::Weather];

    /// Its name in the file.
    pub fn key(self) -> &'static str {
        match self {
            Page::Computer => "panel_computer",
            Page::Agents => "panel_agents",
            Page::Rates => "panel_rates",
            Page::Weather => "panel_weather",
        }
    }
}

/// What the user can hide or move. Never where data comes from and how old it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Cpu,
    Integrated,
    Gpu,
    Ram,
    Battery,
    Network,
    Fans,
    Sessions,
    Limits,
    Graph,
    Change,
    Hours,
    Facts,
    Days,
}

/// What stands in front of a hidden one, in the file and for QML.
const HIDDEN: char = '-';

impl Piece {
    /// As they are without any changes, page by page.
    const ALL: [Piece; 14] = [
        Piece::Cpu,
        Piece::Integrated,
        Piece::Gpu,
        Piece::Ram,
        Piece::Battery,
        Piece::Network,
        Piece::Fans,
        Piece::Sessions,
        Piece::Limits,
        Piece::Graph,
        Piece::Change,
        Piece::Hours,
        Piece::Facts,
        Piece::Days,
    ];

    fn page(self) -> Page {
        match self {
            Piece::Cpu
            | Piece::Integrated
            | Piece::Gpu
            | Piece::Ram
            | Piece::Battery
            | Piece::Network
            | Piece::Fans => Page::Computer,
            Piece::Sessions | Piece::Limits => Page::Agents,
            Piece::Graph | Piece::Change => Page::Rates,
            Piece::Hours | Piece::Facts | Piece::Days => Page::Weather,
        }
    }

    /// In the file and in QML.
    pub fn name(self) -> &'static str {
        match self {
            Piece::Cpu => "cpu",
            Piece::Integrated => "igpu",
            Piece::Gpu => "gpu",
            Piece::Ram => "ram",
            Piece::Battery => "battery",
            Piece::Network => "network",
            Piece::Fans => "fans",
            Piece::Sessions => "sessions",
            Piece::Limits => "limits",
            Piece::Graph => "graph",
            Piece::Change => "change",
            Piece::Hours => "hours",
            Piece::Facts => "facts",
            Piece::Days => "days",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|piece| piece.name() == name)
    }
}

/// Every piece once and whether it is shown. Those of a page are always next to each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout([(Piece, bool); Piece::ALL.len()]);

impl Default for Layout {
    fn default() -> Self {
        Self(Piece::ALL.map(|piece| (piece, true)))
    }
}

impl Layout {
    pub fn shows(&self, piece: Piece) -> bool {
        self.0.contains(&(piece, true))
    }

    pub fn show(&mut self, piece: Piece, shown: bool) {
        let place = self.place(piece);
        self.0[place].1 = shown;
    }

    /// Changes places with the one above or below, if there is one on the same page.
    pub fn shift(&mut self, piece: Piece, up: bool) {
        let from = self.place(piece);
        let to = if up {
            from.checked_sub(1)
        } else {
            Some(from + 1)
        };
        let other = to.and_then(|to| Some((to, self.0.get(to)?.0)));
        if let Some((to, _)) = other.filter(|(_, other)| other.page() == piece.page()) {
            self.0.swap(from, to);
        }
    }

    fn place(&self, piece: Piece) -> usize {
        let place = self.0.iter().position(|(other, _)| *other == piece);
        place.expect("every piece has a place")
    }

    /// All names, the hidden ones with a mark.
    pub fn names(&self) -> impl Iterator<Item = String> {
        self.0.iter().map(written)
    }

    /// The names of one page as they are in the file.
    pub fn written(&self, page: Page) -> String {
        let pieces = self.0.iter().filter(|(piece, _)| piece.page() == page);
        pieces.map(written).collect::<Vec<_>>().join(", ")
    }

    /// What is unknown is left out. What is missing, such as something newer than the file, stands
    /// behind the one it usually follows.
    pub fn read(&mut self, page: Page, text: &str) {
        let mut pieces: Vec<(Piece, bool)> = Vec::new();
        for name in text.split(',').map(str::trim) {
            let shown = !name.starts_with(HIDDEN);
            let piece = Piece::from_name(name.trim_start_matches(HIDDEN));
            let piece = piece.filter(|piece| piece.page() == page);
            if let Some(piece) = piece
                && !pieces.iter().any(|(other, _)| *other == piece)
            {
                pieces.push((piece, shown));
            }
        }
        let usual = Piece::ALL.into_iter().filter(|piece| piece.page() == page);
        let mut before = None;
        for piece in usual {
            let place = |wanted| pieces.iter().position(|(other, _)| *other == wanted);
            if place(piece).is_none() {
                let at = before.and_then(place).map_or(0, |place| place + 1);
                pieces.insert(at, (piece, true));
            }
            before = Some(piece);
        }
        let places = self.0.iter_mut().filter(|(piece, _)| piece.page() == page);
        for (place, piece) in places.zip(pieces) {
            *place = piece;
        }
    }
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
        let mut all: Vec<_> = layout.0.iter().map(|(piece, _)| piece.name()).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), Piece::ALL.len(), "every piece is there once");
        layout.written(page)
    }

    #[test]
    fn a_page_keeps_its_order_and_what_is_hidden() {
        let own = "fans, -cpu, igpu, gpu, ram, -battery, network";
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
            "-limits, sessions"
        );
    }

    #[test]
    fn what_is_new_comes_behind_the_one_it_usually_follows() {
        assert_eq!(
            read(Page::Computer, "battery, -ram, gpu, igpu, cpu"),
            "battery, network, fans, -ram, gpu, igpu, cpu"
        );
        assert_eq!(read(Page::Weather, "days, facts"), "hours, days, facts");
    }

    #[test]
    fn nothing_leaves_its_page() {
        let mut layout = Layout::default();
        layout.shift(Piece::Fans, false);
        layout.shift(Piece::Sessions, true);
        layout.shift(Piece::Cpu, true);
        layout.shift(Piece::Days, false);
        assert_eq!(layout, Layout::default());
        for _ in 0..10 {
            layout.shift(Piece::Fans, true);
        }
        let names: Vec<_> = layout.names().collect();
        assert_eq!(names[..3], ["fans", "cpu", "igpu"]);
        assert_eq!(names[7], "sessions");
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
