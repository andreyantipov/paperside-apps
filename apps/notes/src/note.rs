//! A note is a text. Its first line is its title, and a line such as `- [ ] Milk` is something to do.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line<'a> {
    Title(&'a str),
    Text(&'a str),
    Todo {
        text: &'a str,
        done: bool,
        /// Where its box is in the note: the byte between the brackets.
        at: usize,
    },
    Gap,
}

/// The lines of a note. Several empty ones in a row are one gap, and there is none at its ends.
pub fn lines(note: &str) -> Vec<Line<'_>> {
    let mut lines = Vec::new();
    let mut start = 0;
    for line in note.split_inclusive('\n') {
        let next = match (text_of(line), lines.is_empty()) {
            ("", true) => None,
            ("", false) => Some(Line::Gap),
            _ if let Some((done, text, at)) = todo(line) => Some(Line::Todo { text, done, at: start + at }),
            (text, true) => Some(Line::Title(text)),
            (text, false) => Some(Line::Text(text)),
        };
        if let Some(line) = next
            && !(line == Line::Gap && lines.last() == Some(&Line::Gap))
        {
            lines.push(line);
        }
        start += line.len();
    }
    if lines.last() == Some(&Line::Gap) {
        lines.pop();
    }
    lines
}

/// The title of a note, and the line after it, for a list.
pub fn head(note: &str) -> (String, String) {
    let mut words = lines(note).into_iter().filter_map(|line| match line {
        Line::Title(text) | Line::Text(text) | Line::Todo { text, .. } => Some(text.to_owned()),
        Line::Gap => None,
    });
    (words.next().unwrap_or_else(|| "Empty Note".into()), words.next().unwrap_or_default())
}

/// The note with this box checked, or not any more.
pub fn toggle(note: &str, at: usize) -> String {
    let mark = if note[at..].starts_with(' ') { "x" } else { " " };
    format!("{}{mark}{}", &note[..at], &note[at + 1..])
}

/// Without the signs that only say how it looks.
fn text_of(line: &str) -> &str {
    line.trim().trim_start_matches('#').trim_start()
}

fn todo(line: &str) -> Option<(bool, &str, usize)> {
    let at = line.len() - line.trim_start().len() + "- [".len();
    let (mark, text) = line.trim().strip_prefix("- [")?.split_once(']')?;
    let done = match mark {
        " " => false,
        "x" | "X" => true,
        _ => return None,
    };
    Some((done, text.trim(), at))
}
