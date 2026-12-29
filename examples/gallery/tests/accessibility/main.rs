mod views;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_app_nsh_shadcn_gallery::{App, pages};
use nsh_core::geometry::{px, size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{Headless, MemoryStorage};
use views::Views;

fn open(page: &str) -> (Headless, Arc<Mutex<Views>>) {
    let first = if page == "button" { "badge" } else { "button" };
    let mut config = EngineConfig::new(Root::of::<App>());
    config.viewport = size(px(880.0), px(640.0));
    config.storage = Some(MemoryStorage::new([
        ("page".to_owned(), first.to_owned()),
        ("bare".to_owned(), "1".to_owned()),
    ]));
    let views = Arc::new(Mutex::new(Views::default()));
    let seen = views.clone();
    let mut app = Headless::start(config).expect("the gallery starts");
    app.observe(move |_, batch| seen.lock().unwrap().apply(batch));
    let show = nsh_core::JsonValue::Object([("page".to_owned(), page.into())].into_iter().collect());
    app.send_host_event("show", show).expect("the gallery shows the page");
    (app, views)
}

#[test]
fn every_interactive_view_of_every_page_has_a_role_and_a_name() {
    let mut problems = Vec::new();
    for page in pages::all() {
        let (mut app, views) = open(page.id);
        app.wait(Duration::from_millis(200)).unwrap();
        for problem in views.lock().unwrap().problems() {
            problems.push(format!("{}: {problem}", page.id));
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

const OPENED: [(&str, &str); 16] = [
    ("dialog", "text:Open Dialog"),
    ("alert-dialog", "text:Show Dialog"),
    ("sheet", "text:bottom"),
    ("drawer", "text:Open Drawer"),
    ("popover", "text:Open popover"),
    ("sonner", "text:Show Toast"),
    ("dropdown-menu", "text:Open"),
    ("menubar", "text:File"),
    ("navigation-menu", "text:Components"),
    ("select", "label:Fruit"),
    ("combobox", "label:Framework"),
    ("native-select", "label:Status"),
    ("date-picker", "text:Pick a date >> nth=0"),
    ("data-table", "text:Columns"),
    ("styles", "text:Dialog"),
    ("styles", "text:Menu"),
];

#[test]
fn every_interactive_view_of_what_a_trigger_opens_has_a_role_and_a_name() {
    let mut problems = Vec::new();
    for (page, trigger) in OPENED {
        let (mut app, views) = open(page);
        app.wait(Duration::from_millis(200)).unwrap();
        let before = app.screen().texts().len();
        app.press(trigger).unwrap_or_else(|e| panic!("{page}: {e:?}"));
        app.wait(Duration::from_millis(600)).unwrap();
        assert!(app.screen().texts().len() > before, "{page}: {trigger} opened nothing");
        for problem in views.lock().unwrap().problems() {
            problems.push(format!("{page}, opened: {problem}"));
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}
