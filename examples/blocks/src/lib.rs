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

#[component]
pub fn App() -> impl IntoElement {
    let all = blocks::all();
    let start = Storage::get_item("block")
        .and_then(|id| all.iter().position(|b| b.id == id))
        .unwrap_or(0);
    match Storage::get_item("scheme").as_deref() {
        Some("dark") => set_color_scheme(Appearance::Dark),
        Some("light") => set_color_scheme(Appearance::Light),
        _ => {}
    }
    ThemeConfig::default().apply();
    let selected = signal(start);
    let count = all.len();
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
