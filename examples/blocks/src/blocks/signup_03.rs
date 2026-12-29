use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth;

pub fn page() -> View {
    auth::under_logo_page(auth::centered_card(
        "Create your account",
        "Enter your email below to create your account",
        signup_form(),
    ))
}

fn signup_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(auth::name_field())
        .child(auth::email_field())
        .child(auth::password_pair_field())
        .child(
            ui::field()
                .child(ui::button("Create Account"))
                .child(auth::account_prompt("Already have an account?", "Sign in")),
        )
}
