use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth;
use super::cls;

pub fn page() -> View {
    auth::photo_card_page(login_form())
}

fn login_form() -> ui::FieldGroupElement {
    ui::field_group()
        .child(auth::heading(
            "Welcome back",
            "Login to your Acme Inc account",
            "flex flex-col items-center gap-2 text-center",
            "text-base text-balance text-muted-foreground",
        ))
        .child(auth::email_field())
        .child(auth::current_password_field("ml-auto text-sm underline-offset-2 hover:underline"))
        .child(ui::field().child(ui::button("Login")))
        .child(auth::separator_on_card("Or continue with"))
        .child(
            ui::field()
                .app_class(cls("grid grid-cols-3 gap-4"))
                .child(auth::brand_icon_button(auth::apple_logo(), "Login with Apple"))
                .child(auth::brand_icon_button(auth::google_logo(), "Login with Google"))
                .child(auth::brand_icon_button(auth::meta_logo(), "Login with Meta")),
        )
        .child(auth::account_prompt("Don't have an account?", "Sign up"))
}
