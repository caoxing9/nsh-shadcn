use nsh_core::prelude::*;

mod auth;
mod nav_user;
mod shell;
pub mod dashboard;
pub mod login_card;
pub mod login_split;
pub mod login_muted;
pub mod login_photo_card;
pub mod login_email;
pub mod sidebar_collapsible;
pub mod sidebar_file_tree;
pub mod sidebar_calendar;
pub mod sidebar_right;
pub mod settings_dialog;
pub mod signup_card;
pub mod signup_split;
pub mod signup_muted;
pub mod signup_photo_card;
pub mod signup_email;

pub struct Block {
    pub id: &'static str,
    pub body: fn() -> View,
}

pub fn all() -> Vec<Block> {
    vec![
        Block { id: "dashboard", body: dashboard::page },
        Block { id: "login-card", body: login_card::page },
        Block { id: "login-split", body: login_split::page },
        Block { id: "login-muted", body: login_muted::page },
        Block { id: "login-photo-card", body: login_photo_card::page },
        Block { id: "login-email", body: login_email::page },
        Block { id: "sidebar-collapsible", body: sidebar_collapsible::page },
        Block { id: "sidebar-file-tree", body: sidebar_file_tree::page },
        Block { id: "sidebar-calendar", body: sidebar_calendar::page },
        Block { id: "sidebar-right", body: sidebar_right::page },
        Block { id: "settings-dialog", body: settings_dialog::page },
        Block { id: "signup-card", body: signup_card::page },
        Block { id: "signup-split", body: signup_split::page },
        Block { id: "signup-muted", body: signup_muted::page },
        Block { id: "signup-photo-card", body: signup_photo_card::page },
        Block { id: "signup-email", body: signup_email::page },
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
