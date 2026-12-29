pub mod pages;
mod theme_picker;

use nsh_base::theme;
use nsh_core::element::desktop::window as app_window;
use nsh_core::platform::Appearance;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use nsh_shadcn as ui;
use nsh_shadcn::style::Style;

#[native_module("nsh-shadcn-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

const SAFE_AREA: &str = "pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)]";

fn content(page: &pages::Page, bare: bool) -> View {
    let toggle = ui::button("Toggle theme").outline().sm().on_press(move || {
        set_color_scheme(if dark() { Appearance::Light } else { Appearance::Dark });
    });
    let controls = if bare {
        toggle.into_element()
    } else {
        theme_picker::theme_picker().child(toggle).into_element()
    };
    view()
        .flex_1()
        .p(if is_desktop() { px(32.0) } else { px(16.0) })
        .gap_8()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_y_4()
                .child(text(page.title).text_2xl().font_weight(FontWeight::SEMIBOLD))
                .child(controls),
        )
        .child((page.body)())
}

fn sidebar(selected: Signal<usize>) -> View {
    let mut list = view().gap_1().p_3();
    for (index, page) in pages::all().into_iter().enumerate() {
        list = list.child(
            ui::button(page.title)
                .ghost()
                .sm()
                .app_class(move || {
                    Some(SharedString::from(if selected.get() == index {
                        "w-full justify-start bg-accent text-accent-foreground"
                    } else {
                        "w-full justify-start"
                    }))
                })
                .on_press(move || selected.set(index)),
        );
    }
    view()
        .w(px(200.0))
        .border_r(px(1.0))
        .border_color(move || theme().border)
        .child(scroll().flex_1().child(list))
}

fn set_scheme(scheme: Option<&str>) {
    match scheme {
        Some("dark") => set_color_scheme(Appearance::Dark),
        Some("light") => set_color_scheme(Appearance::Light),
        _ => {}
    }
}

const TALLER_THAN_THE_WINDOW: [&str; 2] = ["data-table", "field"];

#[component]
pub fn App() -> impl IntoElement {
    let all = pages::all();
    let start = Storage::get_item("page")
        .and_then(|id| all.iter().position(|p| p.id == id))
        .unwrap_or(0);
    let bare = Storage::get_item("bare").as_deref() == Some("1");
    set_scheme(Storage::get_item("scheme").as_deref());
    theme_picker::apply_picked();
    if let Some(style) = Storage::get_item("style").and_then(|name| Style::from_name(&name)) {
        style.apply();
    }
    let selected = signal(start);
    on_host_event("show", move |to| {
        set_scheme(to["scheme"].as_str());
        let page = to["page"].as_str();
        if let Some(index) = pages::all().iter().position(|p| Some(p.id) == page) {
            selected.set(index);
        }
    });
    let page = move || {
        let all = pages::all();
        let index = selected.get().min(all.len().saturating_sub(1));
        content(&all[index], bare)
    };
    let bare_page = move || {
        let page = page();
        let all = pages::all();
        if all.get(selected.get()).is_some_and(|p| TALLER_THAN_THE_WINDOW.contains(&p.id)) {
            scroll().flex_1().child(page).into_element()
        } else {
            page.into_element()
        }
    };
    let body = move || {
        let root = view()
            .flex_1()
            .flex_row()
            .app_class(Some(SharedString::from("text-base")))
            .bg(move || theme().background)
            .text_color(move || theme().foreground);
        if bare && !is_desktop() {
            root.child(
                scroll()
                    .flex_1()
                    .app_class(Some(SharedString::from(SAFE_AREA)))
                    .child(dynamic(move || page().into_element())),
            )
        } else if bare {
            root.child(dynamic(bare_page))
        } else {
            root.child(sidebar(selected))
                .child(scroll().flex_1().child(dynamic(move || page().into_element())))
        }
    };
    app_window()
        .id("main")
        .title("nsh-shadcn")
        .default_size(if bare {
            size(px(880.0), px(640.0))
        } else {
            size(px(1080.0), px(720.0))
        })
        .restore_bounds(false)
        .content(body)
}
