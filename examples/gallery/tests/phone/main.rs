use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nsh_app_nsh_shadcn_gallery::App;
use nsh_core::geometry::{px, size};
use nsh_core::{EdgeInsets, JsonValue, MountItem};
use nsh_core::platform::{Os, SizeClass};
use nsh_engine::{EngineConfig, Root};
use nsh_shadcn::style::Style;
use nsh_testing::{Headless, MemoryStorage};

const WIDTH: f32 = 402.0;
const CONTROL_SLOP: f32 = 8.0;
const TOUCH_TARGET: f32 = 44.0;

fn open_on_a_phone(page: &str, style: Style) -> Headless {
    let mut config = EngineConfig::new(Root::of::<App>());
    config.viewport = size(px(WIDTH), px(874.0));
    config.environment.os = Os::Ios;
    config.environment.horizontal_size_class = Some(SizeClass::Compact);
    config.environment.vertical_size_class = Some(SizeClass::Regular);
    config.storage = Some(MemoryStorage::new([
        ("page".to_owned(), page.to_owned()),
        ("bare".to_owned(), "1".to_owned()),
        ("style".to_owned(), style.name().to_owned()),
    ]));
    let mut app = Headless::start(config).expect("the gallery starts");
    app.wait(Duration::from_millis(100)).unwrap();
    app
}

#[test]
fn rows_of_what_opens_are_a_finger_tall_in_every_style() {
    for style in Style::ALL {
        for (page, trigger, row) in [
            ("dropdown-menu", "text:/^open$/i", "role:menuitem[/^profile/i]"),
            ("select", "label:Fruit", "role:option[/^apple/i]"),
        ] {
            let mut app = open_on_a_phone(page, style);
            app.press(trigger).unwrap();
            app.wait(Duration::from_millis(600)).unwrap();
            let row = app.screen().layout(row).unwrap().expect("the row is on screen").bounds.size;
            assert!(row.height.0 >= TOUCH_TARGET, "{page}, {}: {row:?}", style.name());
            assert!(row.width.0 > WIDTH - 32.0, "{page}, {}: {row:?}", style.name());
        }
    }
}

#[test]
fn a_control_takes_touches_around_it_in_every_style() {
    for style in Style::ALL {
        let mut app = open_on_a_phone("button", style);
        let slops = Arc::new(Mutex::new(HashMap::new()));
        let seen = slops.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let MountItem::ViewProps { id, props } = item {
                    seen.lock().unwrap().insert(*id, props.hit_slop);
                }
            }
        });
        let show = JsonValue::Object([("page".to_owned(), "styles".into())].into_iter().collect());
        app.send_host_event("show", show).unwrap();
        app.wait(Duration::from_millis(100)).unwrap();
        for control in ["label:Terms", "label:VPN", "label:Monthly", "label:Yearly"] {
            let slop = slops.lock().unwrap()[&app.screen().id(control).unwrap()];
            assert_eq!(slop, EdgeInsets::all(px(CONTROL_SLOP)), "{control}, {}", style.name());
        }
    }
}

#[test]
fn radios_stand_as_far_apart_as_their_touch_areas_reach_in_every_style() {
    for style in Style::ALL {
        let app = open_on_a_phone("radio-group", style);
        let bounds = |radio| app.screen().layout(radio).unwrap().unwrap().bounds;
        let (first, second) = (bounds("label:Default"), bounds("label:Comfortable"));
        let gap = second.origin.y.0 - (first.origin.y.0 + first.size.height.0);
        assert!(gap >= CONTROL_SLOP, "{}: {gap} points between two radios", style.name());
    }
}
