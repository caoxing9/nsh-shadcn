use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth::{self, Brand};

pub fn page() -> View {
    auth::beside_photo_page(login_form())
}

fn login_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(auth::heading(
            "Login to your account",
            "Enter your email below to login to your account",
            "flex flex-col items-center gap-1 text-center",
            "text-sm text-balance text-muted-foreground",
        ))
        .child(auth::email_field())
        .child(auth::current_password_field("ml-auto text-sm underline-offset-4 hover:underline"))
        .child(ui::field().child(ui::button("Login")))
        .child(ui::field_separator().label(Some("Or continue with".into())))
        .child(
            ui::field()
                .child(auth::brand_button(Brand::GitHub, "Login with GitHub"))
                .child(auth::account_prompt("Don't have an account?", "Sign up")),
        )
}
