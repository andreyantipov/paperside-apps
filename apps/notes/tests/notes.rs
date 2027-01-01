use std::collections::BTreeMap;

use notes::Notes;
use notes::note::{Line, head, lines, toggle};
use paperside_sdk::ui::app::Input;
use paperside_sdk::{Program, System};
use paperside_ui::testing::{Page, SCREEN};

#[derive(Default)]
struct Folder(BTreeMap<String, String>);

impl System for Folder {
    fn files(&mut self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        self.0.get(name).map(|text| text.clone().into_bytes())
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        self.0.insert(name.into(), String::from_utf8(bytes.into()).unwrap()).is_some()
    }
    fn close(&mut self) {}
}

fn folder(notes: &[&str]) -> Folder {
    Folder(notes.iter().enumerate().map(|(at, text)| (format!("{at:03}.txt"), (*text).into())).collect())
}

fn draw(notes: &Notes) -> Page {
    let mut page = Page::default();
    notes.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0]);
    page
}

const SHOPPING: &str = "# Shopping\n\n\nFor Sunday\n- [ ] Milk\n  - [x] Bread, if they have the dark one\n\n";

#[test]
fn a_note_is_made_of_lines() {
    let expected = [
        Line::Title("Shopping"),
        Line::Gap,
        Line::Text("For Sunday"),
        Line::Todo { text: "Milk", done: false, at: 27 },
        Line::Todo { text: "Bread, if they have the dark one", done: true, at: 40 },
    ];
    assert_eq!(lines(SHOPPING), expected);
    assert_eq!(lines("\n - [ ] One"), [Line::Todo { text: "One", done: false, at: 5 }]);
    assert_eq!(lines("- [?] One\r\n"), [Line::Title("- [?] One")]);
    assert_eq!(lines("\n\n"), []);
    assert_eq!(head(SHOPPING), ("Shopping".into(), "For Sunday".into()));
    assert_eq!(head(""), ("Empty Note".into(), String::new()));
    assert_eq!(
        toggle(&toggle(SHOPPING, 27), 40),
        SHOPPING.replace("[ ]", "[?]").replace("[x]", "[ ]").replace('?', "x")
    );
}

#[test]
fn without_notes_it_says_where_they_come_from() {
    let mut folder = Folder::default();
    let mut notes = Notes::new(&mut folder);
    assert_eq!(draw(&notes).texts[0], "No notes yet");
    for input in [Input::Next, Input::Previous, Input::Confirm, Input::Action(0), Input::Back] {
        assert!(!notes.input(input, &mut folder));
    }
    folder.0.insert("1.txt".into(), "One".into());
    assert!(notes.input(Input::Changed, &mut folder));
    assert!(draw(&notes).texts.contains(&"One".into()));
}

#[test]
fn the_newest_note_comes_first_and_opens() {
    let mut folder = folder(&["Old\nlong ago", SHOPPING]);
    let mut notes = Notes::new(&mut folder);
    let page = draw(&notes);
    assert_eq!(page.texts, ["Notes", "Shopping", "For Sunday", "Old", "long ago"]);
    assert!(notes.input(Input::Tap(page.touch[1].1), &mut folder));
    assert_eq!(draw(&notes).texts, ["Old", "long ago"]);
    assert!(notes.input(Input::Back, &mut folder));
    assert!(notes.input(Input::Action(0), &mut folder));
    assert_eq!(draw(&notes).texts[0], "Shopping");
}

#[test]
fn a_box_is_checked_and_kept() {
    let mut folder = folder(&[SHOPPING]);
    let mut notes = Notes::new(&mut folder);
    notes.input(Input::Action(0), &mut folder);
    let page = draw(&notes);
    assert_eq!(page.touch.len(), 2);
    for (_, value) in page.touch {
        assert!(notes.input(Input::Tap(value), &mut folder));
    }
    assert!(folder.0["000.txt"].contains("- [x] Milk\n  - [ ] Bread"));

    // The phone is faster than the finger.
    folder.0.insert("000.txt".into(), "New".into());
    assert!(notes.input(Input::Changed, &mut folder));
    assert_eq!(draw(&notes).texts, ["New"]);
    folder.0.clear();
    assert!(notes.input(Input::Changed, &mut folder));
    assert_eq!(draw(&notes).texts[0], "No notes yet");
}

#[test]
fn a_long_note_has_pages_and_loses_no_word() {
    let words: Vec<String> = (0..1500).map(|at| format!("word{at}")).collect();
    let text = format!("Long\n{}\n- [ ] Last\n{}", words.join(" "), "x".repeat(3000));
    let mut folder = folder(&[&text]);
    let mut notes = Notes::new(&mut folder);
    notes.input(Input::Action(0), &mut folder);
    let mut seen = draw(&notes).texts;
    while notes.input(Input::Turn { forward: true }, &mut folder) {
        seen.extend(draw(&notes).texts);
    }
    let pages = seen.iter().filter(|text| text.contains(" of ")).count();
    assert!(pages > 2, "{pages}");
    seen.retain(|text| !text.contains(" of "));
    let all = seen.join(" ");
    assert_eq!(all.split_whitespace().skip(1).take(1501).collect::<Vec<_>>()[..1500], words);
    assert!(all.contains("Last"));
    while notes.input(Input::Turn { forward: false }, &mut folder) {}
    assert_eq!(draw(&notes).texts[0], "Long");
}

#[test]
fn the_buttons_go_through_all_pages_of_the_list() {
    let texts: Vec<String> = (0..20).map(|at| format!("Note {at}")).collect();
    let mut folder = folder(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    for (input, step, note) in [(Input::Next, 1, 19), (Input::Next, 10, 10), (Input::Next, 21, 19)].into_iter().chain([
        (Input::Previous, 1, 11),
        (Input::Previous, 10, 0),
        (Input::Previous, 12, 2),
    ]) {
        let mut notes = Notes::new(&mut folder);
        for _ in 0..step {
            assert!(notes.input(input, &mut folder));
            draw(&notes);
        }
        assert!(notes.input(Input::Confirm, &mut folder));
        assert_eq!(draw(&notes).texts, [format!("Note {note}")], "{input:?} {step}");
    }
}
