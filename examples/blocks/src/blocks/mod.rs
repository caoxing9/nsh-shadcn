use nsh_core::prelude::*;

mod auth;
mod nav_user;
mod shell;
pub mod dashboard_01;
pub mod login_01;
pub mod login_02;
pub mod login_03;
pub mod login_04;
pub mod login_05;
pub mod sidebar_07;
pub mod sidebar_11;
pub mod sidebar_12;
pub mod sidebar_13;
pub mod sidebar_14;
pub mod signup_01;
pub mod signup_02;
pub mod signup_03;
pub mod signup_04;
pub mod signup_05;

pub struct Block {
    pub id: &'static str,
    pub body: fn() -> View,
}

pub fn all() -> Vec<Block> {
    vec![
        Block { id: "dashboard-01", body: dashboard_01::page },
        Block { id: "login-01", body: login_01::page },
        Block { id: "login-02", body: login_02::page },
        Block { id: "login-03", body: login_03::page },
        Block { id: "login-04", body: login_04::page },
        Block { id: "login-05", body: login_05::page },
        Block { id: "sidebar-07", body: sidebar_07::page },
        Block { id: "sidebar-11", body: sidebar_11::page },
        Block { id: "sidebar-12", body: sidebar_12::page },
        Block { id: "sidebar-13", body: sidebar_13::page },
        Block { id: "sidebar-14", body: sidebar_14::page },
        Block { id: "signup-01", body: signup_01::page },
        Block { id: "signup-02", body: signup_02::page },
        Block { id: "signup-03", body: signup_03::page },
        Block { id: "signup-04", body: signup_04::page },
        Block { id: "signup-05", body: signup_05::page },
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
