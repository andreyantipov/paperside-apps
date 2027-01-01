//! Every built app is one for Picco: it says what it is, starts without files, and keeps to the grid.

use std::{fs, path::Path};

use paperside_runtime::{Running, manifest::Manifest};
use paperside_sdk::System;
use paperside_sdk::ui::app::Input;
use paperside_ui::testing::{Page, SCREEN};

struct Empty;

impl System for Empty {
    fn files(&mut self) -> Vec<String> {
        Vec::new()
    }
    fn read(&mut self, _: &str) -> Option<Vec<u8>> {
        None
    }
    fn write(&mut self, _: &str, _: &[u8]) -> bool {
        true
    }
    fn close(&mut self) {}
}

#[test]
fn every_app_starts() {
    let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("../build");
    let files = fs::read_dir(build).expect("run `pnpm run build` first").flatten().map(|file| file.path());
    let apps: Vec<_> = files.filter(|path| path.extension().is_some_and(|kind| kind == "wasm")).collect();
    assert!(!apps.is_empty(), "there are no apps");
    for path in apps {
        let wasm = fs::read(&path).unwrap();
        let manifest = Manifest::of(&wasm).unwrap_or_else(|| panic!("{} does not say what it is", path.display()));
        let file = format!("{}-{}.wasm", manifest.id, manifest.version);
        assert_eq!(path.file_name().unwrap().to_str(), Some(&*file));
        let mut app = Running::start(&wasm, Box::new(Empty)).unwrap();
        for input in [Input::Changed, Input::Action(0), Input::Next, Input::Confirm, Input::Back] {
            app.input(input).unwrap();
            let page = app.draw(Page::default(), SCREEN).unwrap();
            assert_eq!(page.problems(), [""; 0], "{file} after {input:?}");
        }
    }
}
