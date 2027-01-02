//! Notes and lists. They are written here, line by line, and the phone keeps a copy.

pub mod note;
mod page;

use paperside_sdk::ui::app::Input;
use paperside_sdk::ui::canvas::{Canvas, Icon, Rect};
use paperside_sdk::ui::collection::options::{Answer, Deed, Options};
use paperside_sdk::ui::collection::rows::{Moved, Rows};
use paperside_sdk::ui::layout::{entry::Entry, notice::Notice};
use paperside_sdk::ui::navigation::window::{Content, Window, turn};
use paperside_sdk::{Program, System};

use page::{Open, Touched};

/// How many notes a page of the list has.
const ROWS: usize = 8;
/// What a touch on the list means. The notes follow.
const NOTE: usize = 1;
/// Above the list, and on the step back to it. The name of the app is in the status bar.
pub const ALL: &str = "All Notes";
/// The action in the window. Lower numbers belong to what is in it.
const ACTION: usize = 0x7000;

const DELETE: [Deed<'_>; 1] = [Deed::asks("Delete", "Delete this note?", "Your phone deletes it as well")];
const DELETE_LINE: [Deed<'_>; 1] = [Deed::new("Delete")];

/// What is being written.
#[derive(Clone, PartialEq, Eq)]
enum Writing {
    NewNote,
    NewLine {
        is_todo: bool,
    },
    /// The line with this number, which had these words.
    Line(usize, String),
}

/// What there are options for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum About {
    /// The one in the list with this number, or the open one.
    Note(usize),
    Line(usize),
    /// The open one, by its first line.
    Title,
}

pub struct Notes {
    /// Their files. The names begin with the time when they were written, and the newest comes first.
    files: Vec<String>,
    rows: Rows,
    /// The title and the next line of those on this page.
    shown: Vec<(String, String)>,
    open: Option<Open>,
    writing: Option<Writing>,
    options: Option<(About, Options)>,
}

fn read(name: &str, system: &mut dyn System) -> Option<String> {
    system.read(name).map(|text| String::from_utf8_lossy(&text).into_owned())
}

impl Notes {
    fn load(&mut self, rows: Rows, system: &mut dyn System) -> bool {
        self.rows = rows;
        let names = &self.files[rows.shown()];
        self.shown = names.iter().map(|name| note::head(&read(name, system).unwrap_or_default())).collect();
        true
    }

    /// The list again, with what is there now.
    fn list(&mut self, system: &mut dyn System) -> bool {
        self.open = None;
        self.options = None;
        self.files = system.files();
        self.files.retain(|name| name.ends_with(".txt"));
        self.files.sort_by(|one, other| other.cmp(one));
        self.load(Rows::new(self.files.len(), ROWS, ROWS).at(self.rows.page()), system)
    }

    fn open(&mut self, name: &str, page: usize, system: &mut dyn System) -> bool {
        self.open = read(name, system).map(|text| Open::new(name.into(), text, page));
        self.open.is_some() || self.list(system)
    }

    /// Opens the keyboard.
    fn write(&mut self, writing: Writing, system: &mut dyn System) -> bool {
        let (title, text) = match &writing {
            Writing::NewNote => ("New Note", ""),
            Writing::NewLine { is_todo: true } => ("New To-do", ""),
            Writing::NewLine { is_todo: false } => ("New Text", ""),
            Writing::Line(at, text) => (if *at == 0 { "Title" } else { "Edit" }, text.as_str()),
        };
        system.ask(title, text);
        self.writing = Some(writing);
        false
    }

    fn typed(&mut self, system: &mut dyn System) -> bool {
        let (Some(text), Some(writing)) = (system.typed(), self.writing.take()) else {
            return false;
        };
        if writing == Writing::NewNote {
            let note = note::add("", &text, false);
            if note.is_empty() {
                return false;
            }
            let name = free_name(self.files.first(), system);
            system.write(&name, note.as_bytes());
            self.list(system);
            return self.open(&name, 0, system);
        }
        let Some(open) = &mut self.open else {
            return false;
        };
        let changed = match &writing {
            Writing::Line(at, had) => match open.lines().get(*at).filter(|line| line.text == had.as_str()) {
                Some(line) => note::replace(&open.text, line, &text),
                // It has changed meanwhile, and what was written must not get lost.
                None => note::add(&open.text, &text, false),
            },
            Writing::NewLine { is_todo } => note::add(&open.text, &text, *is_todo),
            Writing::NewNote => return false,
        };
        let is_new = matches!(writing, Writing::NewLine { .. });
        if is_new {
            // That is at its end.
            open.go(usize::MAX);
        }
        self.keep(changed, system);
        // Nobody writes a list of one thing. The step back ends it, or an empty line.
        if writing == (Writing::NewLine { is_todo: true }) && !text.trim().is_empty() {
            self.write(writing, system);
        }
        true
    }

    /// The open note has this text now.
    fn keep(&mut self, text: String, system: &mut dyn System) {
        if let Some(open) = &mut self.open
            && open.text != text
        {
            system.write(&open.name, text.as_bytes());
            open.change(text);
        }
    }

    fn choose(&mut self, input: Input, about: About, options: Options, system: &mut dyn System) -> bool {
        let deeds = if let About::Line(_) = about { &DELETE_LINE } else { &DELETE };
        self.options = None;
        match (options.input(input, deeds), about) {
            (Answer::Open(next), _) => {
                self.options = Some((about, next));
                next != options
            }
            (Answer::Closed, _) => input != Input::Changed || self.changed(system),
            (Answer::Do(_), About::Note(_) | About::Title) => {
                let at = if let About::Note(at) = about { at } else { 0 };
                let open = self.open.as_ref().map(|open| &open.name);
                if let Some(name) = open.or_else(|| self.files.get(at)) {
                    system.remove(name);
                }
                self.list(system)
            }
            (Answer::Do(_), About::Line(at)) => {
                let text = self.open.as_ref().and_then(|open| {
                    let lines = open.lines();
                    lines.get(at).map(|line| note::replace(&open.text, line, ""))
                });
                if let Some(text) = text {
                    self.keep(text, system);
                }
                true
            }
        }
    }

    fn changed(&mut self, system: &mut dyn System) -> bool {
        match &self.open {
            Some(open) => {
                let (name, page) = (open.name.clone(), open.page());
                self.open(&name, page, system)
            }
            None => self.list(system),
        }
    }

    fn input_note(&mut self, input: Input, system: &mut dyn System) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        if let Some(page) = turn(input, open.page(), open.pages()) {
            return open.go(page);
        }
        match input {
            Input::Back => self.list(system),
            Input::Tap(ACTION) => {
                self.options = Some((About::Note(0), Options::default()));
                true
            }
            Input::Tap(value) | Input::Hold(value) => {
                let lines = open.lines();
                match open.touched(value) {
                    Some(Touched::AddText) => self.write(Writing::NewLine { is_todo: false }, system),
                    Some(Touched::AddTodo) => self.write(Writing::NewLine { is_todo: true }, system),
                    Some(Touched::Box(at)) => {
                        let text = note::toggle(&open.text, &lines[at]);
                        self.keep(text, system);
                        true
                    }
                    Some(Touched::Words(at)) if matches!(input, Input::Hold(_)) => {
                        // The title stands for the whole note.
                        let about = if at == 0 { About::Title } else { About::Line(at) };
                        self.options = Some((about, Options::default()));
                        true
                    }
                    Some(Touched::Words(at)) => {
                        let text = lines[at].text.to_owned();
                        self.write(Writing::Line(at, text), system)
                    }
                    None => false,
                }
            }
            _ => false,
        }
    }

    fn input_list(&mut self, input: Input, system: &mut dyn System) -> bool {
        let mut rows = self.rows;
        let chosen = match rows.input(input) {
            Moved::Yes => return self.load(rows, system),
            Moved::Stays => return false,
            Moved::Chosen(at) => at,
            Moved::No => match input {
                Input::Tap(ACTION) => return self.write(Writing::NewNote, system),
                Input::Tap(value @ NOTE..) => value - NOTE,
                Input::Hold(value @ NOTE..) if value - NOTE < self.files.len() => {
                    self.options = Some((About::Note(value - NOTE), Options::default()));
                    return true;
                }
                _ => return false,
            },
        };
        let name = self.files.get(chosen).cloned();
        name.is_some_and(|name| self.open(&name, 0, system))
    }
}

/// The time when it is written, to the second, so that the newest comes first. If the clock is behind, or was never set,
/// it is the one after the newest.
fn free_name(newest: Option<&String>, system: &mut dyn System) -> String {
    let now = system.now().map(|now| format!("{now}.txt")).unwrap_or_default();
    if newest.is_none_or(|newest| now > *newest) && !now.is_empty() {
        return now;
    }
    let digits: String =
        newest.map_or_else(String::new, |name| name.chars().filter(char::is_ascii_digit).take(14).collect());
    let next = digits.parse::<u64>().unwrap_or(20_260_101_000_000) + 1;
    format!("{:08}-{:06}.txt", next / 1_000_000, next % 1_000_000)
}

impl Program for Notes {
    fn new(system: &mut dyn System) -> Self {
        let rows = Rows::new(0, ROWS, ROWS);
        let mut notes = Self { files: Vec::new(), rows, shown: Vec::new(), open: None, writing: None, options: None };
        notes.list(system);
        notes
    }

    fn input(&mut self, input: Input, system: &mut dyn System) -> bool {
        if input == Input::Typed {
            return self.typed(system);
        }
        if let Some((about, options)) = self.options {
            return self.choose(input, about, options, system);
        }
        match input {
            Input::Changed => self.changed(system),
            // In the order of `app.json`.
            Input::Action(0) => self.write(Writing::NewNote, system),
            Input::Action(_) => {
                let latest = self.files.first().cloned();
                latest.is_some_and(|name| self.open(&name, 0, system))
            }
            _ if self.open.is_some() => self.input_note(input, system),
            _ => self.input_list(input, system),
        }
    }
}

impl Content for Notes {
    fn window(&self) -> Window {
        let (icon, label, window) = match &self.open {
            Some(open) => (Icon::More, open.label(), Window::new(ALL)),
            None => (Icon::Plus, self.rows.label(), Window::first(ALL)),
        };
        Window { action: Some((icon, ACTION)), label, covered: self.options.is_some(), ..window }
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        if let Some(open) = &self.open {
            return open.draw(canvas, area, self.options.is_some());
        }
        if self.shown.is_empty() {
            return Notice { title: "No notes yet", text: "Touch + to write one" }.draw(canvas, area);
        }
        for (at, (title, detail)) in self.rows.shown().zip(&self.shown) {
            let focus = self.rows.cursor() == Some(at);
            Entry { title, detail, focus, value: NOTE + at }.draw(canvas, self.place(at, area));
        }
    }

    fn draw_over(&self, canvas: &mut dyn Canvas, screen: Rect) {
        match (self.options, &self.open) {
            (Some((About::Line(at), options)), Some(open)) => {
                open.draw_options(options, at, canvas, screen, &DELETE_LINE);
            }
            (Some((About::Title, options)), Some(open)) => open.draw_options(options, 0, canvas, screen, &DELETE),
            (Some((_, options)), Some(_)) => options.draw(canvas, screen, Window::action_place(screen), &DELETE),
            (Some((About::Note(at), options)), None) => {
                options.draw(canvas, screen, self.place(at, self.window().content(screen)), &DELETE);
            }
            _ => {}
        }
    }
}

impl Notes {
    fn place(&self, at: usize, area: Rect) -> Rect {
        let row = at.saturating_sub(self.rows.shown().start) as i16;
        Rect { y: area.y + row * Entry::HEIGHT, height: Entry::HEIGHT, ..area }
    }
}

paperside_sdk::app!(Notes);
