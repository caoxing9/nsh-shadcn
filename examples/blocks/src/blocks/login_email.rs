use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth;
use super::cls;

pub fn page() -> View {
    auth::plain_page(login_form())
}

fn login_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(auth::acme_welcome("Don't have an account?", "Sign up"))
        .child(auth::email_field())
        .child(ui::field().child(ui::button("Login")))
        .child(ui::field_separator().label(Some("Or".into())))
        .child(
            ui::field()
                .app_class(cls("grid gap-4 sm:grid-cols-2"))
                .child(auth::brand_button(auth::apple_logo(), "Continue with Apple"))
                .child(auth::brand_button(auth::google_logo(), "Continue with Google")),
        )
}
