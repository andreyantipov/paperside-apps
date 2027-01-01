//! A note is a text. Its first line is its title, and a line such as `- [ ] Milk` is something to do. All of it is one
//! file that any other program reads as well.

use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Title,
    Text,
    Todo { done: bool },
    Gap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    pub kind: Kind,
    /// Without the signs that only say how it looks.
    pub text: &'a str,
    /// Where that is in the note.
    pub at: usize,
}

/// The lines of a note. Several empty ones in a row are one gap, and there is none at its ends.
pub fn lines(note: &str) -> Vec<Line<'_>> {
    let mut lines: Vec<Line<'_>> = Vec::new();
    for line in note.split('\n') {
        let (kind, text) = match (words_of(line), lines.is_empty()) {
            ("", true) => continue,
            ("", false) => (Kind::Gap, ""),
            _ if let Some((done, text)) = todo(line) => (Kind::Todo { done }, text),
            (text, true) => (Kind::Title, text),
            (text, false) => (Kind::Text, text),
        };
        if kind != Kind::Gap || lines.last().is_some_and(|last| last.kind != Kind::Gap) {
            lines.push(Line { kind, text, at: text.as_ptr().addr().saturating_sub(note.as_ptr().addr()) });
        }
    }
    if lines.last().is_some_and(|last| last.kind == Kind::Gap) {
        lines.pop();
    }
    lines
}

/// The title of a note, and the line after it, for a list.
pub fn head(note: &str) -> (String, String) {
    let mut words = lines(note).into_iter().filter(|line| !line.text.is_empty()).map(|line| line.text.to_owned());
    (words.next().unwrap_or_else(|| "Empty Note".into()), words.next().unwrap_or_default())
}

/// The note with the box of this line checked, or not any more.
pub fn toggle(note: &str, line: &Line<'_>) -> String {
    let Some(at) = note[..line.at].rfind('[').map(|at| at + 1) else {
        return note.into();
    };
    let mark = if note[at..].starts_with(' ') { "x" } else { " " };
    format!("{}{mark}{}", &note[..at], &note[at + 1..])
}

/// The note with other words in this line. Without any the whole line goes.
pub fn replace(note: &str, line: &Line<'_>, text: &str) -> String {
    let text = on_one_line(text);
    let Range { start, end } = if text.is_empty() {
        let start = note[..line.at].rfind('\n').map_or(0, |at| at + 1);
        start..note[line.at..].find('\n').map_or(note.len(), |at| line.at + at + 1)
    } else {
        line.at..line.at + line.text.len()
    };
    format!("{}{text}{}", &note[..start], &note[end..])
}

/// The note with one more line at its end.
pub fn add(note: &str, text: &str, is_todo: bool) -> String {
    let (note, text) = (note.trim_end(), on_one_line(text));
    if text.is_empty() {
        return note.into();
    }
    format!("{note}{}{}{text}\n", if note.is_empty() { "" } else { "\n" }, if is_todo { "- [ ] " } else { "" })
}

fn on_one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ").trim().into()
}

fn words_of(line: &str) -> &str {
    line.trim().trim_start_matches('#').trim_start()
}

fn todo(line: &str) -> Option<(bool, &str)> {
    let (mark, text) = line.trim_start().strip_prefix("- [")?.split_once(']')?;
    let done = match mark {
        " " => false,
        "x" | "X" => true,
        _ => return None,
    };
    Some((done, text.trim()))
}
