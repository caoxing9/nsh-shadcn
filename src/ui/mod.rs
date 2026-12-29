//! The components, one `#[component]` each, by family. TSX imports them from
//! `nsh-shadcn`; Rust builds them with the constructors each family exports
//! (re-exported at the crate root).

pub mod button;

pub mod basics;
pub mod chat;
pub mod forms;
pub mod layout;
pub mod menus;
pub mod overlays;
mod variants;

use nsh_core::prelude::*;

pub(crate) fn register_modules(registry: &mut Registry) {
    forms::register_modules(registry);
    overlays::register_modules(registry);
    variants::register_modules(registry);
}
