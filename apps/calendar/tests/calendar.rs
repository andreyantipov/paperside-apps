use calendar::{Calendar, plan};
use paperside_sdk::testing::Folder;
use paperside_sdk::ui::app::Input;
use paperside_sdk::ui::navigation::window::show;
use paperside_sdk::ui::testing::{Page, SCREEN};
use paperside_sdk::{Program, System};

const FORWARD: Input = Input::Turn { forward: true };

/// On 1 January 2027, a Friday.
fn folder() -> Folder {
    let folder = Folder::default();
    folder.kept().now = Some("20270101-120000".into());
    folder
}

fn draw(calendar: &Calendar) -> Page {
    let mut page = Page::default();
    show(calendar, &mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

fn value(calendar: &Calendar, words: &str) -> usize {
    let page = draw(calendar);
    page.touched(words).unwrap_or_else(|| panic!("{words} cannot be touched among {:?}", page.texts))
}

fn tap(calendar: &mut Calendar, words: &str, folder: &mut Folder) -> bool {
    calendar.input(Input::Tap(value(calendar, words)), folder)
}

fn write(calendar: &mut Calendar, text: &str, folder: &mut Folder) {
    assert!(folder.kept().asked.take().is_some(), "nothing was asked");
    folder.kept().typed = Some(text.into());
    assert!(calendar.input(Input::Typed, folder));
}

fn title(calendar: &Calendar) -> String {
    draw(calendar).texts.into_iter().find(|text| text.contains(" 20")).unwrap()
}

#[test]
fn plans_are_in_the_order_of_their_time() {
    assert_eq!(
        plan::sorted("18:30 Dinner\n9.05  Dentist\n\nBirthday of Ada\n12:60 is no time\n9:00"),
        ["Birthday of Ada", "12:60 is no time", "09:00", "09:05 Dentist", "18:30 Dinner"]
    );
}

#[test]
fn a_day_is_planned_on_picco() {
    let mut folder = folder();
    let mut calendar = Calendar::new(&mut folder);
    assert_eq!(title(&calendar), "January 2027");
    assert!(draw(&calendar).texts.contains(&"Nothing planned".into()));
    tap(&mut calendar, "15", &mut folder);
    assert!(!calendar.input(Input::Confirm, &mut folder));
    write(&mut calendar, "18:30 Dinner", &mut folder);
    calendar.input(Input::Action(1), &mut folder);
    write(&mut calendar, "9:00 Dentist", &mut folder);
    assert_eq!(folder.text("20270115.txt").unwrap(), "09:00 Dentist\n18:30 Dinner\n");

    tap(&mut calendar, "18:30 Dinner", &mut folder);
    assert_eq!(folder.kept().asked.clone().unwrap().1, "18:30 Dinner");
    write(&mut calendar, "08:00 Breakfast", &mut folder);
    assert_eq!(folder.text("20270115.txt").unwrap(), "08:00 Breakfast\n09:00 Dentist\n");
    for plan in ["08:00 Breakfast", "09:00 Dentist"] {
        calendar.input(Input::Hold(value(&calendar, plan)), &mut folder);
        tap(&mut calendar, "Delete", &mut folder);
    }
    assert!(folder.files().is_empty());
    tap(&mut calendar, "Today", &mut folder);
    assert!(!draw(&calendar).texts.contains(&"Today".into()));
}

#[test]
fn a_full_day_has_pages() {
    let mut folder = folder();
    let plans: Vec<String> = (10..17).map(|hour| format!("{hour}:00 Call")).collect();
    folder.kept().files.insert("20270101.txt".into(), plans.join("\n").into());
    let mut calendar = Calendar::new(&mut folder);
    let mut seen = Vec::new();
    for page in 1..=4 {
        seen.extend(draw(&calendar).texts.into_iter().filter(|text| text.contains("Call")));
        assert!(tap(&mut calendar, &format!("{page} of 4"), &mut folder));
    }
    assert_eq!(seen, plans);
}

#[test]
fn every_month_keeps_to_the_grid() {
    let mut folder = folder();
    let mut calendar = Calendar::new(&mut folder);
    for _ in 0..30 {
        for input in [Input::Next, Input::Previous, FORWARD] {
            assert!(calendar.input(input, &mut folder));
            draw(&calendar);
        }
    }
    assert_eq!(title(&calendar), "July 2029");
    for _ in 0..30 {
        calendar.input(Input::Turn { forward: false }, &mut folder);
    }
    assert!(!draw(&calendar).texts.contains(&"Today".into()), "the month of today begins with today");
    calendar.input(Input::Previous, &mut folder);
    assert_eq!(title(&calendar), "December 2026");
    assert!(!calendar.input(Input::Back, &mut folder));
}

#[test]
fn without_a_clock_it_says_who_knows_the_day() {
    let mut folder = Folder::default();
    let mut calendar = Calendar::new(&mut folder);
    assert!(draw(&calendar).texts.contains(&"No date yet".into()));
    for input in [Input::Tap(0), FORWARD, Input::Next, Input::Action(1), Input::Back] {
        assert!(!calendar.input(input, &mut folder));
    }
    folder.kept().now = Some("20270101-120000".into());
    assert!(calendar.input(Input::Changed, &mut folder));
    assert_eq!(title(&calendar), "January 2027");
}
