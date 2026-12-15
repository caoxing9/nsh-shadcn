//! The blocks: one file per shadcn block
//! (`apps/v4/registry/new-york-v4/blocks/<id>/`), its parts (`LoginForm`,
//! `AppSidebar`, `NavMain`, …) as the block's files have them, drawn with
//! nsh-shadcn's components and the block's class strings, word for word
//! where NSH has the class. Each file's doc lists what differs.

use nsh_core::prelude::*;

pub mod login_01;
pub mod sidebar_07;

/// A block: its id (shadcn's, `"login-01"`) and its page.
pub struct Block {
    pub id: &'static str,
    pub body: fn() -> View,
}

/// Every block, in the order `mod+]` goes through them.
pub fn all() -> Vec<Block> {
    vec![
        Block { id: "login-01", body: login_01::page },
        Block { id: "sidebar-07", body: sidebar_07::page },
    ]
}

/// The app's classes, as shadcn's `className`.
pub(crate) fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

/// A `<div>` with shadcn's classes.
pub(crate) fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}

/// A `<span>` with shadcn's classes.
pub(crate) fn span(content: impl IntoReactive<SharedString>, class: &'static str) -> Text {
    text(content).app_class(cls(class))
}
