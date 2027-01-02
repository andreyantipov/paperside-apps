//! A month, and below it what is planned for one of its days. Each day with a plan is a file with its date as the name.

mod month;
pub mod plan;

use paperside_sdk::ui::app::Input;
use paperside_sdk::ui::canvas::{Canvas, Font, Icon, Rect, Style};
use paperside_sdk::ui::collection::options::{Answer, Deed, Options};
use paperside_sdk::ui::collection::rows::{Moved, Rows};
use paperside_sdk::ui::date::Date;
use paperside_sdk::ui::layout::{entry::Entry, line::Line, notice::Notice};
use paperside_sdk::ui::navigation::window::{Content, Label, NEXT, Window};
use paperside_sdk::ui::tokens::spacing;
use paperside_sdk::{Program, System};

use month::Month;

/// How many plans there is room for below a month of six weeks.
const ROWS: usize = 3;
/// What a touch means. The days follow, and after them the plans.
const ADD: usize = 0;
const TODAY: usize = 1;
const DAY: usize = 2;
const PLAN: usize = DAY + 31;

const DELETE: [Deed<'_>; 1] = [Deed::new("Delete")];

pub struct Calendar {
    /// Nothing if Picco does not know it.
    today: Option<Date>,
    chosen: Date,
    /// The days of this month that something is planned for.
    planned: Vec<u8>,
    plans: Vec<String>,
    rows: Rows,
    /// The plan with its text that is being written, or a new one.
    writing: Option<(Date, Option<String>)>,
    /// What can be done with the plan with this number.
    options: Option<(usize, Options)>,
}

fn file(date: Date) -> String {
    format!("{}.txt", date.text())
}

fn plans(date: Date, system: &mut dyn System) -> Vec<String> {
    plan::sorted(&String::from_utf8_lossy(&system.read(&file(date)).unwrap_or_default()))
}

impl Calendar {
    fn choose(&mut self, date: Date, system: &mut dyn System) -> bool {
        self.chosen = date;
        self.options = None;
        let days = system.files().into_iter().filter_map(|name| Date::parse(name.strip_suffix(".txt")?));
        self.planned = days.filter(|day| (day.year, day.month) == (date.year, date.month)).map(|day| day.day).collect();
        self.plans = plans(date, system);
        // The last line says that there are more.
        let fit = if self.plans.len() > ROWS { ROWS - 1 } else { ROWS };
        self.rows = Rows::new(self.plans.len(), fit, fit);
        true
    }

    fn keep(&mut self, date: Date, plans: &[String], system: &mut dyn System) {
        if plans.is_empty() {
            system.remove(&file(date));
        } else {
            system.write(&file(date), (plans.join("\n") + "\n").as_bytes());
        }
        self.choose(date, system);
    }

    fn write(&mut self, plan: Option<String>, system: &mut dyn System) -> bool {
        let title = if plan.is_some() { "Edit" } else { "New, such as 18:30 Dinner" };
        system.ask(title, plan.as_deref().unwrap_or_default());
        self.writing = Some((self.chosen, plan));
        false
    }

    fn typed(&mut self, system: &mut dyn System) -> bool {
        let (Some(text), Some((date, had))) = (system.typed(), self.writing.take()) else {
            return false;
        };
        let mut plans = plans(date, system);
        if let Some(at) = had.and_then(|had| plans.iter().position(|plan| *plan == had)) {
            plans.remove(at);
        }
        plans.push(text.replace(['\n', '\r'], " "));
        self.keep(date, &plan::sorted(&plans.join("\n")), system);
        true
    }

    fn delete(&mut self, at: usize, system: &mut dyn System) {
        let mut plans = self.plans.clone();
        if at < plans.len() {
            plans.remove(at);
            self.keep(self.chosen, &plans, system);
        }
    }

    /// Another month, with today if it is there.
    fn turn(&mut self, forward: bool, system: &mut dyn System) -> bool {
        let first = self.chosen.turn(forward);
        let is_there = |today: &Date| (today.year, today.month) == (first.year, first.month);
        self.choose(self.today.filter(is_there).unwrap_or(first), system)
    }

    /// The day after, or before.
    fn step(&mut self, forward: bool, system: &mut dyn System) -> bool {
        let day = self.chosen.day;
        let next = if forward && day < self.chosen.days() {
            Date { day: day + 1, ..self.chosen }
        } else if !forward && day > 1 {
            Date { day: day - 1, ..self.chosen }
        } else {
            let first = self.chosen.turn(forward);
            if forward { first } else { Date { day: first.days(), ..first } }
        };
        self.choose(next, system)
    }

    fn note_today(&mut self, system: &mut dyn System) {
        self.today = system.now().and_then(|now| Date::parse(&now));
    }
}

impl Program for Calendar {
    fn new(system: &mut dyn System) -> Self {
        let nowhere = Date { year: 2026, month: 1, day: 1 };
        let mut calendar = Self {
            today: None,
            chosen: nowhere,
            planned: Vec::new(),
            plans: Vec::new(),
            rows: Rows::default(),
            writing: None,
            options: None,
        };
        calendar.note_today(system);
        calendar.choose(calendar.today.unwrap_or(nowhere), system);
        calendar
    }

    fn input(&mut self, input: Input, system: &mut dyn System) -> bool {
        let knew = self.today;
        self.note_today(system);
        let Some(today) = self.today else {
            return knew.is_some();
        };
        if knew.is_none() {
            return self.choose(today, system);
        }
        if input == Input::Typed {
            return self.typed(system);
        }
        if let Some((at, options)) = self.options {
            self.options = None;
            return match options.input(input, &DELETE) {
                Answer::Open(next) => {
                    self.options = Some((at, next));
                    next != options
                }
                Answer::Closed => true,
                Answer::Do(_) => {
                    self.delete(at, system);
                    true
                }
            };
        }
        match input {
            Input::Turn { forward } => self.turn(forward, system),
            Input::Next | Input::Previous => self.step(input == Input::Next, system),
            Input::Tap(NEXT) => self.rows.input(input) == Moved::Yes,
            Input::Tap(ADD) | Input::Confirm | Input::Action(1) => self.write(None, system),
            Input::Tap(TODAY) | Input::Action(_) => self.choose(today, system),
            Input::Tap(value @ DAY..PLAN) => {
                let day = (value - DAY) as u8 + 1;
                day <= self.chosen.days() && self.choose(Date { day, ..self.chosen }, system)
            }
            Input::Tap(value) => {
                let plan = self.plans.get(value - PLAN).cloned();
                plan.is_some_and(|plan| self.write(Some(plan), system))
            }
            Input::Hold(value) => {
                let at = value.checked_sub(PLAN).filter(|at| *at < self.plans.len());
                self.options = at.map(|at| (at, Options::default()));
                at.is_some()
            }
            Input::Changed => self.choose(self.chosen, system),
            Input::Back | Input::Typed | Input::Menu(_) => false,
        }
    }
}

impl Calendar {
    const fn month(&self, today: Date) -> Month<'_> {
        let value = if self.options.is_some() { None } else { Some(DAY) };
        Month { chosen: self.chosen, today, planned: self.planned.as_slice(), value }
    }

    fn place(&self, at: usize, area: Rect) -> Rect {
        // The line lies in the middle of the gap above them.
        let top = area.y + self.month(self.chosen).height() + spacing::M;
        let row = at.saturating_sub(self.rows.shown().start) as i16;
        Rect { y: top + row * Entry::LOW, height: Entry::LOW, ..area }
    }
}

impl Content for Calendar {
    fn window(&self) -> Window {
        let Some(today) = self.today else {
            return Window::default();
        };
        let label = (self.chosen != today).then(|| Label { text: "Today".into(), value: TODAY });
        let title = format!("{} {}", self.chosen.month_name(), self.chosen.year);
        Window { action: Some((Icon::Plus, ADD)), label, covered: self.options.is_some(), ..Window::first(title) }
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let Some(today) = self.today else {
            return Notice { title: "No date yet", text: "Your phone tells it with Sync" }.draw(canvas, area);
        };
        self.month(today).draw(canvas, area);
        let first = self.place(0, area);
        Line.draw(canvas, Rect { y: area.y + self.month(self.chosen).height() + spacing::XS, ..area });
        let small = Style::new(Font::Footnote).centered();
        let in_middle = |canvas: &mut dyn Canvas, place: Rect, text: &str| {
            let height = canvas.text_height(text, small, place.width);
            canvas.text(Rect { y: place.y + (place.height - height) / 2, height, ..place }, text, small);
        };
        if self.plans.is_empty() {
            return in_middle(canvas, first, "Nothing planned");
        }
        for at in self.rows.shown() {
            let entry = Entry { title: &self.plans[at], detail: "", focus: false, value: PLAN + at };
            entry.draw(canvas, self.place(at, area));
        }
        if let Some(Label { text, value }) = self.rows.label() {
            let place = self.place(self.rows.shown().start + ROWS - 1, area);
            canvas.touchable(place, value);
            in_middle(canvas, place, &text);
        }
    }

    fn draw_over(&self, canvas: &mut dyn Canvas, screen: Rect) {
        if let Some((at, options)) = self.options {
            options.draw(canvas, screen, self.place(at, self.window().content(screen)), &DELETE);
        }
    }
}

paperside_sdk::app!(Calendar);
