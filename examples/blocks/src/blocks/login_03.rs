use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth::{self, Brand};

pub fn page() -> View {
    auth::under_logo_page(auth::centered_card(
        "Welcome back",
        "Login with your Apple or Google account",
        login_form(),
    ))
}

fn login_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(
            ui::field()
                .child(auth::brand_button(Brand::Apple, "Login with Apple"))
                .child(auth::brand_button(Brand::Google, "Login with Google")),
        )
        .child(auth::separator_on_card("Or continue with"))
        .child(auth::email_field())
        .child(auth::current_password_field("ml-auto text-sm underline-offset-4 hover:underline"))
        .child(
            ui::field()
                .child(ui::button("Login"))
                .child(auth::account_prompt("Don't have an account?", "Sign up")),
        )
}
