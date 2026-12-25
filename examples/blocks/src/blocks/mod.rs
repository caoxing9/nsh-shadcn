use nsh_core::prelude::*;

pub mod login_01;
pub mod sidebar_07;

pub struct Block {
    pub id: &'static str,
    pub body: fn() -> View,
}

pub fn all() -> Vec<Block> {
    vec![
        Block { id: "login-01", body: login_01::page },
        Block { id: "sidebar-07", body: sidebar_07::page },
    ]
}

pub(crate) fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

pub(crate) fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}

pub(crate) fn span(content: impl IntoReactive<SharedString>, class: &'static str) -> Text {
    text(content).app_class(cls(class))
}
