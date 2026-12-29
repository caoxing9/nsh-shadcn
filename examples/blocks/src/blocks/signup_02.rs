use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth::{self, Brand};

pub fn page() -> View {
    auth::beside_photo_page(signup_form())
}

fn signup_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(auth::heading(
            "Create your account",
            "Fill in the form below to create your account",
            "flex flex-col items-center gap-1 text-center",
            "text-sm text-balance text-muted-foreground",
        ))
        .child(auth::name_field())
        .child(auth::contact_email_field())
        .child(
            auth::password_field("Password")
                .child(ui::field_description("Must be at least 8 characters long.")),
        )
        .child(
            auth::password_field("Confirm Password")
                .child(ui::field_description("Please confirm your password.")),
        )
        .child(ui::field().child(ui::button("Create Account")))
        .child(ui::field_separator().label(Some("Or continue with".into())))
        .child(
            ui::field()
                .child(auth::brand_button(Brand::GitHub, "Sign up with GitHub"))
                .child(auth::account_prompt("Already have an account?", "Sign in")),
        )
}
