pub mod blocks;

use nsh_base::theme;
use nsh_core::element::desktop::window as app_window;
use nsh_core::platform::Appearance;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use nsh_shadcn::theme::ThemeConfig;

#[native_module("nsh-shadcn-blocks/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

fn set_scheme(scheme: Option<&str>) {
    match scheme {
        Some("dark") => set_color_scheme(Appearance::Dark),
        Some("light") => set_color_scheme(Appearance::Light),
        _ => {}
    }
}

fn position(id: Option<&str>) -> Option<usize> {
    blocks::all().iter().position(|block| Some(block.id) == id)
}

#[component]
pub fn App() -> impl IntoElement {
    set_scheme(Storage::get_item("scheme").as_deref());
    ThemeConfig::default().apply();
    let selected = signal(position(Storage::get_item("block").as_deref()).unwrap_or(0));
    let count = blocks::all().len();
    on_host_event("show", move |to| {
        set_scheme(to["scheme"].as_str());
        if let Some(index) = position(to["page"].as_str()) {
            selected.set(index);
        }
    });
    on_key("mod+]", move |_| selected.update(|i| *i = (*i + 1) % count));
    on_key("mod+[", move |_| selected.update(|i| *i = (*i + count - 1) % count));
    on_key("mod+j", move |_| {
        set_color_scheme(if dark() { Appearance::Light } else { Appearance::Dark });
    });
    let body = move || {
        view()
            .flex_1()
            .app_class(Some(SharedString::from("text-base")))
            .bg(move || theme().background)
            .text_color(move || theme().foreground)
            .child(dynamic(move || {
                let all = blocks::all();
                (all[selected.get().min(all.len() - 1)].body)().into_element()
            }))
    };
    app_window()
        .id("main")
        .title(move || format!("nsh-shadcn: {}", blocks::all()[selected.get()].id))
        .default_size(size(px(1280.0), px(800.0)))
        .restore_bounds(false)
        .content(body)
}
