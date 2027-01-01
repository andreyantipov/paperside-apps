//! Notes and lists that are written on the iPhone. Here they are read, and their boxes checked.

pub mod note;
mod page;

use paperside_sdk::ui::app::Input;
use paperside_sdk::ui::canvas::{Canvas, Rect};
use paperside_sdk::ui::layout::{entry::Entry, heading::Heading, notice::Notice};
use paperside_sdk::ui::navigation::page::page;
use paperside_sdk::{Program, System};

use page::Open;

/// How many notes a page of the list has.
const ROWS: usize = 9;
/// What a touch on the list means. The notes follow.
const NUMBER: usize = 1;
const NOTE: usize = 2;

pub struct Notes {
    /// Their files. The names begin with the time when they were written, and the newest comes first.
    files: Vec<String>,
    page: usize,
    /// The title and the next line of those on this page.
    shown: Vec<(String, String)>,
    /// The note that the buttons are on, counted on this page.
    cursor: Option<usize>,
    open: Option<Open>,
}

fn read(name: &str, system: &mut dyn System) -> Option<String> {
    system.read(name).map(|text| String::from_utf8_lossy(&text).into_owned())
}

impl Notes {
    fn pages(&self) -> usize {
        self.files.len().div_ceil(ROWS).max(1)
    }

    fn load(&mut self, page: usize, system: &mut dyn System) -> bool {
        let mut files = system.files();
        files.retain(|name| name.ends_with(".txt"));
        files.sort_by(|one, other| other.cmp(one));
        self.files = files;
        self.page = page.min(self.pages() - 1);
        self.cursor = None;
        let names = self.files.iter().skip(self.page * ROWS).take(ROWS);
        self.shown = names.map(|name| note::head(&read(name, system).unwrap_or_default())).collect();
        true
    }

    fn open(&mut self, at: usize, system: &mut dyn System) -> bool {
        let Some(name) = self.files.get(at) else {
            return false;
        };
        self.open = read(name, system).map(|text| Open::new(name.clone(), text));
        self.open.is_some()
    }

    fn input_note(&mut self, input: Input, system: &mut dyn System) -> bool {
        let Some(open) = &mut self.open else {
            return false;
        };
        match input {
            Input::Back => {
                self.open = None;
                self.load(self.page, system)
            }
            Input::Turn { forward: true } | Input::Next => open.turn(true),
            Input::Turn { forward: false } | Input::Previous => open.turn(false),
            Input::Tap(value) => {
                if open.touch(value) {
                    system.write(&open.name, open.text.as_bytes());
                }
                true
            }
            Input::Changed => {
                let (name, place) = (open.name.clone(), open.place());
                self.open = read(&name, system).map(|text| Open::at(name, text, place));
                self.open.is_some() || self.load(self.page, system)
            }
            Input::Hold(_) | Input::Confirm | Input::Action(_) => false,
        }
    }
}

impl Program for Notes {
    fn new(system: &mut dyn System) -> Self {
        let mut notes = Self { files: Vec::new(), page: 0, shown: Vec::new(), cursor: None, open: None };
        notes.load(0, system);
        notes
    }

    fn input(&mut self, input: Input, system: &mut dyn System) -> bool {
        if self.open.is_some() {
            return self.input_note(input, system);
        }
        let last = self.shown.len().saturating_sub(1);
        match input {
            Input::Changed => self.load(self.page, system),
            // Its only action is the latest note.
            Input::Action(_) => self.open(0, system),
            Input::Tap(NUMBER) => self.load((self.page + 1) % self.pages(), system),
            Input::Tap(value) => value.checked_sub(NOTE).is_some_and(|at| self.open(self.page * ROWS + at, system)),
            Input::Turn { forward: true } => self.page + 1 < self.pages() && self.load(self.page + 1, system),
            Input::Turn { forward: false } => self.page > 0 && self.load(self.page - 1, system),
            Input::Confirm => self.cursor.is_some_and(|at| self.open(self.page * ROWS + at, system)),
            Input::Next | Input::Previous if self.shown.is_empty() => false,
            Input::Next => {
                if self.cursor == Some(last) {
                    self.load((self.page + 1) % self.pages(), system);
                }
                self.cursor = Some(self.cursor.map_or(0, |at| at + 1));
                true
            }
            Input::Previous => {
                if matches!(self.cursor, Some(0)) {
                    self.load(self.page.checked_sub(1).unwrap_or(self.pages() - 1), system);
                }
                self.cursor = Some(self.cursor.unwrap_or(self.shown.len()).saturating_sub(1));
                true
            }
            Input::Hold(_) | Input::Back => false,
        }
    }

    fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let area = page(screen);
        if let Some(open) = &self.open {
            return open.draw(canvas, area);
        }
        if self.shown.is_empty() {
            return Notice { title: "No notes yet", text: "Write the first one on your phone" }.draw(canvas, area);
        }
        let heading = Rect { height: Heading::HEIGHT, ..area };
        Heading { title: "Notes", page: self.page, pages: self.pages(), icon: None, value: NUMBER - 1 }
            .draw(canvas, heading);
        let mut place = Rect { y: heading.bottom(), height: Entry::HEIGHT, ..area };
        for (at, (title, detail)) in self.shown.iter().enumerate() {
            Entry { title, detail, focus: self.cursor == Some(at), value: NOTE + at }.draw(canvas, place);
            place.y = place.bottom();
        }
    }
}

paperside_sdk::app!(Notes);
