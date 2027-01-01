//! A note that is open. It is laid out from its start to its end when it is drawn for the first time, and from then on
//! only its page is drawn.

use std::cell::{Cell, RefCell};

use paperside_sdk::ui::canvas::{Canvas, Font, Rect, Style};
use paperside_sdk::ui::input::check::Check;
use paperside_sdk::ui::layout::flow;
use paperside_sdk::ui::tokens::{sizes, spacing};

use crate::note::{self, Line};

/// A touch on the number of the page. Any other is the place of a box in the note, which is never 0.
const NUMBER: usize = 0;

/// A line, and the byte of it that a page begins with.
type Start = (usize, usize);

pub struct Open {
    pub name: String,
    pub text: String,
    page: Cell<usize>,
    /// Where the pages start, for an area of this size.
    starts: RefCell<(Option<Rect>, Vec<Start>)>,
}

const fn style(line: Line<'_>) -> Style {
    match line {
        Line::Title(_) => Style::new(Font::Title).bold().lines(u8::MAX),
        _ => Style::new(Font::Body).lines(u8::MAX),
    }
}

impl Open {
    pub fn new(name: String, text: String) -> Self {
        Self::at(name, text, 0)
    }

    pub fn at(name: String, text: String, page: usize) -> Self {
        Self { name, text, page: Cell::new(page), starts: RefCell::new((None, Vec::new())) }
    }

    pub fn place(&self) -> usize {
        self.page.get()
    }

    fn pages(&self) -> usize {
        self.starts.borrow().1.len().max(1)
    }

    pub fn turn(&mut self, forward: bool) -> bool {
        let page = self.page.get();
        let next = if forward { page + 1 } else { page.wrapping_sub(1) };
        if next < self.pages() {
            self.page.set(next);
        }
        page != self.page.get()
    }

    /// Returns whether this has changed the note.
    pub fn touch(&mut self, value: usize) -> bool {
        if value == NUMBER {
            self.page.set((self.page.get() + 1) % self.pages());
            return false;
        }
        let is_box = note::lines(&self.text).iter().any(|line| matches!(line, Line::Todo { at, .. } if *at == value));
        if is_box {
            self.text = note::toggle(&self.text, value);
        }
        is_box
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let lines = note::lines(&self.text);
        // Every page has room for its number, so that the text does not move when a note gets longer.
        let text = Rect { height: area.height - sizes::TOUCH, ..area };
        if self.starts.borrow().0 != Some(text) {
            let mut starts = Vec::new();
            let mut next = Some((0, 0));
            while let Some(start) = next {
                starts.push(start);
                next = lay_out(&lines, start, canvas, text, false);
            }
            self.page.set(self.page.get().min(starts.len() - 1));
            *self.starts.borrow_mut() = (Some(text), starts);
        }
        let start = self.starts.borrow().1[self.page.get()];
        lay_out(&lines, start, canvas, text, true);
        if self.pages() > 1 {
            let number = format!("{} of {}", self.page.get() + 1, self.pages());
            let style = Style::new(Font::Footnote).centered();
            let place = Rect { y: text.bottom(), height: sizes::TOUCH, ..area };
            canvas.touchable(place, NUMBER);
            let height = canvas.text_height(&number, style, place.width);
            canvas.text(Rect { y: place.bottom() - height, height, ..place }, &number, style);
        }
    }
}

/// Goes through what fits on one page, and draws it if that is asked for. Returns where the next page starts.
fn lay_out(lines: &[Line<'_>], start: Start, canvas: &mut dyn Canvas, area: Rect, draws: bool) -> Option<Start> {
    let (first, mut from) = start;
    let mut y = area.y;
    for (at, line) in lines.iter().enumerate().skip(first) {
        let left = area.bottom() - y;
        match *line {
            Line::Gap => y += if y == area.y { 0 } else { spacing::M },
            Line::Todo { text, done, at: value } => {
                let check = Check { title: text, on: done, value };
                let height = check.height(canvas, area.width);
                // One that is higher than a whole page is cut off at its end.
                if height > left && y > area.y {
                    return Some((at, 0));
                }
                if draws {
                    check.draw(canvas, Rect { y, height: height.min(left), ..area });
                }
                y += height;
            }
            Line::Title(text) | Line::Text(text) => {
                let (style, rest) = (style(*line), text[from..].trim_start());
                let skipped = text.len() - rest.len();
                let mut end = flow::fit(canvas, rest, style, area.width, left);
                if end == 0 && y > area.y && !rest.is_empty() {
                    return Some((at, from));
                }
                if end == 0 {
                    // A single word that is higher than the page, which is cut off.
                    end = rest.len();
                }
                let height = canvas.text_height(&rest[..end], style, area.width).min(left);
                if draws {
                    canvas.text(Rect { y, height, ..area }, &rest[..end], style);
                }
                if end < rest.len() {
                    return Some((at, skipped + end));
                }
                y += height + if matches!(line, Line::Title(_)) { spacing::M } else { spacing::XS };
            }
        }
        from = 0;
    }
    None
}
