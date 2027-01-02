use notes::Notes;
use notes::note::{Kind, Line, add, head, lines, replace, toggle};
use paperside_sdk::testing::Folder;
use paperside_sdk::ui::app::Input;
use paperside_sdk::ui::navigation::window::show;
use paperside_sdk::ui::testing::{Page, SCREEN};
use paperside_sdk::{Program, System};

fn folder(notes: &[&str]) -> Folder {
    let names: Vec<_> = (0..notes.len()).map(|at| format!("20270101-0000{at:02}.txt")).collect();
    Folder::of(names.iter().map(String::as_str).zip(notes.iter().copied()))
}

fn draw(notes: &Notes) -> Page {
    let mut page = Page::default();
    show(notes, &mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

/// A finger on these words.
fn value(notes: &Notes, words: &str) -> usize {
    let page = draw(notes);
    page.touched(words).unwrap_or_else(|| panic!("{words} cannot be touched among {:?}", page.texts))
}

fn tap(notes: &mut Notes, words: &str, folder: &mut Folder) -> bool {
    notes.input(Input::Tap(value(notes, words)), folder)
}

fn hold(notes: &mut Notes, words: &str, folder: &mut Folder) -> bool {
    notes.input(Input::Hold(value(notes, words)), folder)
}

/// Writes this on the keyboard, which must be there.
fn write(notes: &mut Notes, text: &str, folder: &mut Folder) -> bool {
    assert!(folder.kept().asked.take().is_some(), "nothing was asked");
    folder.kept().typed = Some(text.into());
    notes.input(Input::Typed, folder)
}

const SHOPPING: &str = "# Shopping\n\n\nFor Sunday\n- [ ] Milk\n  - [x] Bread, if they have the dark one\n\n";

#[test]
fn a_note_is_made_of_lines() {
    let expected = [
        Line { kind: Kind::Title, text: "Shopping", at: 2 },
        Line { kind: Kind::Gap, text: "", at: 0 },
        Line { kind: Kind::Text, text: "For Sunday", at: 13 },
        Line { kind: Kind::Todo { done: false }, text: "Milk", at: 30 },
        Line { kind: Kind::Todo { done: true }, text: "Bread, if they have the dark one", at: 43 },
    ];
    let found = lines(SHOPPING);
    assert_eq!(found, expected);
    assert_eq!(lines("\n - [ ] One")[0].kind, Kind::Todo { done: false });
    assert_eq!(lines("- [?] One\r\n"), [Line { kind: Kind::Title, text: "- [?] One", at: 0 }]);
    assert_eq!(lines("\n\n"), []);
    assert_eq!(head(SHOPPING), ("Shopping".into(), "For Sunday".into()));
    assert_eq!(head(""), ("Empty Note".into(), String::new()));
    assert!(toggle(SHOPPING, &found[3]).contains("- [x] Milk\n  - [x]"));
    assert!(toggle(SHOPPING, &found[4]).contains("- [ ] Milk\n  - [ ]"));
    assert_eq!(replace(SHOPPING, &found[3], " Oat\nmilk "), SHOPPING.replace("Milk", "Oat milk"));
    assert_eq!(replace(SHOPPING, &found[3], " "), SHOPPING.replace("- [ ] Milk\n", ""));
    assert_eq!(replace("One\nTwo", &lines("One\nTwo")[1], ""), "One\n");
    assert_eq!(add(&add("", " One ", false), "Two", true), "One\n- [ ] Two\n");
    let empty = "One\n- [ ]\nTwo";
    assert_eq!(replace(empty, &lines(empty)[1], ""), "One\nTwo");
}

#[test]
fn a_list_is_written_on_picco() {
    let mut folder = Folder::default();
    folder.kept().now = Some("20270131-203000".into());
    let mut notes = Notes::new(&mut folder);
    assert!(draw(&notes).texts.contains(&"No notes yet".into()));
    assert!(!notes.input(Input::Action(0), &mut folder));
    assert!(write(&mut notes, "Shopping", &mut folder));
    tap(&mut notes, "Add To-do", &mut folder);
    write(&mut notes, "Milk", &mut folder);
    // The next one follows without a touch, until there is none.
    write(&mut notes, "Bread", &mut folder);
    write(&mut notes, "", &mut folder);
    assert_eq!(folder.kept().asked, None);
    tap(&mut notes, "Add Text", &mut folder);
    write(&mut notes, "Before six", &mut folder);
    assert_eq!(folder.kept().asked, None);
    let name = "20270131-203000.txt";
    assert_eq!(folder.text(name).unwrap(), "Shopping\n- [ ] Milk\n- [ ] Bread\nBefore six\n");

    tap(&mut notes, "Milk", &mut folder);
    assert_eq!(folder.kept().asked.clone().unwrap().1, "Milk");
    write(&mut notes, "Oat milk", &mut folder);
    hold(&mut notes, "Bread", &mut folder);
    tap(&mut notes, "Delete", &mut folder);
    assert_eq!(folder.text(name).unwrap(), "Shopping\n- [ ] Oat milk\nBefore six\n");
    let boxes: Vec<_> =
        draw(&notes).touch.iter().filter(|(area, _)| area.width < 100).map(|(_, value)| *value).collect();
    assert!(notes.input(Input::Tap(boxes[0]), &mut folder));
    assert!(folder.text(name).unwrap().contains("- [x] Oat milk"));

    assert!(notes.input(Input::Back, &mut folder));
    assert!(draw(&notes).texts.contains(&"Oat milk".into()));
    assert!(!notes.input(Input::Back, &mut folder), "the system goes to the desktop");
}

#[test]
fn a_note_is_deleted_after_a_question() {
    let mut folder = folder(&["Old\nlong ago", SHOPPING]);
    let mut notes = Notes::new(&mut folder);
    assert_eq!(draw(&notes).texts, ["Shopping", "For Sunday", "Old", "long ago", "All Notes"]);
    hold(&mut notes, "Old", &mut folder);
    tap(&mut notes, "Delete", &mut folder);
    tap(&mut notes, "Cancel", &mut folder);
    assert_eq!(folder.files().len(), 2);
    hold(&mut notes, "Old", &mut folder);
    tap(&mut notes, "Delete", &mut folder);
    tap(&mut notes, "Delete", &mut folder);
    assert_eq!(folder.files(), ["20270101-000001.txt"]);
    assert_eq!(draw(&notes).texts, ["Shopping", "For Sunday", "All Notes"]);

    // The same in the note, whose menu hangs from the window.
    tap(&mut notes, "Shopping", &mut folder);
    hold(&mut notes, "Shopping", &mut folder);
    tap(&mut notes, "Delete", &mut folder);
    assert!(draw(&notes).texts.contains(&"Delete this note?".into()));
    tap(&mut notes, "Cancel", &mut folder);
    let window = draw(&notes).touch;
    let more = window.iter().find(|(area, _)| area.y == window.last().unwrap().0.y && area.x > 300).unwrap().1;
    assert!(notes.input(Input::Tap(more), &mut folder));
    tap(&mut notes, "Delete", &mut folder);
    tap(&mut notes, "Delete", &mut folder);
    assert!(folder.files().is_empty());
    assert!(draw(&notes).texts.contains(&"No notes yet".into()));
}

#[test]
fn a_new_note_is_the_newest_whatever_the_clock_says() {
    for (now, has, expected) in [
        (None, None, "20260101-000001.txt"),
        (None, Some("20270131-203000-2.txt"), "20270131-203001.txt"),
        (Some("20270101-000000"), Some("20270131-203000.txt"), "20270131-203001.txt"),
        (Some("20270201-000000"), Some("20270131-203000.txt"), "20270201-000000.txt"),
    ] {
        let mut folder = Folder::of(has.map(|name| (name, "Old")));
        folder.kept().now = now.map(String::from);
        let mut notes = Notes::new(&mut folder);
        notes.input(Input::Action(0), &mut folder);
        write(&mut notes, "New", &mut folder);
        assert_eq!(folder.text(expected).as_deref(), Some("New\n"), "{:?}", folder.files());
        notes.input(Input::Back, &mut folder);
        assert_eq!(draw(&notes).texts[0], "New");
    }
}

#[test]
fn what_a_phone_changes_is_seen_and_loses_nothing() {
    let mut folder = folder(&[SHOPPING]);
    let name = "20270101-000000.txt";
    let mut notes = Notes::new(&mut folder);
    notes.input(Input::Action(1), &mut folder);
    tap(&mut notes, "Milk", &mut folder);
    folder.kept().files.insert(name.into(), "New".into());
    assert!(notes.input(Input::Changed, &mut folder));
    write(&mut notes, "Oat milk", &mut folder);
    assert_eq!(folder.text(name).unwrap(), "New\nOat milk\n");
    // While the keyboard is there, all of it can go.
    tap(&mut notes, "New", &mut folder);
    folder.kept().files.clear();
    assert!(notes.input(Input::Changed, &mut folder));
    assert!(!write(&mut notes, "Gone", &mut folder));
    assert!(draw(&notes).texts.contains(&"No notes yet".into()));
}

#[test]
fn a_long_note_has_pages_and_loses_no_word() {
    let words: Vec<String> = (0..1500).map(|at| format!("word{at}")).collect();
    let text = format!("Long\n{}\n- [ ] Last\n{}", words.join(" "), "x".repeat(3000));
    let mut folder = folder(&[&text]);
    let mut notes = Notes::new(&mut folder);
    notes.input(Input::Action(1), &mut folder);
    let mut seen = Vec::new();
    loop {
        seen.extend(draw(&notes).texts);
        if !notes.input(Input::Turn { forward: true }, &mut folder) {
            break;
        }
    }
    let pages = seen.iter().filter(|text| text.contains(" of ")).count();
    assert!(pages > 2, "{pages}");
    seen.retain(|text| !text.contains(" of ") && !["All Notes", "Add Text", "Add To-do"].contains(&text.as_str()));
    let all = seen.join(" ");
    assert_eq!(all.split_whitespace().skip(1).take(1500).collect::<Vec<_>>(), words);
    assert!(all.contains("Last"));
    // What is added is at the end, so that page is shown.
    tap(&mut notes, "Add Text", &mut folder);
    write(&mut notes, "The end", &mut folder);
    assert!(draw(&notes).texts.contains(&"The end".into()));
    while notes.input(Input::Turn { forward: false }, &mut folder) {}
    assert_eq!(draw(&notes).texts[0], "Long");
}

#[test]
fn the_buttons_go_through_all_pages_of_the_list() {
    let texts: Vec<String> = (0..20).map(|at| format!("Note {at}")).collect();
    let mut folder = folder(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    for (input, step, note) in
        [(Input::Next, 1, 19), (Input::Next, 10, 10), (Input::Next, 21, 19), (Input::Previous, 1, 0)]
    {
        let mut notes = Notes::new(&mut folder);
        for _ in 0..step {
            assert!(notes.input(input, &mut folder));
            draw(&notes);
        }
        assert!(notes.input(Input::Confirm, &mut folder));
        assert_eq!(draw(&notes).texts[0], format!("Note {note}"), "{input:?} {step}");
    }
}
