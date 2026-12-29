use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth;
use super::cls;

pub fn page() -> View {
    auth::photo_card_page(signup_form())
}

fn signup_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(auth::heading(
            "Create your account",
            "Enter your email below to create your account",
            "flex flex-col items-center gap-2 text-center",
            "text-sm text-balance text-muted-foreground",
        ))
        .child(auth::contact_email_field())
        .child(auth::password_pair_field())
        .child(ui::field().child(ui::button("Create Account")))
        .child(auth::separator_on_card("Or continue with"))
        .child(
            ui::field()
                .app_class(cls("grid grid-cols-3 gap-4"))
                .child(auth::brand_icon_button(auth::apple_logo(), "Sign up with Apple"))
                .child(auth::brand_icon_button(auth::google_logo(), "Sign up with Google"))
                .child(auth::brand_icon_button(auth::meta_logo(), "Sign up with Meta")),
        )
        .child(auth::account_prompt("Already have an account?", "Sign in"))
}
