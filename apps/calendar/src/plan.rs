//! What is planned for a day: one line for each, and those with a time begin with it.

/// The lines of a day in their order: first what lasts all day, then by time.
pub fn sorted(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(tidy).filter(|line| !line.is_empty()).collect();
    lines.sort_by_key(|line| time_of(line));
    lines
}

/// `9:30 Dentist`, `9.30 Dentist` and `09:30  Dentist` are the same.
pub fn tidy(line: &str) -> String {
    let line = line.trim();
    let (first, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    match time(first) {
        Some((hour, minute)) => format!("{hour:02}:{minute:02} {}", rest.trim()).trim_end().into(),
        None => line.into(),
    }
}

fn time_of(line: &str) -> Option<(u8, u8)> {
    time(line.split(' ').next()?)
}

fn time(word: &str) -> Option<(u8, u8)> {
    let (hour, minute) = word.split_once([':', '.'])?;
    let number = |text: &str| text.bytes().all(|digit| digit.is_ascii_digit()).then(|| text.parse::<u8>().ok())?;
    let (hour, minute) =
        ((1..=2).contains(&hour.len()).then(|| number(hour))??, (minute.len() == 2).then(|| number(minute))??);
    (hour < 24 && minute < 60).then_some((hour, minute))
}
