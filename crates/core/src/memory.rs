//! The few things Peeko keeps in mind about the user. An AI decides what is worth a note, this
//! decides what fits. What the AI is told about it is in `persona/remembers.md`.

/// Also in `persona/remembers.md`.
const MOST: usize = 12;
/// Characters of a note. The AI is asked for less.
const LONGEST: usize = 80;
/// Characters of all notes, because they are sent along with every question.
const ROOM: usize = 800;

/// What an answer has done to the notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// There is something new, perhaps in place of something old.
    Noted,
    Forgotten,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notes(Vec<String>);

impl Notes {
    /// One note in each line. Whatever does not fit is left out.
    pub fn parse(text: &str) -> Self {
        let mut notes = Self::default();
        for line in text.lines() {
            notes.add(line);
        }
        notes
    }

    pub fn to_text(&self) -> String {
        self.0.iter().map(|note| format!("{note}\n")).collect()
    }

    pub fn list(&self) -> &[String] {
        &self.0
    }

    /// Returns whether it is a new note and has found room. Nothing is dropped for it, because the
    /// oldest note may well be the name.
    pub fn add(&mut self, note: &str) -> bool {
        let note = tidy(note);
        let known = |old: &String| old.to_lowercase() == note.to_lowercase();
        let length = |note: &str| note.chars().count();
        let used: usize = self.0.iter().map(|note| length(note)).sum();
        let fits = self.0.len() < MOST && used + length(&note) <= ROOM;
        let new = !note.is_empty() && fits && !self.0.iter().any(known);
        if new {
            self.0.push(note);
        }
        new
    }

    pub fn remove(&mut self, note: &str) -> bool {
        let before = self.0.len();
        self.0.retain(|old| old != note);
        self.0.len() != before
    }

    /// The numbers in `forget` are from the list that was sent, which the user may have changed
    /// since.
    pub fn update(
        &mut self,
        sent: &Notes,
        remember: &[String],
        forget: &[usize],
    ) -> Option<Change> {
        let before = self.clone();
        for number in forget {
            if let Some(note) = number.checked_sub(1).and_then(|at| sent.0.get(at)) {
                self.remove(note);
            }
        }
        for note in remember {
            self.add(note);
        }
        if self.0.iter().any(|note| !before.0.contains(note)) {
            Some(Change::Noted)
        } else {
            (self.0.len() < before.0.len()).then_some(Change::Forgotten)
        }
    }

    /// For the AI.
    pub fn describe(&self) -> String {
        let mut lines = vec!["# What you remember\n".to_owned()];
        lines.extend((1..).zip(&self.0).map(|(n, note)| format!("{n}. {note}")));
        if self.0.is_empty() {
            lines.push("Nothing yet.".into());
        }
        lines.join("\n")
    }
}

/// One line that is not too long.
fn tidy(note: &str) -> String {
    let note = note.split_whitespace().collect::<Vec<_>>().join(" ");
    if note.chars().count() <= LONGEST {
        return note;
    }
    let cut: String = note.chars().take(LONGEST - 1).collect();
    let end = cut.rfind(' ').unwrap_or(cut.len());
    format!("{}…", &cut[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(list: &[&str]) -> Notes {
        Notes::parse(&list.join("\n"))
    }

    #[test]
    fn notes_survive_being_written_down() {
        let some = notes(&["Adı Deniz", "Blok kulelerini sever"]);
        assert_eq!(Notes::parse(&some.to_text()), some);
        assert_eq!(Notes::parse(""), Notes::default());
        // Whatever has happened to the file
        let odd = Notes::parse("\r\n  a \t b \r\n\n\u{0}\na b\n");
        assert_eq!(odd.list()[0], "a b");
        assert_eq!(odd.list().iter().filter(|note| *note == "a b").count(), 1);
    }

    #[test]
    fn a_note_is_one_short_line() {
        let mut some = Notes::default();
        assert!(some.add(" Two\nlines "));
        assert!(!some.add("two lines") && !some.add(" \n "));
        assert!(some.add(&"üç kelime ".repeat(30)));
        assert!(some.add(&"ş".repeat(300)));
        assert_eq!(some.list()[0], "Two lines");
        assert!(some.list().iter().all(|n| n.chars().count() <= LONGEST));
        assert_eq!(Notes::parse(&some.to_text()), some);
    }

    #[test]
    fn there_is_room_for_a_few_and_none_is_dropped() {
        let mut some = Notes::default();
        let added = (0..20).filter(|i| some.add(&format!("note {i}"))).count();
        assert_eq!((added, some.list()[0].as_str()), (MOST, "note 0"));

        let mut long = Notes::default();
        for letter in 'a'..='z' {
            long.add(&letter.to_string().repeat(LONGEST));
        }
        let used: usize = long.list().iter().map(|n| n.chars().count()).sum();
        assert_eq!(used, ROOM);
    }

    #[test]
    fn a_changed_fact_takes_the_place_of_the_old_one_even_when_full() {
        let list: Vec<_> = (1..=MOST).map(|i| format!("note {i}")).collect();
        let mut full = Notes::parse(&list.join("\n"));
        let sent = full.clone();
        assert_eq!(full.update(&sent, &["more".into()], &[]), None);
        let change = full.update(&sent, &["more".into()], &[2]);
        assert_eq!(change, Some(Change::Noted));
        assert_eq!(full.list().len(), MOST);
        assert!(!full.list().contains(&"note 2".into()));
        assert_eq!(full.list().last().unwrap(), "more");
    }

    #[test]
    fn forgets_what_was_meant_and_ignores_wrong_numbers() {
        let sent = notes(&["one", "two", "three"]);
        let mut now = sent.clone();
        // Deleted by the user while Peeko was thinking
        now.remove("one");
        assert_eq!(now.update(&sent, &[], &[1, 0, 4, usize::MAX]), None);
        // Forgotten and noted again in the same breath
        assert_eq!(now.update(&sent, &["two".into()], &[2]), None);
        assert_eq!(now.update(&sent, &[], &[2, 2]), Some(Change::Forgotten));
        assert_eq!(now, notes(&["three"]));
    }

    #[test]
    fn numbers_its_notes_from_one() {
        assert!(notes(&["a", "b"]).describe().ends_with("\n1. a\n2. b"));
        assert!(Notes::default().describe().ends_with("Nothing yet."));
    }
}
