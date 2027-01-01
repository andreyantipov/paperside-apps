//! A note that is open. It is laid out from its start to its end when it is drawn for the first time, and from then on
//! only its page is drawn.

use std::cell::{Cell, RefCell};
use std::ops::Range;

use paperside_sdk::ui::canvas::{Canvas, Font, Rect, Style};
use paperside_sdk::ui::collection::options::{Deed, Options};
use paperside_sdk::ui::input::{button::Button, check::Check};
use paperside_sdk::ui::layout::flow;
use paperside_sdk::ui::navigation::window::Label;
use paperside_sdk::ui::tokens::{sizes, spacing};

use crate::note::{self, Kind, Line};

/// What a touch means. The lines follow, each with two: its box, and its words.
const ADD_TEXT: usize = 0;
const ADD_TODO: usize = 1;
const LINE: usize = 2;

/// What a touch on a note is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touched {
    AddText,
    AddTodo,
    /// The line with this number.
    Box(usize),
    Words(usize),
}

/// A line, and the byte of it that a page begins with.
type Start = (usize, usize);

pub struct Open {
    pub name: String,
    pub text: String,
    page: Cell<usize>,
    /// Where the pages start, for an area of this size.
    starts: RefCell<(Option<Rect>, Vec<Start>)>,
}

/// A piece of a line on a page: which one, its bytes, and where it stands.
type Piece = (usize, Range<usize>, Rect);

const fn style(kind: Kind) -> Style {
    match kind {
        Kind::Title => Style::new(Font::Title).bold().lines(u8::MAX),
        _ => Style::new(Font::Body).lines(u8::MAX),
    }
}

impl Open {
    pub const fn new(name: String, text: String, page: usize) -> Self {
        Self { name, text, page: Cell::new(page), starts: RefCell::new((None, Vec::new())) }
    }

    pub fn page(&self) -> usize {
        self.page.get()
    }

    pub fn pages(&self) -> usize {
        self.starts.borrow().1.len().max(1)
    }

    /// Returns whether this is another page.
    pub fn go(&self, page: usize) -> bool {
        self.page.replace(page) != page
    }

    /// It is laid out anew when it is drawn.
    pub fn change(&mut self, text: String) {
        self.text = text;
        self.starts.borrow_mut().0 = None;
    }

    pub fn lines(&self) -> Vec<Line<'_>> {
        note::lines(&self.text)
    }

    pub fn touched(&self, value: usize) -> Option<Touched> {
        let at = value.saturating_sub(LINE) / 2;
        match value {
            ADD_TEXT => Some(Touched::AddText),
            ADD_TODO => Some(Touched::AddTodo),
            _ if at >= self.lines().len() => None,
            _ if (value - LINE).is_multiple_of(2) => Some(Touched::Box(at)),
            _ => Some(Touched::Words(at)),
        }
    }

    pub fn label(&self) -> Option<Label> {
        Label::page(self.page(), self.pages())
    }

    /// Above what adds to it, which stays in its place on every page.
    const fn text_area(area: Rect) -> Rect {
        Rect::new(area.x, area.y, area.width, area.height - sizes::TOUCH - spacing::M)
    }

    fn pieces(&self, canvas: &mut dyn Canvas, area: Rect) -> Vec<Piece> {
        let area = Self::text_area(area);
        let lines = self.lines();
        if self.starts.borrow().0 != Some(area) {
            let (mut starts, mut next) = (Vec::new(), Some((0, 0)));
            while let Some(start) = next {
                starts.push(start);
                next = lay_out(&lines, start, canvas, area).1;
            }
            *self.starts.borrow_mut() = (Some(area), starts);
        }
        self.page.set(self.page.get().min(self.pages() - 1));
        let start = self.starts.borrow().1[self.page.get()];
        lay_out(&lines, start, canvas, area).0
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect, is_covered: bool) {
        let lines = self.lines();
        for (at, bytes, place) in self.pieces(canvas, area) {
            let (line, value) = (&lines[at], LINE + 2 * at);
            let text = &line.text[bytes];
            if let Kind::Todo { done } = line.kind {
                Check { title: text, on: done, value, words: Some(value + 1) }.draw(canvas, place);
            } else {
                if !is_covered {
                    canvas.holdable(place, value + 1);
                }
                let height = canvas.text_height(text, style(line.kind), place.width).min(place.height);
                let y = place.y + (place.height - height) / 2;
                canvas.text(Rect { y, height, ..place }, text, style(line.kind));
            }
        }
        let row = Rect { y: area.bottom() - sizes::TOUCH, height: sizes::TOUCH, ..area };
        for (place, (title, value)) in row.columns(2, spacing::M).zip([("Add Text", ADD_TEXT), ("Add To-do", ADD_TODO)])
        {
            Button { title, value }.draw(canvas, place);
        }
    }

    /// What can be done with one of its lines, beside that.
    pub fn draw_options(
        &self,
        options: Options,
        line: usize,
        canvas: &mut dyn Canvas,
        screen: Rect,
        deeds: &[Deed<'_>],
    ) {
        let area = paperside_sdk::ui::navigation::window::Window::content(screen);
        let place = self.pieces(canvas, area).into_iter().find(|(at, _, _)| *at == line);
        options.draw(canvas, screen, place.map_or(area, |(_, _, place)| place), deeds);
    }
}

/// What fits on one page, and where the next one starts.
fn lay_out(lines: &[Line<'_>], start: Start, canvas: &mut dyn Canvas, area: Rect) -> (Vec<Piece>, Option<Start>) {
    let (first, mut from) = start;
    let (mut y, mut pieces) = (area.y, Vec::new());
    for (at, line) in lines.iter().enumerate().skip(first) {
        let left = area.bottom() - y;
        // A finger needs more room than a line of text takes.
        let around = sizes::FIELD - canvas.text_height("X", style(line.kind), area.width);
        let end = match line.kind {
            Kind::Gap => {
                y += if y == area.y { 0 } else { spacing::S };
                continue;
            }
            // One that is higher than a whole page is cut off at its end.
            Kind::Todo { .. } => line.text.len(),
            Kind::Title | Kind::Text => {
                from += line.text[from..].len() - line.text[from..].trim_start().len();
                let fits = flow::fit(canvas, &line.text[from..], style(line.kind), area.width, left - around);
                // A single word that is higher than the page is cut off as well.
                if fits == 0 && y == area.y { line.text.len() } else { from + fits }
            }
        };
        let height = if let Kind::Todo { done } = line.kind {
            Check { title: line.text, on: done, value: 0, words: None }.height(canvas, area.width)
        } else {
            canvas.text_height(&line.text[from..end], style(line.kind), area.width) + around
        };
        if end == from && !line.text.is_empty() || height > left && y > area.y {
            return (pieces, Some((at, from)));
        }
        let height = height.min(left);
        pieces.push((at, from..end, Rect { y, height, ..area }));
        if end < line.text.len() {
            return (pieces, Some((at, end)));
        }
        y += height;
        from = 0;
    }
    (pieces, None)
}
