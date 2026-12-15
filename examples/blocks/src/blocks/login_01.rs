//! login-01, "A simple login form": shadcn's `blocks/login-01/page.tsx`
//! and `components/login-form.tsx`, with Card, Field, Input and Button.
//!
//! The classes are the block's, except:
//!
//! - The password's label sits in a row (`flex items-center`) inside its
//!   Field; shadcn's `[&>*]:w-full` of a vertical Field reaches the Field's
//!   own children only, so the label there is `w-fit`. nsh-shadcn's
//!   FieldLabel cannot see the row between it and its Field and takes the
//!   Field's `w-full`: it is given `w-fit` back.
//! - `<form>` is a view: the Login button submits nothing (shadcn's form
//!   has no action either).
//! - The description's link is a span of its text with Field's link
//!   classes ([`ui::FIELD_DESCRIPTION_LINK`]); "Forgot your password?" is
//!   a `nsh_base` link.

use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::{cls, div};

/// The page: the form in the middle of the window.
pub fn page() -> View {
    div("flex min-h-svh w-full items-center justify-center p-6 md:p-10")
        .child(div("w-full max-w-sm").child(login_form()))
}

/// shadcn's `LoginForm`.
fn login_form() -> View {
    div("flex flex-col gap-6").child(
        ui::card()
            .child(
                ui::card_header()
                    .child(ui::card_title("Login to your account"))
                    .child(ui::card_description("Enter your email below to login to your account")),
            )
            .child(
                ui::card_content().child(
                    view().child(
                        ui::field_group()
                            .child(
                                ui::field().child(ui::field_label("Email")).child(
                                    ui::input()
                                        .r#type(ui::InputType::Email)
                                        .placeholder("m@example.com"),
                                ),
                            )
                            .child(
                                ui::field()
                                    .child(
                                        div("flex items-center")
                                            .child(ui::field_label("Password").app_class(cls("w-fit")))
                                            .child(
                                                nsh_base::link()
                                                    .href("#")
                                                    .app_class(cls(
                                                        "ml-auto inline-block text-sm underline-offset-4 hover:underline",
                                                    ))
                                                    .child(text("Forgot your password?")),
                                            ),
                                    )
                                    .child(ui::input().r#type(ui::InputType::Password)),
                            )
                            .child(
                                ui::field()
                                    .child(ui::button("Login"))
                                    .child(ui::button("Login with Google").outline())
                                    .child(
                                        ui::field_description("Don't have an account? ")
                                            .app_class(cls("text-center"))
                                            .child(text("Sign up").app_class(cls(ui::FIELD_DESCRIPTION_LINK))),
                                    ),
                            ),
                    ),
                ),
            ),
    )
}
