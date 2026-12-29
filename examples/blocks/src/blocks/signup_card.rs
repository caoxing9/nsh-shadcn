use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::auth;

pub fn page() -> View {
    auth::centered_page(signup_form())
}

fn signup_form() -> ui::CardElement {
    ui::card()
        .child(
            ui::card_header()
                .child(ui::card_title("Create an account"))
                .child(ui::card_description("Enter your information below to create your account")),
        )
        .child(
            ui::card_content().child(
                ui::field_group()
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
                    .child(
                        ui::field_group().child(
                            ui::field()
                                .child(ui::button("Create Account"))
                                .child(ui::button("Sign up with Google").outline())
                                .child(auth::account_prompt("Already have an account?", "Sign in")),
                        ),
                    ),
            ),
        )
}
