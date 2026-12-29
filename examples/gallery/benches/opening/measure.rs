use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nsh_core::geometry::{px, size};
use nsh_core::{JsonValue, MountItem};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{Headless, MemoryStorage};

const EMPTY_PAGE: &str = "separator";

#[derive(Clone, Copy)]
pub struct Opening {
    pub time: Duration,
    pub views: usize,
}

#[derive(Default)]
struct Mounted {
    last: Option<Instant>,
    views: usize,
}

pub fn open_repeatedly(root: Root, page: &str, times: usize) -> Vec<Opening> {
    let mut config = EngineConfig::new(root);
    config.viewport = size(px(880.0), px(640.0));
    config.storage = Some(MemoryStorage::new([
        ("page".to_owned(), EMPTY_PAGE.to_owned()),
        ("bare".to_owned(), "1".to_owned()),
    ]));
    let mounted = Arc::new(Mutex::new(Mounted::default()));
    let seen = mounted.clone();
    let mut app = Headless::start(config).expect("the app starts");
    app.observe(move |_, batch| {
        let created = batch.items.iter().filter(|item| matches!(item, MountItem::Create { .. })).count();
        if created > 0 {
            let mut mounted = seen.lock().unwrap();
            mounted.last = Some(Instant::now());
            mounted.views += created;
        }
    });
    let away = if page == EMPTY_PAGE { "badge" } else { EMPTY_PAGE };
    (0..times)
        .map(|_| {
            show(&mut app, away);
            *mounted.lock().unwrap() = Mounted::default();
            let start = Instant::now();
            show(&mut app, page);
            let mounted = mounted.lock().unwrap();
            Opening {
                time: mounted.last.expect("the page made views") - start,
                views: mounted.views,
            }
        })
        .collect()
}

fn show(app: &mut Headless, page: &str) {
    let data = JsonValue::Object([("page".to_owned(), page.into())].into_iter().collect());
    app.send_host_event("show", data).expect("the app shows the page");
}

pub fn median(mut openings: Vec<Opening>) -> Opening {
    openings.sort_by_key(|opening| opening.time);
    openings[openings.len() / 2]
}
