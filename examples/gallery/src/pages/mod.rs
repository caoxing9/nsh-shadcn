use nsh_core::prelude::*;

pub mod basics;
pub mod button;
pub mod chat;
pub mod forms;
pub mod glass;
pub mod layout;
pub mod menus;
pub mod overlays;
pub mod styles;

pub struct Page {
    pub id: &'static str,
    pub title: &'static str,
    pub body: fn() -> View,
}

pub fn all() -> Vec<Page> {
    let mut pages = Vec::new();
    pages.extend(button::pages());
    pages.extend(basics::pages());
    pages.extend(forms::pages());
    pages.extend(overlays::pages());
    pages.extend(menus::pages());
    pages.extend(layout::pages());
    pages.extend(chat::pages());
    pages.extend(styles::pages());
    pages.extend(glass::pages());
    pages
}

pub fn section(title: &'static str, content: View) -> View {
    view()
        .gap_3()
        .child(
            text(title)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || nsh_base::theme().muted_foreground),
        )
        .child(content)
}

pub fn row() -> View {
    view().flex_row().flex_wrap().items_center().gap_2()
}
